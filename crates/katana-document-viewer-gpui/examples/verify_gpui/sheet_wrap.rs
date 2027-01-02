use crate::verify::{Window, reopen, screenshot, wait_for};
use crate::verify_constants::TEXT_DARKNESS;
use gpui::VisualTestAppContext;
use image::RgbaImage;
use std::{ops::Range, path::Path};

const COLUMN_WIDTH: u32 = 90;
const LEFT_INSET: u32 = 5;
const RIGHT_INSET: u32 = 84;
const FIRST_LINE: Range<u32> = 51..68;
const LOWER_LINES: Range<u32> = 76..107;
const RGB_CHANNELS: usize = 3;

pub(super) fn check(cx: &mut VisualTestAppContext, window: Window, fixtures: &Path) {
    reopen(cx, window, &fixtures.join("kdv-zed-wrap.xlsx"));
    wait_for(cx, window, |view| {
        matches!(view.active_cell(), Some((0, 0, _)))
    });
    let image = screenshot(cx, window);
    let scale = cx
        .update_window(window.into(), |_, native_window, _| {
            native_window.scale_factor()
        })
        .unwrap();
    let wrapped_first = ink(&image, scale, 0, FIRST_LINE);
    let unwrapped_first = ink(&image, scale, 1, FIRST_LINE);
    let wrapped_lower = ink(&image, scale, 0, LOWER_LINES);
    let unwrapped_lower = ink(&image, scale, 1, LOWER_LINES);
    assert!(
        wrapped_first > 0 && unwrapped_first > 0,
        "both cells must contain text"
    );
    assert!(
        wrapped_lower > 0,
        "wrap-enabled XLSX cell has no lower line of text"
    );
    assert_eq!(
        unwrapped_lower, 0,
        "nowrap XLSX cell has a lower line of text"
    );
    println!("XLSX lower-line text pixels: wrap {wrapped_lower}, nowrap {unwrapped_lower}");
}

fn ink(image: &RgbaImage, scale: f32, column: u32, rows: Range<u32>) -> usize {
    let physical = |value| (value as f32 * scale).round() as u32;
    let offset = column * COLUMN_WIDTH;
    let columns = physical(offset + LEFT_INSET)..physical(offset + RIGHT_INSET);
    let rows = physical(rows.start)..physical(rows.end);
    image
        .enumerate_pixels()
        .filter(|(x, y, pixel)| {
            columns.contains(x)
                && rows.contains(y)
                && pixel.0[..RGB_CHANNELS]
                    .iter()
                    .all(|channel| *channel < TEXT_DARKNESS)
        })
        .count()
}
