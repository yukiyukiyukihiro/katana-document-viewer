use std::{
    path::Path,
    process, thread,
    time::{Duration, Instant},
};

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const PROCESS_WAIT: Duration = Duration::from_secs(5);

pub(super) fn wait_for_workers(count: usize) -> Vec<u32> {
    let deadline = Instant::now() + PROCESS_WAIT;
    loop {
        let workers = preview_workers();
        if workers.len() == count {
            return workers;
        }
        assert!(
            Instant::now() < deadline,
            "expected {count} running preview workers, got {workers:?}"
        );
        thread::sleep(POLL_INTERVAL);
    }
}

pub(super) fn terminate_only_preview_worker() -> u32 {
    let workers = wait_for_workers(1);
    let worker = workers[0];
    assert_eq!(preview_workers(), workers);
    let exit = crate::system::ProcessService::create_command("/bin/kill")
        .args(["-KILL", &worker.to_string()])
        .status()
        .unwrap();
    assert!(exit.success());
    wait_for_workers(0);
    worker
}

pub(super) fn wait_reaped(workers: &[u32]) {
    if workers.is_empty() {
        return;
    }
    let pids = workers
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let deadline = Instant::now() + PROCESS_WAIT;
    loop {
        let result = process_status(&pids);
        if result.status.code() == Some(1) && result.stdout.is_empty() {
            println!("preview-workers-reaped={pids}");
            return;
        }
        assert!(
            result.status.success(),
            "could not check preview worker {pids}"
        );
        assert!(
            Instant::now() < deadline,
            "preview worker still has a process entry: {pids}"
        );
        thread::sleep(POLL_INTERVAL);
    }
}

fn process_status(pids: &str) -> std::process::Output {
    crate::system::ProcessService::create_command("/bin/ps")
        .args(["-p", pids, "-o", "stat="])
        .output()
        .unwrap()
}

fn preview_workers() -> Vec<u32> {
    let processes = crate::system::ProcessService::create_command("/bin/ps")
        .args(["-ax", "-o", "pid=,ppid=,stat=,comm="])
        .output()
        .unwrap();
    assert!(processes.status.success());
    String::from_utf8_lossy(&processes.stdout)
        .lines()
        .filter_map(owned_worker)
        .collect()
}

fn owned_worker(line: &str) -> Option<u32> {
    let mut fields = line.split_whitespace();
    let pid: u32 = fields.next()?.parse().expect("ps emitted an invalid PID");
    let parent: u32 = fields
        .next()?
        .parse()
        .expect("ps emitted an invalid parent PID");
    let state = fields.next()?;
    let command = fields.collect::<Vec<_>>().join(" ");
    let executable = Path::new(&command).file_name()?;
    (parent == process::id() && !state.contains('Z') && executable == "kdv-preview-worker")
        .then_some(pid)
}
