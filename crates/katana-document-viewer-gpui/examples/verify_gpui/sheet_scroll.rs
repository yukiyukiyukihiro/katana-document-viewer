use crate::verify::{Window, click, reopen, screenshot, wait_for};
use crate::verify_constants::{
    BETA_CELL, BETA_CELL_X, BETA_CELL_Y, FIRST_TAB_X, PAGE_COUNT, SECOND_TAB_X, SHEET_TAB, TAB_Y,
};
use gpui::{
    App, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ScrollDelta,
    ScrollEvent, TouchPhase, VisualTestAppContext, point, px,
};
use image::RgbaImage;
use std::path::Path;

/* WHY: B2の左罫線を切り、文字の輪郭をクリップ境界から離して画素を比較する。 */
const HORIZONTAL_SCROLL: u32 = 92;
const SCROLL_FIRST_DELTA: f32 = 44.5;
const FIRST_ROW_Y: f32 = 60.5;
const VISIBLE_B2_WIDTH: u32 = 88;
const SAMPLE_TOP: u32 = 76;
const SAMPLE_BOTTOM: u32 = 96;
const DARK_TEXT_MAX: u8 = 110;
const RGB_CHANNELS: usize = 3;
const ACTIVE_BORDER_RGB: [u8; RGB_CHANNELS] = [0x21, 0x5b, 0xa7];

pub(super) fn check(cx: &mut VisualTestAppContext, window: Window, inputs: &Path) {
    select_beta_cell(cx, window, inputs);
    let before = screenshot(cx, window);
    click(cx, window, FIRST_TAB_X, FIRST_ROW_Y);
    wait_for(cx, window, |view| {
        matches!(view.active_cell(), Some((0, 0, _)))
    });
    scroll_preview(cx, window);
    wait_for(cx, window, |view| {
        view.active_cell() == Some((1, 1, BETA_CELL))
    });
    let after = screenshot(cx, window);
    let scale = cx
        .update_window(window.into(), |_, native_window, _| {
            native_window.scale_factor()
        })
        .unwrap();
    assert_visible_pixels(&before, &after, scale);
    println!("XLSX retains both scroll events and the cell click during rendering");
}

fn select_beta_cell(cx: &mut VisualTestAppContext, window: Window, inputs: &Path) {
    reopen(cx, window, &inputs.join("kdv-zed-scroll.xlsx"));
    wait_for(cx, window, |view| {
        view.active_item() == Some((0, PAGE_COUNT, "Alpha"))
    });
    click(cx, window, SECOND_TAB_X, TAB_Y);
    wait_for(cx, window, |view| {
        view.active_item() == Some((1, PAGE_COUNT, SHEET_TAB))
    });
    click(cx, window, BETA_CELL_X, BETA_CELL_Y);
    wait_for(cx, window, |view| {
        view.active_cell() == Some((1, 1, BETA_CELL))
    });
}

fn scroll_preview(cx: &mut VisualTestAppContext, window: Window) {
    /* WHY: 同じウィンドウ更新中に入力し、最初のワーカー応答が後続入力より先に反映されるのを防ぐ。 */
    cx.update_window(window.into(), |_, window, app| {
        for delta in [
            SCROLL_FIRST_DELTA,
            HORIZONTAL_SCROLL as f32 - SCROLL_FIRST_DELTA,
        ] {
            let event = ScrollEvent {
                position: point(px(BETA_CELL_X), px(BETA_CELL_Y)),
                delta: ScrollDelta::Pixels(point(px(-delta), px(0.))),
                touch_phase: TouchPhase::Moved,
                ..ScrollEvent::default()
            };
            window.dispatch_event(event.to_platform_input(), app);
        }
        click_while_scrolling(window, app);
    })
    .unwrap();
}

fn click_while_scrolling(window: &mut gpui::Window, app: &mut App) {
    let position = point(px(BETA_CELL_X), px(BETA_CELL_Y));
    let press = MouseDownEvent {
        position,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    };
    let release = MouseUpEvent {
        position,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
    };
    window.dispatch_event(press.to_platform_input(), app);
    window.dispatch_event(release.to_platform_input(), app);
}

fn assert_visible_pixels(before: &RgbaImage, after: &RgbaImage, scale: f32) {
    let physical = |position| (position as f32 * scale).round() as u32;
    let offset = physical(HORIZONTAL_SCROLL);
    let mut text_pixels = 0;
    let mut border_pixels = 0;
    for y in physical(SAMPLE_TOP)..physical(SAMPLE_BOTTOM) {
        for x in 0..physical(VISIBLE_B2_WIDTH) {
            let expected = before.get_pixel(x + offset, y);
            let actual = after.get_pixel(x, y);
            assert_eq!(actual, expected, "scrolled B2 changed at ({x}, {y})");
            text_pixels += usize::from(
                expected.0[..RGB_CHANNELS]
                    .iter()
                    .all(|channel| *channel < DARK_TEXT_MAX),
            );
            border_pixels += usize::from(expected.0[..RGB_CHANNELS] == ACTIVE_BORDER_RGB);
        }
    }
    assert!(
        text_pixels > 0 && border_pixels > 0,
        "the sample must include B2 text and its right border, found {text_pixels} text and {border_pixels} border pixels"
    );
    println!(
        "XLSX scrolled B2 pixel comparison: {text_pixels} text and {border_pixels} active border pixels"
    );
}
