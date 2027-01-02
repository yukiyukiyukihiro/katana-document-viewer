use gpui::{Modifiers, VisualTestAppContext, WindowHandle, point, px};
use katana_document_viewer_gpui::DocumentPreview;
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

pub(super) type Window = WindowHandle<DocumentPreview>;
type Pixel = [u8; RGBA_CHANNELS];
const RGBA_CHANNELS: usize = 4;
const WAIT_LIMIT: Duration = Duration::from_secs(50);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
use super::verify_constants::*;

#[path = "office.rs"]
mod office;

pub(super) fn check_office_first(cx: &mut VisualTestAppContext, window: Window, file: &str) {
    office::check_first(cx, window, file);
}

pub(super) fn check(
    cx: &mut VisualTestAppContext,
    window: Window,
    inputs: &Path,
    started: Instant,
    exercise_worker_crash: bool,
    first_frame_only: bool,
) {
    let blue_pixel = verify_first_frame(cx, window, started);
    if first_frame_only {
        println!("GPUI captured the first PDF frame through Metal");
        return;
    }
    verify_pdf_pages(cx, window, blue_pixel);
    office::check(cx, window, inputs);
    verify_spreadsheet(cx, window, inputs);
    verify_failures_and_reopen(cx, window, inputs, blue_pixel);
    if exercise_worker_crash {
        verify_worker_restart(cx, window, inputs, blue_pixel);
    }
    println!("GPUI pixels, page and sheet clicks, selection, errors and reopening passed");
}

fn verify_first_frame(cx: &mut VisualTestAppContext, window: Window, started: Instant) -> Pixel {
    wait_for(cx, window, |view| item(view, 0, PAGE_COUNT));
    let blue_pixel = center(&screenshot(cx, window));
    assert!(blue_pixel[2] > blue_pixel[0], "{blue_pixel:?}");
    println!("first-frame-ms={}", started.elapsed().as_secs_f64() * 1000.);
    blue_pixel
}

fn verify_pdf_pages(cx: &mut VisualTestAppContext, window: Window, blue_pixel: Pixel) {
    click(cx, window, SECOND_TAB_X, TAB_Y);
    wait_for(cx, window, |view| item(view, 1, PAGE_COUNT));
    let red_pixel = center(&screenshot(cx, window));
    assert!(red_pixel[0] > red_pixel[2], "{red_pixel:?}");
    click(cx, window, FIRST_TAB_X, TAB_Y);
    wait_for(cx, window, |view| item(view, 0, PAGE_COUNT));
    assert_eq!(center(&screenshot(cx, window)), blue_pixel);
}

fn verify_spreadsheet(cx: &mut VisualTestAppContext, window: Window, inputs: &Path) {
    let opened = Instant::now();
    reopen(cx, window, &inputs.join("kdv-zed-two-sheet.xlsx"));
    check_workbook(cx, window, opened);
}

pub(super) fn check_workbook(cx: &mut VisualTestAppContext, window: Window, opened: Instant) {
    wait_for(cx, window, |view| {
        view.active_item() == Some((0, PAGE_COUNT, FIRST_SHEET))
    });
    let _ = screenshot(cx, window);
    println!(
        "first-frame-ms.xlsx={}",
        opened.elapsed().as_secs_f64() * 1000.
    );
    click(cx, window, SECOND_TAB_X, TAB_Y);
    wait_for(cx, window, |view| {
        view.active_item() == Some((1, PAGE_COUNT, SHEET_TAB))
    });
    click(cx, window, BETA_CELL_X, BETA_CELL_Y);
    wait_for(cx, window, |view| {
        view.active_cell() == Some((1, 1, BETA_CELL))
    });
    click(cx, window, FIRST_TAB_X, TAB_Y);
    wait_for(cx, window, |view| {
        view.active_item() == Some((0, PAGE_COUNT, FIRST_SHEET))
    });
    println!("XLSX Alpha → Beta, B2 selection and return to Alpha passed");
}

fn verify_failures_and_reopen(
    cx: &mut VisualTestAppContext,
    window: Window,
    inputs: &Path,
    blue_pixel: Pixel,
) {
    reopen(cx, window, &inputs.join("missing.docx"));
    wait_for(cx, window, |view| view.error().is_some());
    reopen(cx, window, &inputs.join("kdv-zed-slide.pptx"));
    reopen(cx, window, &inputs.join("kdv-zed-two-page.pdf"));
    wait_for(cx, window, |view| {
        item(view, 0, PAGE_COUNT) && view.error().is_none()
    });
    assert_eq!(center(&screenshot(cx, window)), blue_pixel);
}

fn verify_worker_restart(
    cx: &mut VisualTestAppContext,
    window: Window,
    inputs: &Path,
    blue_pixel: Pixel,
) {
    let crashed = crate::lifecycle::terminate_only_preview_worker();
    click(cx, window, SECOND_TAB_X, TAB_Y);
    wait_for(cx, window, |view| {
        view.error()
            .is_some_and(|message| message.contains("preview worker"))
    });
    crate::lifecycle::wait_reaped(&[crashed]);
    reopen(cx, window, &inputs.join("kdv-zed-two-page.pdf"));
    wait_for(cx, window, |view| {
        item(view, 0, PAGE_COUNT) && view.error().is_none()
    });
    assert_eq!(center(&screenshot(cx, window)), blue_pixel);
}

pub(super) fn reopen(cx: &mut VisualTestAppContext, window: Window, path: &Path) {
    cx.update(|app| {
        window
            .root(app)
            .unwrap()
            .update(app, |view, view_cx| view.open(path.to_path_buf(), view_cx))
    });
}

pub(super) fn click(cx: &mut VisualTestAppContext, window: Window, x: f32, y: f32) {
    draw(cx, window);
    cx.simulate_click(window.into(), point(px(x), px(y)), Modifiers::default());
}

fn draw(cx: &mut VisualTestAppContext, window: Window) {
    cx.update_window(window.into(), |_, window, app| window.draw(app).clear(app))
        .unwrap();
    cx.run_until_parked();
}

pub(super) fn screenshot(cx: &mut VisualTestAppContext, window: Window) -> image::RgbaImage {
    draw(cx, window);
    cx.capture_screenshot(window.into()).unwrap()
}

fn center(image: &image::RgbaImage) -> Pixel {
    image.get_pixel(image.width() / 2, image.height() / 2).0
}

fn item(view: &DocumentPreview, index: usize, count: usize) -> bool {
    view.active_item()
        .is_some_and(|(current, total, _)| (current, total) == (index, count))
}

pub(super) fn wait_for(
    cx: &mut VisualTestAppContext,
    window: Window,
    predicate: impl Fn(&DocumentPreview) -> bool,
) {
    let limit = Instant::now() + WAIT_LIMIT;
    loop {
        draw(cx, window);
        let ready = cx.update(|app| {
            let view = window.root(app).unwrap().read(app);
            !view.is_loading() && predicate(view)
        });
        if ready {
            return;
        }
        if Instant::now() >= limit {
            report_timeout(cx, window);
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn report_timeout(cx: &mut VisualTestAppContext, window: Window) -> ! {
    cx.update(|app| {
        let view = window.root(app).unwrap().read(app);
        panic!(
            "preview state did not match. item={:?} cell={:?} error={:?} loading={}",
            view.active_item(),
            view.active_cell(),
            view.error(),
            view.is_loading()
        );
    })
}
