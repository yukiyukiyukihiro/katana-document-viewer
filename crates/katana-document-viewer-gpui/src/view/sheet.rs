use super::DocumentPreview;
use crate::protocol::{Cell, PreviewCommand, SheetHeader};
use gpui::{AnyElement, Context, IntoElement, ScrollEvent, SharedString, div, prelude::*, px, rgb};

const CELL_BACKGROUND: u32 = 0xffffff;
const SELECTED_CELL_BACKGROUND: u32 = 0xd3e5fb;
const CELL_BORDER: u32 = 0xd8dfeb;
const ACTIVE_CELL_BORDER: u32 = 0x215ba7;
const SCROLL_LINE_HEIGHT: f32 = 24.;

pub(super) fn render(sheet: &SheetHeader, cx: &Context<DocumentPreview>) -> AnyElement {
    let origin = (sheet.scroll_x, sheet.scroll_y);
    let max = (
        sheet.total_width.saturating_sub(sheet.viewport_width),
        sheet.total_height.saturating_sub(sheet.viewport_height),
    );
    div()
        .id("kdv-sheet")
        .relative()
        .size_full()
        .overflow_hidden()
        .children(sheet.cells.iter().map(|cell| render_cell(cell, cx)))
        .on_scroll(cx.listener(move |view, event: &ScrollEvent, _, cx| {
            let delta = event.delta.pixel_delta(px(SCROLL_LINE_HEIGHT));
            let x = (origin.0 as f32 - delta.x.as_f32()).clamp(0., max.0 as f32) as u32;
            let y = (origin.1 as f32 - delta.y.as_f32()).clamp(0., max.1 as f32) as u32;
            if (x, y) != origin {
                view.dispatch(PreviewCommand::Scroll { x, y }, cx);
            }
        }))
        .into_any_element()
}

fn render_cell(cell: &Cell, cx: &Context<DocumentPreview>) -> impl IntoElement + use<> {
    let command = PreviewCommand::Select {
        row: cell.row,
        column: cell.column,
    };
    let id = SharedString::from(format!("kdv-cell-{}-{}", cell.row, cell.column));
    let (background, border) = cell_colors(cell);
    div()
        .id(id)
        .absolute()
        .left(px(cell.x as f32))
        .top(px(cell.y as f32))
        .w(px(cell.width as f32))
        .h(px(cell.height as f32))
        .bg(rgb(background))
        .border_1()
        .border_color(rgb(border))
        .text_sm()
        .px_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .cursor_pointer()
        .child(SharedString::from(cell.text.clone()))
        .on_click(cx.listener(move |view, _, _, cx| view.dispatch(command, cx)))
}

fn cell_colors(cell: &Cell) -> (u32, u32) {
    let background = if cell.selected {
        SELECTED_CELL_BACKGROUND
    } else {
        CELL_BACKGROUND
    };
    let border = if cell.active {
        ACTIVE_CELL_BORDER
    } else {
        CELL_BORDER
    };
    (background, border)
}
