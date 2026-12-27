use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
    KATANA_PREVIEW_CROP_REFERENCE, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE, LocalBadgeMetrics,
    LocalTextMetrics, PreviewCrop, sample_badge_targets, within_percent, workspace_root,
};
use sha2::{Digest, Sha256};

#[path = "frame_score_preview_crop_score_metrics_text_support.rs"]
mod support;
use support::{assert_badge_targets, assert_diagram_text_metrics, assert_heading_advances};

#[test]
fn storybook_centered_html_section_advances_match_current_katana()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let (platform, image) = if cfg!(target_os = "linux") {
        ("linux", super::KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE)
    } else if cfg!(target_os = "windows") {
        (
            "yugothic",
            "assets/reference/katana/preview_crops/sample-top-yugothic.png",
        )
    } else {
        ("macos", super::KATANA_PREVIEW_CROP_MACOS_REFERENCE)
    };
    let receipt_path = root.join(format!(
        "assets/reference/katana/preview_crops/sample-top-{platform}-receipt.json"
    ));
    let receipt: serde_json::Value = serde_json::from_slice(&std::fs::read(receipt_path)?)?;
    let reference = std::fs::read(root.join(image))?;
    assert_eq!(
        Sha256::digest(&reference)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        receipt["sha256"].as_str().ok_or("missing reference hash")?
    );
    assert_eq!(receipt["viewport"], serde_json::json!([1187, 2225]));
    let scene =
        PreviewCrop::render_score_scene_for_viewport("katana/sample.md", 1187, 2225, false)?;
    assert_heading_advances(&scene, &receipt)?;
    Ok(())
}
#[test]
fn storybook_sample_badge_rows_match_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let candidate_metrics = LocalBadgeMetrics::collect(&candidate)?;
    assert_eq!(2, reference_metrics.rows.len());
    assert_eq!(2, candidate_metrics.rows.len());

    for (index, (reference_row, candidate_row)) in reference_metrics
        .rows
        .iter()
        .zip(candidate_metrics.rows.iter())
        .take(2)
        .enumerate()
    {
        let min_y_tolerance = if index == 0 { 1 } else { 2 };
        assert!(
            candidate_row.min_y.abs_diff(reference_row.min_y) <= min_y_tolerance
                && candidate_row.max_y.abs_diff(reference_row.max_y) <= 1
                && within_percent(candidate_row.width(), reference_row.width(), 96, 104)
                && within_percent(candidate_row.height(), reference_row.height(), 94, 106),
            "storybook badge row {index} diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
        );
    }
    Ok(())
}
#[test]
fn storybook_sample_badge_targets_align_with_katana_reference_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let reference_metrics = LocalBadgeMetrics::collect(&reference)?;
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let badge_targets = sample_badge_targets(&scene);

    assert!(
        badge_targets.len() >= 2,
        "storybook sample must expose badge rows as KUC semantic targets: {badge_targets:?}"
    );
    assert_badge_targets(&reference_metrics, &badge_targets);
    Ok(())
}
#[test]
fn storybook_sample_diagrams_dark_top_text_metrics_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    let reference_metrics = LocalTextMetrics::collect_dark(&reference)?;
    let candidate_metrics = LocalTextMetrics::collect_dark(&candidate)?;

    assert_diagram_text_metrics(&reference_metrics, &candidate_metrics);
    Ok(())
}
