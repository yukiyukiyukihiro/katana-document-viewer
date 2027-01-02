use crate::protocol::{PreviewCommand, Reply, WORKER_MODE, WireFormat};
use katana_document_viewer::{DocumentSession, OfficeWorkerCancellation};
use std::{
    env,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, sync_channel},
    thread,
};

#[path = "worker/frame.rs"]
mod frame;
#[path = "worker/session.rs"]
mod session;
use session::GridPosition;

pub struct DocumentWorker;

impl DocumentWorker {
    /// 配布ワーカーはフレームだけを標準出力へ送る。
    pub fn run() -> io::Result<()> {
        let args: Vec<_> = env::args_os().skip(1).collect();
        let [mode, source, workers] = args.as_slice() else {
            return Err(invalid_mode());
        };
        if mode != WORKER_MODE {
            return Err(invalid_mode());
        }
        let mut output = io::BufWriter::new(io::stdout().lock());
        Self::serve(
            &PathBuf::from(source),
            &PathBuf::from(workers),
            io::stdin(),
            &mut output,
        )
    }

    pub(crate) fn serve(
        source: &Path,
        workers: &Path,
        input: impl Read + Send + 'static,
        output: &mut impl Write,
    ) -> io::Result<()> {
        let cancellation = OfficeWorkerCancellation::new();
        let requests = read_commands(input, cancellation.clone())?;
        let mut document = match session::open(source, workers, &cancellation) {
            Ok(document) => document,
            Err(error) => return send_error(output, &error),
        };
        let mut position = send_frame(&mut document, output)?;
        for request in requests {
            let command = match request {
                Ok(command) => command,
                Err(error) => return send_error(output, &error),
            };
            position = match session::apply(&mut document, command, position) {
                Ok(()) => send_frame(&mut document, output)?,
                Err(error) => {
                    send_error(output, &error)?;
                    None
                }
            };
        }
        Ok(())
    }
}

fn read_commands(
    input: impl Read + Send + 'static,
    cancellation: OfficeWorkerCancellation,
) -> io::Result<Receiver<io::Result<PreviewCommand>>> {
    let (send, receive) = sync_channel(1);
    thread::Builder::new()
        .name("kdv-preview-stdin".into())
        .spawn(move || {
            let mut input = io::BufReader::new(input);
            loop {
                match WireFormat::read(&mut input) {
                    Ok(Some(command)) => {
                        if send.try_send(Ok(command)).is_err() {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(error) => {
                        let _ = send.try_send(Err(error));
                        break;
                    }
                }
            }
            cancellation.cancel();
        })?;
    Ok(receive)
}

fn send_frame(
    document: &mut DocumentSession,
    output: &mut impl Write,
) -> io::Result<Option<GridPosition>> {
    let frame = match document.frame() {
        Ok(frame) => frame,
        Err(error) => {
            send_error(output, &error)?;
            return Ok(None);
        }
    };
    let (header, pixels) = match frame::project(&frame) {
        Ok(projected) => projected,
        Err(error) => {
            send_error(output, &error)?;
            return Ok(None);
        }
    };
    WireFormat::write(output, &Reply::Frame(header))?;
    output.write_all(pixels)?;
    output.flush()?;
    Ok(frame.surface.grid().map(GridPosition::from))
}

fn send_error(output: &mut impl Write, error: &impl std::fmt::Display) -> io::Result<()> {
    WireFormat::write(output, &Reply::Failed(error.to_string()))?;
    output.flush()
}

fn invalid_mode() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "expected --stdio-v1, a document path, and a worker directory",
    )
}
