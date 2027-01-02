use super::DocumentPreview;
use crate::frame::{Page, PreviewFrame, Surface};
use crate::protocol::PreviewCommand;
use gpui::{
    AnyElement, Context, IntoElement, ObjectFit, Render, Window, canvas, div, img, prelude::*, px,
    rgb,
};

#[path = "sheet.rs"]
mod sheet;

const PREVIEW_TEXT: u32 = 0x192334;
const PREVIEW_BACKGROUND: u32 = 0xf0f2f6;
const ERROR_TEXT: u32 = 0x9c2424;
const BUTTON_BACKGROUND: u32 = 0xe0e6ef;
const BUTTON_WIDTH: f32 = 76.;
const BUTTON_HEIGHT: f32 = 32.;
const DISABLED_BUTTON_OPACITY: f32 = 0.5;

impl Render for DocumentPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = div()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_color(rgb(PREVIEW_TEXT))
            .bg(rgb(PREVIEW_BACKGROUND))
            .when_some(self.error.clone(), |element, error| {
                element.child(div().p_2().text_color(rgb(ERROR_TEXT)).child(error))
            });
        if let Some(frame) = &self.frame {
            content.child(render_document(self, frame, cx))
        } else {
            content.when(self.is_loading(), |element| {
                element.child(div().p_2().child("Opening document…"))
            })
        }
    }
}

fn render_document(
    view: &DocumentPreview,
    frame: &PreviewFrame,
    cx: &Context<DocumentPreview>,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(toolbar(
            frame,
            view.client.is_some() && !view.is_loading(),
            cx,
        ))
        .children(
            frame
                .diagnostics
                .iter()
                .cloned()
                .map(|message| div().px_2().child(message)),
        )
        .child(render_viewport(view, &frame.surface, cx))
}

fn render_viewport(
    view: &DocumentPreview,
    surface: &Surface,
    cx: &Context<DocumentPreview>,
) -> impl IntoElement + use<> {
    let surface = match surface {
        Surface::Page(page) => render_page(page),
        Surface::Sheet(sheet) => sheet::render(sheet, cx),
    };
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(surface)
        .child(measure(view, cx))
}

fn toolbar(
    frame: &PreviewFrame,
    ready: bool,
    cx: &Context<DocumentPreview>,
) -> impl IntoElement + use<> {
    let previous = button(
        "kdv-previous",
        "Previous",
        PreviewCommand::Previous,
        ready && frame.index > 0,
        cx,
    );
    let next = button(
        "kdv-next",
        "Next",
        PreviewCommand::Next,
        ready && frame.index + 1 < frame.count,
        cx,
    );
    let label = format!("{} {} / {}", frame.label, frame.index + 1, frame.count);
    div()
        .flex()
        .items_center()
        .gap_2()
        .p_2()
        .child(previous)
        .child(next)
        .child(label)
}

fn button(
    id: &'static str,
    text: &'static str,
    command: PreviewCommand,
    enabled: bool,
    cx: &Context<DocumentPreview>,
) -> impl IntoElement + use<> {
    div()
        .id(id)
        .flex()
        .w(px(BUTTON_WIDTH))
        .h(px(BUTTON_HEIGHT))
        .items_center()
        .justify_center()
        .rounded_md()
        .bg(rgb(BUTTON_BACKGROUND))
        .child(text)
        .when(!enabled, |element| element.opacity(DISABLED_BUTTON_OPACITY))
        .when(enabled, |element| {
            element
                .cursor_pointer()
                .on_click(cx.listener(move |view, _, _, cx| view.dispatch(command, cx)))
        })
}

fn render_page(page: &Page) -> AnyElement {
    div()
        .id("kdv-page")
        .flex()
        .justify_center()
        .size_full()
        .aria_label(page.label.clone())
        .child(
            img(page.image.clone())
                .w(page.width)
                .h(page.height)
                .max_w_full()
                .max_h_full()
                .object_fit(ObjectFit::Contain),
        )
        .into_any_element()
}

fn measure(view: &DocumentPreview, cx: &Context<DocumentPreview>) -> impl IntoElement + use<> {
    let entity = cx.weak_entity();
    let previous = view.viewport;
    let busy = view.is_loading();
    canvas(
        move |bounds, window, _| {
            let width = u32::from(bounds.size.width).max(1);
            let height = u32::from(bounds.size.height).max(1);
            if !busy && previous != Some((width, height)) {
                window.on_next_frame(move |_, cx| {
                    let _ = entity.update(cx, |view, cx| view.resize(width, height, cx));
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}
