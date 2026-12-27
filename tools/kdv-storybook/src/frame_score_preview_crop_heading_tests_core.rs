#[cfg(target_os = "linux")]
use super::linux_reference_table_gap;
use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, PREVIEW_FONT_SIZE,
    PreviewBuilder, PreviewCrop, StorybookFixture, UiNode, ViewerTypographyConfig, ViewerViewport,
    score_visual_interaction,
};

#[test]
fn heading_before_table_preserves_the_planned_vertical_spacing()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let target = |needle: &str| {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(needle))
            .ok_or_else(|| format!("target missing: {needle}"))
    };
    let basic_heading = target("5.1 Basic Table")?;
    let basic_table = target("Feature | Status | Notes")?;
    let single_heading = target("5.3 Single Row Table")?;
    let single_table = target("| Header |")?;
    assert_table_gap(basic_table, single_heading, single_table)?;
    assert_heading_table_order(basic_heading, basic_table, single_heading, single_table);
    Ok(())
}

fn assert_table_gap(
    basic_table: &ViewerTarget,
    single_heading: &ViewerTarget,
    single_table: &ViewerTarget,
) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(target_os = "linux"))]
    let _ = single_heading;
    #[cfg(target_os = "linux")]
    let reference_gap = linux_gap(single_heading.rect.y, single_table.rect.y)?;
    #[cfg(target_os = "windows")]
    let reference_gap = super::yugothic::reference_table_gap()?;
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    const DEFAULT_TABLE_GAP: f32 = 447.0;
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let reference_gap = DEFAULT_TABLE_GAP;
    let measured_gap = single_table.rect.y - basic_table.rect.y;
    assert!(
        (measured_gap - reference_gap).abs() <= 1.0,
        "table gap {measured_gap} differs from reference {reference_gap}"
    );
    Ok(())
}

#[cfg(target_os = "linux")]
fn linux_gap(heading_y: f32, table_y: f32) -> Result<f32, Box<dyn std::error::Error>> {
    const MIN_HEADING_GAP: f32 = 38.0;
    const MAX_HEADING_GAP: f32 = 46.0;
    assert!(
        [
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ]
        .iter()
        .any(|path| std::path::Path::new(path).is_file()),
        "Linux table reference requires Noto Sans CJK"
    );
    let heading_to_grid = table_y - heading_y;
    assert!(
        (MIN_HEADING_GAP..=MAX_HEADING_GAP).contains(&heading_to_grid),
        "Linux heading-to-grid distance: {heading_to_grid}"
    );
    linux_reference_table_gap()
}
use katana_document_viewer::ViewerTarget;
fn assert_heading_table_order(
    basic_heading: &ViewerTarget,
    basic_table: &ViewerTarget,
    single_heading: &ViewerTarget,
    single_table: &ViewerTarget,
) {
    assert!(
        basic_heading.rect.y + basic_heading.rect.height <= basic_table.rect.y,
        "5.1 heading must not overlap its table"
    );
    assert!(
        basic_table.rect.y + basic_table.rect.height <= single_heading.rect.y,
        "basic table must precede the 5.3 heading"
    );
    assert!(
        single_heading.rect.y + single_heading.rect.height <= single_table.rect.y,
        "5.3 heading must not overlap its table"
    );
}

#[path = "frame_score_wrapped_heading_fixture.rs"]
mod wrapped_fixture;
use wrapped_fixture::measure_wrapped_heading;
#[test]
fn wrapped_heading_before_table_keeps_all_rendered_lines() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let heading = "A long heading with several words that wraps across several lines when the viewport is narrow";
    let measure = |filename: &str, heading: &str, with_table: bool| {
        measure_wrapped_heading(&dir, filename, heading, with_table)
    };
    let single_line_height = measure("single-line.md", "Short heading", false)?;
    let natural_height = measure("without-table.md", heading, false)?;
    let before_table_height = measure("with-table.md", heading, true)?;
    assert!(
        natural_height > single_line_height,
        "fixture must produce a multiline heading: {natural_height} vs {single_line_height}"
    );
    assert_eq!(
        natural_height, before_table_height,
        "table must not clip the preceding heading"
    );
    let short_japanese_heading =
        "短い日本語見出しでも狭い表示幅なら自然に複数行へ折り返されることを確認する回帰用文言";
    assert!(short_japanese_heading.chars().count() < 64);
    let short_japanese_height =
        measure("short-japanese-heading.md", short_japanese_heading, false)?;
    assert!(
        short_japanese_height > single_line_height,
        "short Japanese heading must wrap at the narrow viewport: {short_japanese_height} vs {single_line_height}"
    );
    Ok(())
}
