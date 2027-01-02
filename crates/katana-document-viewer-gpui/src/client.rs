use crate::frame::PreviewFrame;
use crate::process::WorkerProcess;
use crate::protocol::PreviewCommand;
use futures_channel::oneshot;
use std::{
    io,
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    thread,
};

/// このホストが使うプレビュー実行ファイルと、既存のOfficeワーカーの配置先。
#[derive(Clone, Debug)]
pub struct PreviewWorker {
    pub executable: PathBuf,
    pub office_worker_directory: PathBuf,
}

#[derive(Clone)]
pub(crate) enum PreviewBackend {
    Process(PreviewWorker),
    #[cfg(feature = "worker")]
    Direct(PathBuf),
}

pub(crate) type PendingFrame = oneshot::Receiver<io::Result<PreviewFrame>>;
type FrameSender = oneshot::Sender<io::Result<PreviewFrame>>;

struct Request {
    command: PreviewCommand,
    reply: FrameSender,
}

pub(crate) struct PreviewClient {
    process: Arc<WorkerProcess>,
    requests: SyncSender<Request>,
}

impl PreviewClient {
    pub(crate) fn open(
        backend: PreviewBackend,
        source: PathBuf,
    ) -> io::Result<(Self, PendingFrame)> {
        let process = Arc::new(WorkerProcess::default());
        let actor_process = Arc::clone(&process);
        let (requests, receive) = sync_channel(1);
        let (reply, opened) = oneshot::channel();
        thread::Builder::new()
            .name("kdv-preview-client".into())
            .spawn(move || {
                serve(&actor_process, backend, source, receive, reply);
                actor_process.reap();
            })?;
        Ok((Self { process, requests }, opened))
    }

    pub(crate) fn request(&self, command: PreviewCommand) -> io::Result<PendingFrame> {
        let (reply, receive) = oneshot::channel();
        self.requests
            .try_send(Request { command, reply })
            .map_err(|error| {
                use std::sync::mpsc::TrySendError;
                match error {
                    TrySendError::Disconnected(_) => {
                        io::Error::new(io::ErrorKind::BrokenPipe, "preview worker is closed")
                    }
                    TrySendError::Full(_) => {
                        io::Error::new(io::ErrorKind::WouldBlock, "preview worker is busy")
                    }
                }
            })?;
        Ok(receive)
    }
}

impl Drop for PreviewClient {
    fn drop(&mut self) {
        self.process.close_input();
        let process = Arc::clone(&self.process);
        if thread::Builder::new()
            .name("kdv-preview-reaper".into())
            .spawn(move || process.reap())
            .is_err()
        {
            self.process.kill();
        }
    }
}

fn serve(
    process: &WorkerProcess,
    backend: PreviewBackend,
    source: PathBuf,
    requests: Receiver<Request>,
    opened: FrameSender,
) {
    let mut output = match process.start(backend, source) {
        Ok(output) => output,
        Err(error) => {
            let _ = opened.send(Err(error));
            return;
        }
    };
    let first = PreviewFrame::read(&mut output).and_then(std::convert::identity);
    let ready = first.is_ok();
    if opened.send(first).is_err() || !ready {
        return;
    }
    for request in requests {
        let result = process
            .send(request.command)
            .and_then(|()| PreviewFrame::read(&mut output));
        match result {
            Ok(frame) => {
                let _ = request.reply.send(frame);
            }
            Err(error) => {
                let error = io::Error::new(error.kind(), format!("preview worker: {error}"));
                let _ = request.reply.send(Err(error));
                break;
            }
        }
    }
}
