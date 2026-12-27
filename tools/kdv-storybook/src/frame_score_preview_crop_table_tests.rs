use super::{
    Canvas, KucThemeBridge, PreviewBuilder, PreviewCrop, StorybookFixture, StorybookPalette,
    SurfaceArea, UiNode, ViewerTypographyConfig, ViewerViewport, linux_reference_table_gap,
    score_visual_interaction, stable_table_header_fill_starts,
};

const TABLE_VIEWPORT_WIDTH: usize = 748;
const TABLE_VIEWPORT_HEIGHT: usize = 792;
const TABLE_RASTER_SCALE: f32 = 2.0;
const WRAP_TABLE_WIDTH: f32 = 1187.0;
const WRAP_TABLE_HEIGHT: f32 = 600.0;
const WRAP_FONT_SIZE: u16 = 14;
const TABLE_GAP_TOLERANCE: f32 = 2.0;

#[test]
fn sample_table_uses_preview_theme_backgrounds() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        TABLE_VIEWPORT_WIDTH,
        TABLE_VIEWPORT_HEIGHT,
        true,
    )?;
    let table = find_table(scene.tree.root()).ok_or("sample table missing")?;
    let color = |name| -> Result<String, Box<dyn std::error::Error>> {
        let [red, green, blue, _] = scene.theme.color(name).ok_or("theme color missing")?;
        Ok(format!("#{red:02x}{green:02x}{blue:02x}"))
    };
    assert_eq!(
        Some(color("table-header-background")?.as_str()),
        table.props().grid.cells[0].appearance.fill_color.as_deref()
    );
    assert_eq!(
        Some(color("table-even-row-background")?.as_str()),
        table.props().grid.cells[6].appearance.fill_color.as_deref()
    );
    Ok(())
}
#[test]
fn table_header_pixels_follow_target_positions() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        TABLE_VIEWPORT_WIDTH,
        TABLE_VIEWPORT_HEIGHT,
        true,
    )?;
    let (basic_y, single) = table_target_positions(&scene)?;
    let single_y = single.y;
    let scroll_y = (basic_y - 20.0).max(0.0);
    let starts = table_header_starts(&scene, scroll_y, single_y + single.height)?;
    assert_eq!(
        starts.len(),
        3,
        "the three table headers must be visible: {starts:?}"
    );
    let pixel_gap = (starts[2] - starts[0]) as f32;
    let planned_gap = (single_y - basic_y) * TABLE_RASTER_SCALE;
    assert!(
        (pixel_gap - planned_gap).abs() <= TABLE_GAP_TOLERANCE,
        "table header pixels must follow target positions: {pixel_gap} vs {planned_gap}, bands={starts:?}, targets=({}, {})",
        basic_y,
        single_y
    );
    Ok(())
}

#[path = "frame_score_table_bands.rs"]
mod bands;
use bands::{find_table, table_header_starts, table_target_positions};
#[test]
fn linux_table_reference_records_the_expected_gap() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(linux_reference_table_gap()?, 434.0);
    Ok(())
}
#[test]
fn table_header_fill_detection_ignores_single_row_before_border() {
    let rows = [
        false, true, false, false, true, true, true, true, false, false, false, false, false, true,
        true, true,
    ];
    assert_eq!(
        vec![4, 13],
        stable_table_header_fill_starts(rows.into_iter())
    );
}
#[test]
fn table_measured_row_height_increases_at_rendered_wrap_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let typography = ViewerTypographyConfig {
        preview_font_size: WRAP_FONT_SIZE,
    };
    let renderer = KucThemeBridge::try_document_host(
        katana_ui_core::theme::ThemeSnapshot::dark(),
        typography,
    )?;
    let appearance = katana_ui_core::render_model::UiGridCellAppearance {
        font_size_px: typography.preview_font_size,
        font_role: "document-body".to_owned(),
        wrap_text: true,
        wrap_mode: katana_ui_core::render_model::UiGridWrapMode::Grapheme,
        ..Default::default()
    };
    let boundary = (2..200)
        .find(|&n| renderer.grid_cell_line_count(&"W".repeat(n), &appearance, 1163) > 1)
        .ok_or("no wrap boundary found")?;
    let before = measure_boundary_row_height(&dir, boundary - 1)?;
    let after = measure_boundary_row_height(&dir, boundary)?;
    assert!(
        after > before,
        "wrapped cell must increase the planned table height: {before} -> {after}"
    );
    Ok(())
}

fn measure_boundary_row_height(
    dir: &tempfile::TempDir,
    n: usize,
) -> Result<f32, Box<dyn std::error::Error>> {
    let path = dir.path().join(format!("boundary-{n}.md"));
    std::fs::write(
        &path,
        format!("| Header |\n| --- |\n| {} |\n", "W".repeat(n)),
    )?;
    let fixture = StorybookFixture {
        label: format!("boundary-{n}"),
        path,
    };
    let scene = PreviewBuilder::default().build_with_typography_and_interaction(
        &fixture,
        ViewerViewport {
            width: WRAP_TABLE_WIDTH,
            height: WRAP_TABLE_HEIGHT,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: WRAP_FONT_SIZE,
        },
        score_visual_interaction(),
    )?;
    Ok(scene
        .targets
        .iter()
        .find(|target| target.source.raw.text.contains("Header"))
        .ok_or("table target missing")?
        .rect
        .height)
}
