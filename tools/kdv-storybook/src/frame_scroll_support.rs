use super::{FrameRenderRequest, PreviewScrollRedraw};
use crate::canvas::{Canvas, SurfaceArea};
use crate::preview::PreviewScene;

const SCROLL_REDRAW_OVERSCAN: usize = 32;

pub(super) fn no_scroll_redraw(area: SurfaceArea, content_height: usize) -> PreviewScrollRedraw {
    PreviewScrollRedraw {
        area_x: area.x,
        area_y: area.y,
        area_width: area.width,
        content_height,
        logical_delta_y: 0,
        band_y: 0,
        band_height: 0,
    }
}

pub(super) fn scroll_canvas(
    canvas: &mut Canvas,
    area: SurfaceArea,
    content_height: usize,
    delta: isize,
) -> bool {
    canvas.scroll_rect_vertically(area.x, area.y, area.width, content_height, -delta)
}

pub(super) fn scroll_scene<'a>(request: &'a FrameRenderRequest<'_>) -> Option<&'a PreviewScene> {
    if request.hovered_node_id.is_some()
        || request.hovered_action_node_id.is_some()
        || request.task_context_menu.is_some()
    {
        return None;
    }
    let scene = request.scene?;
    (scene.mode == katana_document_viewer::ViewerMode::Document
        && !scene.fullscreen_diagram_active())
    .then_some(scene)
}

pub(super) fn scroll_delta(
    scene: &PreviewScene,
    request: &FrameRenderRequest<'_>,
    previous_scroll_y: f32,
    content_height: usize,
) -> Option<(isize, usize)> {
    let previous = previous_scroll_y.round().max(0.0) as isize;
    let current = request.scroll_y.round().max(0.0) as isize;
    let delta = current.saturating_sub(previous);
    if delta == 0 {
        return Some((0, 0));
    }
    if scene.needs_full_preview_redraw_for_scroll(
        previous_scroll_y,
        request.scroll_y,
        content_height,
    ) || delta < 0
    {
        return None;
    }
    let absolute_delta = delta.unsigned_abs();
    (absolute_delta > 0 && absolute_delta < content_height).then_some((delta, absolute_delta))
}

pub(super) fn scroll_band(
    scene: &PreviewScene,
    request: &FrameRenderRequest<'_>,
    content_height: usize,
    delta: isize,
    absolute_delta: usize,
) -> (usize, usize, f32) {
    if delta <= 0 {
        return (0, absolute_delta, request.scroll_y);
    }
    let default_band_y = content_height.saturating_sub(absolute_delta + SCROLL_REDRAW_OVERSCAN);
    let band_y = scene.scroll_redraw_band_y_for_downward_scroll(
        request.scroll_y,
        content_height,
        default_band_y,
    );
    (
        band_y,
        content_height.saturating_sub(band_y),
        request.scroll_y + band_y as f32,
    )
}

pub(super) fn scroll_redraw_result(
    area: SurfaceArea,
    content_height: usize,
    delta: isize,
    band_y: usize,
    band_height: usize,
) -> PreviewScrollRedraw {
    PreviewScrollRedraw {
        area_x: area.x,
        area_y: area.y,
        area_width: area.width,
        content_height,
        logical_delta_y: -delta,
        band_y,
        band_height,
    }
}
