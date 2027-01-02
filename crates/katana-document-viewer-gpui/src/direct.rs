use std::{io, path::PathBuf, thread};

/// 比較では処理経路を揃え、KDVのリンク先とプロセス境界だけを変える。
pub(crate) struct LinkedWorker {
    pub input: io::PipeWriter,
    pub output: io::PipeReader,
    pub task: thread::JoinHandle<io::Result<()>>,
}

impl LinkedWorker {
    pub(crate) fn open(document: PathBuf, office_workers: PathBuf) -> io::Result<Self> {
        let (commands, input) = io::pipe()?;
        let (output, replies) = io::pipe()?;
        let task = thread::Builder::new()
            .name("kdv-preview-linked".into())
            .spawn(move || {
                let mut replies = io::BufWriter::new(replies);
                crate::worker::DocumentWorker::serve(
                    &document,
                    &office_workers,
                    commands,
                    &mut replies,
                )
            })?;
        Ok(Self {
            input,
            output,
            task,
        })
    }
}
