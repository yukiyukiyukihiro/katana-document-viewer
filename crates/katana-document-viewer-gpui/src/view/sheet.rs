use super::DocumentPreview;
use crate::protocol::{Cell, SheetHeader};
use gpui::{
    AnyElement, Context, Div, IntoElement, ScrollEvent, SharedString, div, prelude::*, px, rgb,
};

const CELL_BACKGROUND: u32 = 0xffffff;
const SELECTED_CELL_BACKGROUND: u32 = 0xd3e5fb;
const CELL_BORDER: u32 = 0xd8dfeb;
const ACTIVE_CELL_BORDER: u32 = 0x215ba7;
const SCROLL_LINE_HEIGHT: f32 = 24.;

pub(super) fn render(sheet: &SheetHeader, cx: &Context<DocumentPreview>) -> AnyElement {
    div()
        .id("kdv-sheet")
        .relative()
        .size_full()
        .overflow_hidden()
        .children(sheet.cells.iter().map(|cell| render_cell(cell, cx)))
        .on_scroll(cx.listener(|view, event: &ScrollEvent, _, cx| {
            view.scroll(event.delta.pixel_delta(px(SCROLL_LINE_HEIGHT)), cx);
        }))
        .into_any_element()
}

fn render_cell(cell: &Cell, cx: &Context<DocumentPreview>) -> impl IntoElement + use<> {
    let (row, column) = (cell.row, cell.column);
    let id = SharedString::from(format!("kdv-cell-{}-{}", cell.row, cell.column));
    let clip = cell.clipped_bounds;
    clip_cell(cell)
        .id(id)
        .absolute()
        .left(px(clip.x as f32))
        .top(px(clip.y as f32))
        .w(px(clip.width as f32))
        .h(px(clip.height as f32))
        .cursor_pointer()
        .on_click(cx.listener(move |view, _, _, cx| view.select_cell(row, column, cx)))
}

fn cell_content(cell: &Cell) -> Div {
    let (background, border) = cell_colors(cell);
    div()
        .bg(rgb(background))
        .border_1()
        .border_color(rgb(border))
        .text_sm()
        .px_1()
        .overflow_hidden()
        .whitespace_normal()
        .when(!cell.wrap_text, |element| element.whitespace_nowrap())
        .child(SharedString::from(cell.text.clone()))
}

fn clip_cell(cell: &Cell) -> Div {
    let content = cell_content(cell);
    let bounds = cell.bounds;
    let clip = cell.clipped_bounds;
    if bounds == clip {
        content
    } else {
        /* WHY: スクロール端ではセル全体を元の位置で描き、見える範囲だけを残す。 */
        div().overflow_hidden().child(
            content
                .absolute()
                .left(px(bounds.x.saturating_sub(clip.x) as f32))
                .top(px(bounds.y.saturating_sub(clip.y) as f32))
                .w(px(bounds.width as f32))
                .h(px(bounds.height as f32)),
        )
    }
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
