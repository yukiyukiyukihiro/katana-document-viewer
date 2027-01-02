use crate::client::{PreviewBackend, PreviewWorker};
use crate::protocol::{PreviewCommand, WORKER_MODE, WireFormat};
use crate::system::ProcessService;
use std::{
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct WorkerProcess(Mutex<ProcessState>);

#[derive(Default)]
struct ProcessState {
    closed: bool,
    input: Option<Box<dyn Write + Send>>,
    child: Option<Child>,
    #[cfg(feature = "worker")]
    linked: Option<thread::JoinHandle<io::Result<()>>>,
}

type PreviewOutput = BufReader<Box<dyn Read + Send>>;

const EXIT_GRACE: Duration = Duration::from_secs(2);
const EXIT_POLL: Duration = Duration::from_millis(20);

impl WorkerProcess {
    pub(crate) fn start(
        &self,
        backend: PreviewBackend,
        source: PathBuf,
    ) -> io::Result<PreviewOutput> {
        match backend {
            PreviewBackend::Process(worker) => self.start_child(&worker, &source),
            #[cfg(feature = "worker")]
            PreviewBackend::Direct(workers) => self.start_linked(source, workers),
        }
    }

    fn start_child(&self, worker: &PreviewWorker, source: &Path) -> io::Result<PreviewOutput> {
        let mut child = ProcessService::create_command(&worker.executable)
            .arg(WORKER_MODE)
            .arg(source)
            .arg(&worker.office_worker_directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("{}: {error}", worker.executable.display()),
                )
            })?;
        let streams = child.stdin.take().zip(child.stdout.take());
        let mut state = self.state();
        match streams {
            Some((input, output)) if !state.closed => {
                state.child = Some(child);
                state.input = Some(Box::new(input));
                Ok(BufReader::new(Box::new(output)))
            }
            remaining => {
                drop(remaining);
                drop(state);
                wait_for_exit(child);
                Err(closed_during_start())
            }
        }
    }

    #[cfg(feature = "worker")]
    fn start_linked(&self, source: PathBuf, workers: PathBuf) -> io::Result<PreviewOutput> {
        let linked = crate::direct::LinkedWorker::open(source, workers)?;
        let mut state = self.state();
        if state.closed {
            drop(state);
            drop(linked.input);
            drop(linked.output);
            let _ = linked.task.join();
            return Err(closed_during_start());
        }
        state.input = Some(Box::new(linked.input));
        state.linked = Some(linked.task);
        Ok(BufReader::new(Box::new(linked.output)))
    }

    pub(crate) fn send(&self, command: PreviewCommand) -> io::Result<()> {
        let mut state = self.state();
        let input = state
            .input
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "preview worker is closed"))?;
        WireFormat::write(input, &command)?;
        input.flush()
    }

    pub(crate) fn close_input(&self) {
        let mut state = self.state();
        state.closed = true;
        state.input.take();
    }

    pub(crate) fn reap(&self) {
        self.close_input();
        let child = self.state().child.take();
        if let Some(child) = child {
            wait_for_exit(child);
        }
        #[cfg(feature = "worker")]
        {
            let linked = self.state().linked.take();
            if let Some(linked) = linked {
                let _ = linked.join();
            }
        }
    }

    pub(crate) fn kill(&self) {
        if let Some(child) = self.state().child.as_mut() {
            let _ = child.kill();
        }
    }

    fn state(&self) -> MutexGuard<'_, ProcessState> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn closed_during_start() -> io::Error {
    io::Error::new(
        io::ErrorKind::Interrupted,
        "preview worker was closed during startup",
    )
}

fn wait_for_exit(mut child: Child) {
    let deadline = Instant::now() + EXIT_GRACE;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) if Instant::now() < deadline => thread::sleep(EXIT_POLL),
            Ok(None) | Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}
