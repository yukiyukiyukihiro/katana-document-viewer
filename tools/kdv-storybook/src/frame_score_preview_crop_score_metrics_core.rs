use super::{
    CROP_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
    KATANA_PREVIEW_CROP_REFERENCE, KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
    KATANA_REFERENCE_CROP_PHYSICAL_WIDTH, LocalTextMetrics, PreviewCrop, SURFACE_WIDTH,
    assert_no_overlay_controls, right_edge_scrollbar_pixels, within_percent,
};

#[test]
fn storybook_preview_crop_score_uses_scaled_canvas_pixels() -> Result<(), Box<dyn std::error::Error>>
{
    let scaled = PreviewCrop::render_storybook_top_score_crop_info("katana/sample.md", false)?;

    assert_scaled_crop_dimensions(&scaled);
    assert!(
        scaled
            .crop_physical_height
            .abs_diff(KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT)
            <= 1,
        "storybook score crop physical height must match the KatanA crop within rounding: expected={} actual={}",
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.crop_physical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.rendered_physical_width
    );
    assert!(
        scaled
            .rendered_physical_height
            .abs_diff(KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT)
            <= 1,
        "storybook score rendered physical height must match the KatanA crop within rounding: expected={} actual={}",
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.rendered_physical_height
    );
    Ok(())
}
#[test]
fn storybook_sample_diagrams_score_uses_katana_preview_content_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let scaled =
        PreviewCrop::render_storybook_top_score_crop_info("katana/sample_diagrams.md", true)?;

    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        scaled.rendered_logical_width
    );
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        scaled.rendered_logical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.rendered_physical_width
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT,
        scaled.rendered_physical_height
    );
    Ok(())
}
#[test]
fn storybook_preview_crop_score_excludes_storybook_overlay_controls()
-> Result<(), Box<dyn std::error::Error>> {
    let diagrams = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    assert_no_overlay_controls(diagrams.tree.root(), "katana/sample_diagrams.md");

    let code_blocks = PreviewCrop::render_score_scene("katana/sample_basic.md", false)?;
    assert_no_overlay_controls(code_blocks.tree.root(), "katana/sample_basic.md");
    Ok(())
}
#[test]
fn storybook_preview_crop_score_excludes_host_scrollbar() -> Result<(), Box<dyn std::error::Error>>
{
    let rendered =
        PreviewCrop::render_storybook_top_score_crop_info("katana/sample_diagrams.md", true)?;

    assert_eq!(0, right_edge_scrollbar_pixels(&rendered.crop));
    Ok(())
}
#[test]
fn storybook_sample_top_local_text_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalTextMetrics::collect(&reference)?;
    let candidate_metrics = LocalTextMetrics::collect(&candidate)?;

    assert_top_text_metrics(&reference_metrics, &candidate_metrics);
    Ok(())
}

fn assert_top_text_metrics(reference: &LocalTextMetrics, candidate: &LocalTextMetrics) {
    assert!(
        within_percent(candidate.title_height, reference.title_height, 90, 115),
        "storybook title text is crushed relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
    assert!(
        within_percent(
            candidate.body_first_height,
            reference.body_first_height,
            90,
            115
        ),
        "storybook first body line is crushed relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
    assert_line_alignment(reference, candidate);
    assert_link_alignment(reference, candidate);
}

fn assert_line_alignment(reference: &LocalTextMetrics, candidate: &LocalTextMetrics) {
    assert!(
        candidate
            .body_second_min_y
            .abs_diff(reference.body_second_min_y)
            <= 2
            && candidate
                .body_second_max_y
                .abs_diff(reference.body_second_max_y)
                <= 2,
        "storybook second wrapped body line is vertically misregistered relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
}

fn assert_link_alignment(reference: &LocalTextMetrics, candidate: &LocalTextMetrics) {
    assert!(
        within_percent(
            candidate.link_blue_count,
            reference.link_blue_count,
            80,
            140
        ),
        "storybook language link lost too many blue text/underline pixels relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
    assert!(
        within_percent(
            candidate.link_blue_width,
            reference.link_blue_width,
            90,
            110
        ),
        "storybook language link underline width diverges from KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
}

fn assert_scaled_crop_dimensions(scaled: &super::PreviewCropRender) {
    assert_eq!(SURFACE_WIDTH, scaled.crop.width);
    assert_eq!(CROP_HEIGHT, scaled.crop.height);
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        scaled.rendered_logical_width
    );
    assert_eq!(
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        scaled.rendered_logical_height
    );
    assert_eq!(
        KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
        scaled.crop_physical_width
    );
}
