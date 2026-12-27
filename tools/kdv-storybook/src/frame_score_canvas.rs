use super::{Canvas, KucThemeBridge, StorybookPalette, SurfaceArea};

pub(super) fn render_score_canvas(
    scene: &crate::preview::PreviewScene,
    width: usize,
    height: usize,
    layout_scale: f32,
    raster_scale: f32,
    dark: bool,
) -> Canvas {
    let mut canvas = Canvas::new_scaled_with_raster_scale(
        width,
        height,
        layout_scale,
        raster_scale,
        StorybookPalette::new(dark).preview_background(),
    )
    .with_reference_capture_image_surface_extents();
    KucThemeBridge::document_host_with_typography(scene.theme.clone(), scene.document_typography)
        .render(
            &mut canvas,
            scene.tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width,
                height,
                scroll_y: 0.0,
            },
        );
    canvas
}
