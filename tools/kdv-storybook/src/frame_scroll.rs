use super::{FrameRenderRequest, PreviewScrollRedraw, StorybookFrameRenderer};
use crate::canvas::{Canvas, SurfaceArea};
use crate::frame_status::StorybookFrameStatus;

use crate::palette::StorybookPalette;
use crate::preview::PreviewScene;

#[path = "frame_scroll_support.rs"]
mod support;
use support::{
    no_scroll_redraw, scroll_band, scroll_canvas, scroll_delta, scroll_redraw_result, scroll_scene,
};

impl StorybookFrameRenderer {
    #[cfg(test)]
    pub fn redraw_preview_scroll_delta(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
    ) -> bool {
        Self::redraw_preview_scroll_delta_with_result(canvas, request, previous_scroll_y).is_some()
    }

    pub fn redraw_preview_scroll_delta_with_result(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
    ) -> Option<PreviewScrollRedraw> {
        Self::redraw_preview_scroll_delta_with_mode(canvas, request, previous_scroll_y, true)
    }

    pub(crate) fn redraw_preview_scroll_delta_with_mode(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        previous_scroll_y: f32,
        scroll_source_canvas: bool,
    ) -> Option<PreviewScrollRedraw> {
        let scene = scroll_scene(request)?;
        let area = FrameRenderRequest::preview_area(request);
        let content_height = area.height;
        let (delta, absolute_delta) =
            scroll_delta(scene, request, previous_scroll_y, content_height)?;
        if delta == 0 {
            return Some(no_scroll_redraw(area, content_height));
        }
        if scroll_source_canvas && !scroll_canvas(canvas, area, content_height, delta) {
            return None;
        }
        let (band_y, band_height, band_scroll_y) =
            scroll_band(scene, request, content_height, delta, absolute_delta);
        Self::draw_scroll_band(
            canvas,
            request,
            scene,
            area,
            band_y,
            band_height,
            band_scroll_y,
        );
        Some(scroll_redraw_result(
            area,
            content_height,
            delta,
            band_y,
            band_height,
        ))
    }

    fn draw_scroll_band(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        scene: &PreviewScene,
        area: SurfaceArea,
        band_y: usize,
        band_height: usize,
        band_scroll_y: f32,
    ) {
        let palette = StorybookPalette::new(request.dark);
        canvas.fill_rect(
            area.x,
            area.y.saturating_add(band_y),
            area.width,
            band_height,
            palette.preview_background(),
        );
        Self::render_preview_content_direct(
            canvas,
            scene,
            SurfaceArea {
                x: area.x,
                y: area.y.saturating_add(band_y),
                width: area.width,
                height: area.height,
                scroll_y: band_scroll_y,
            },
            None,
            None,
            0,
        );
        Self::restore_below_preview_after_scroll_delta(canvas, request, scene, area, palette);
    }

    pub(crate) fn restore_below_preview_after_scroll_delta(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        scene: &PreviewScene,
        area: SurfaceArea,
        palette: StorybookPalette,
    ) {
        let below_preview_y = area.y.saturating_add(area.height);
        if below_preview_y < request.height {
            canvas.fill_rect(
                area.x,
                below_preview_y,
                area.width,
                request.height.saturating_sub(below_preview_y),
                palette.background(),
            );
        }
        StorybookFrameStatus::draw(
            canvas,
            scene,
            area.x,
            crate::layout::FrameLayout::preview_status_y(request.height),
            palette,
            request.last_command_label,
        );
    }
}
