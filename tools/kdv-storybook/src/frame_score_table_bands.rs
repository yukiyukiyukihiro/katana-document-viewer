use super::{
    Canvas, KucThemeBridge, StorybookPalette, SurfaceArea, TABLE_RASTER_SCALE,
    TABLE_VIEWPORT_HEIGHT, TABLE_VIEWPORT_WIDTH, UiNode, stable_table_header_fill_starts,
};
const TABLE_COLOR_MASK: u32 = 0x00ff_ffff;
const TABLE_ROW_PIXEL_THRESHOLD: usize = 300;
pub(super) fn find_table(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == katana_ui_core::render_model::UiNodeKind::Grid
        && node
            .props()
            .grid
            .cells
            .first()
            .is_some_and(|cell| cell.text == "Feature")
    {
        return Some(node);
    }
    node.children().iter().find_map(find_table)
}
pub(super) fn table_target_positions(
    scene: &crate::preview::PreviewScene,
) -> Result<(f32, katana_document_viewer::ViewerRect), Box<dyn std::error::Error>> {
    let target = |needle: &str| {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(needle))
            .ok_or_else(|| format!("target missing: {needle}"))
    };
    Ok((
        target("Feature | Status | Notes")?.rect.y,
        target("| Header |")?.rect,
    ))
}

pub(super) fn table_header_starts(
    scene: &crate::preview::PreviewScene,
    scroll_y: f32,
    bottom: f32,
) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
    let canvas = render_table_viewport(scene, scroll_y);
    let [red, green, blue, _] = scene
        .theme
        .color("table-header-background")
        .ok_or("theme missing")?;
    let color = u32::from_be_bytes([0, red, green, blue]);
    let target_end = ((bottom - scroll_y).max(0.0) * TABLE_RASTER_SCALE).ceil() as usize;
    let occupied = canvas
        .pixels()
        .chunks(canvas.width())
        .take(target_end)
        .map(|row| {
            row.iter()
                .filter(|pixel| **pixel & TABLE_COLOR_MASK == color)
                .count()
                > TABLE_ROW_PIXEL_THRESHOLD
        });
    Ok(stable_table_header_fill_starts(occupied))
}
fn render_table_viewport(scene: &crate::preview::PreviewScene, scroll_y: f32) -> Canvas {
    let mut canvas = Canvas::new_scaled_with_raster_scale(
        TABLE_VIEWPORT_WIDTH,
        TABLE_VIEWPORT_HEIGHT,
        TABLE_RASTER_SCALE,
        TABLE_RASTER_SCALE,
        StorybookPalette::new(true).preview_background(),
    );
    KucThemeBridge::document_host_with_typography(scene.theme.clone(), scene.document_typography)
        .render(
            &mut canvas,
            scene.tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: TABLE_VIEWPORT_WIDTH,
                height: TABLE_VIEWPORT_HEIGHT,
                scroll_y,
            },
        );
    canvas
}
