use gpui::{AppContext, WindowOptions};
use katana_document_viewer_gpui::{DocumentPreview, PreviewWorker, standalone_application};
use std::{env, io, path::PathBuf};

fn main() -> io::Result<()> {
    let arguments: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [document, preview_worker, office_workers] = arguments.as_slice() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a document, the preview worker, and the directory of Office workers",
        ));
    };
    let document = document.canonicalize()?;
    let worker = PreviewWorker {
        executable: preview_worker.canonicalize()?,
        office_worker_directory: office_workers.canonicalize()?,
    };
    standalone_application().run(move |cx| {
        let opening = cx.open_window(WindowOptions::default(), move |_, cx| {
            cx.new(|cx| DocumentPreview::new(worker, document, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                eprintln!("Could not open the preview: {error}");
                cx.update(|app| app.quit());
            }
        })
        .detach();
    });
    Ok(())
}
