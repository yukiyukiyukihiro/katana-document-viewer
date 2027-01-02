use gpui::{
    AppContext, Bounds, Context, VisualTestAppContext, WindowBounds, WindowHandle, WindowOptions,
    point, px, size,
};
use katana_document_viewer_gpui::{DocumentPreview, PreviewWorker};
use std::{env, path::PathBuf, sync::mpsc, time::Instant};

const WINDOW_ORIGIN: f32 = -10_000.;
const WINDOW_WIDTH: f32 = 780.;
const WINDOW_HEIGHT: f32 = 620.;
type PreviewWindow = WindowHandle<DocumentPreview>;

pub(super) fn run() {
    let args = Options::from_arguments();
    let mut cx = VisualTestAppContext::new(gpui_platform::current_platform(false));
    let started = Instant::now();
    let probe = Probe::from_environment();
    let window = open_hidden(
        &mut cx,
        args.worker,
        args.fixtures.join(probe.file()),
        args.linked,
    );
    probe.check(&mut cx, window, &args.fixtures, started, args.linked);
    close_and_verify_reaping(&mut cx, window, args.linked);
}

enum Probe {
    Full,
    Pdf,
    Pptx,
    Xlsx,
}

impl Probe {
    fn from_environment() -> Self {
        let probe = env::var_os("KDV_PREVIEW_PROBE");
        match probe.as_deref().and_then(std::ffi::OsStr::to_str) {
            None => Self::Full,
            Some("pdf") => Self::Pdf,
            Some("pptx") => Self::Pptx,
            Some("xlsx") => Self::Xlsx,
            Some(other) => panic!("unknown preview probe {other}"),
        }
    }

    fn file(&self) -> &'static str {
        match self {
            Self::Full | Self::Pdf => "kdv-zed-two-page.pdf",
            Self::Pptx => "kdv-zed-slide.pptx",
            Self::Xlsx => "kdv-zed-two-sheet.xlsx",
        }
    }

    fn check(
        &self,
        cx: &mut VisualTestAppContext,
        window: PreviewWindow,
        fixtures: &std::path::Path,
        started: Instant,
        linked: bool,
    ) {
        match self {
            Self::Pptx => crate::verify::check_office_first(cx, window, self.file()),
            Self::Xlsx => {
                crate::verify::check_workbook(cx, window, started);
                check_sheet_details(cx, window, fixtures);
            }
            Self::Full | Self::Pdf => {
                let crash = !linked && env::var_os("KDV_PREVIEW_MEASURE_ONLY").is_none();
                crate::verify::check(
                    cx,
                    window,
                    fixtures,
                    started,
                    crash,
                    matches!(self, Self::Pdf),
                );
                if matches!(self, Self::Full) {
                    check_sheet_details(cx, window, fixtures);
                }
            }
        }
    }
}

fn check_sheet_details(
    cx: &mut VisualTestAppContext,
    window: PreviewWindow,
    fixtures: &std::path::Path,
) {
    if env::var_os("KDV_PREVIEW_MEASURE_ONLY").is_none() {
        crate::sheet_scroll::check(cx, window, fixtures);
        crate::sheet_wrap::check(cx, window, fixtures);
    }
}

struct Options {
    fixtures: PathBuf,
    worker: PreviewWorker,
    linked: bool,
}

impl Options {
    fn from_arguments() -> Self {
        let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
        let [fixtures, executable, office_workers, mode @ ..] = args.as_slice() else {
            panic!(
                "expected fixtures, preview worker, Office worker directory, and an optional mode"
            );
        };
        let linked = match mode {
            [] => false,
            [mode] if mode.as_os_str() == "process" => false,
            [mode] if mode.as_os_str() == "direct" => true,
            _ => panic!("expected process or direct"),
        };
        assert!(
            cfg!(feature = "worker") || !linked,
            "the direct comparison requires the worker feature"
        );
        Self {
            fixtures: fixtures.canonicalize().unwrap(),
            worker: PreviewWorker {
                executable: executable.canonicalize().unwrap(),
                office_worker_directory: office_workers.canonicalize().unwrap(),
            },
            linked,
        }
    }
}

fn hidden_window_options() -> WindowOptions {
    WindowOptions {
        focus: false,
        show: false,
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(WINDOW_ORIGIN), px(WINDOW_ORIGIN)),
            size: size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)),
        })),
        ..WindowOptions::default()
    }
}

fn open_hidden(
    cx: &mut VisualTestAppContext,
    worker: PreviewWorker,
    document: PathBuf,
    linked: bool,
) -> PreviewWindow {
    let opening = cx.update(|app| {
        app.open_window(hidden_window_options(), move |_, app| {
            app.new(|view| build_view(worker, document, linked, view))
        })
    });
    let (send, opened) = mpsc::channel();
    cx.spawn(async move {
        let _ = send.send(opening.await);
    })
    .detach();
    cx.run_until_parked();
    opened
        .try_recv()
        .expect("GPUI did not complete the hidden window open")
        .unwrap()
}

fn build_view(
    worker: PreviewWorker,
    document: PathBuf,
    linked: bool,
    cx: &mut Context<DocumentPreview>,
) -> DocumentPreview {
    if linked {
        #[cfg(feature = "worker")]
        return DocumentPreview::new_linked_for_comparison(
            worker.office_worker_directory,
            document,
            cx,
        );
        #[cfg(not(feature = "worker"))]
        unreachable!("direct comparison requires the worker feature");
    }
    DocumentPreview::new(worker, document, cx)
}

fn close_and_verify_reaping(cx: &mut VisualTestAppContext, window: PreviewWindow, linked: bool) {
    let pids = crate::lifecycle::wait_for_workers(usize::from(!linked));
    cx.update_window(window.into(), |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    crate::lifecycle::wait_for_workers(0);
    crate::lifecycle::wait_reaped(&pids);
}
