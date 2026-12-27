use super::super::{CROP_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, within_percent};
use super::{LocalBadgeMetrics, LocalTextMetrics};
use crate::preview::PreviewScene;
use katana_document_viewer::ViewerTarget;

const BADGE_CONTROL_SIZE: f32 = 28.0;
const BADGE_ICON_SIZE: f32 = 20.0;

pub(super) fn assert_heading_advances(
    scene: &PreviewScene,
    receipt: &serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let heading_y = |prefix: &str| -> Result<f64, Box<dyn std::error::Error>> {
        scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.starts_with(prefix))
            .map(|target| f64::from(target.rect.y))
            .ok_or_else(|| format!("missing heading: {prefix}").into())
    };
    for (first, second) in [
        ("1.1", "1.2"),
        ("1.3", "1.4"),
        ("1.4", "1.5"),
        ("1.5", "1.6"),
    ] {
        let actual = heading_y(&format!("### {second} "))? - heading_y(&format!("### {first} "))?;
        let reference = receipt["heading_anchor_y"][second]
            .as_f64()
            .ok_or("missing second reference anchor")?
            - receipt["heading_anchor_y"][first]
                .as_f64()
                .ok_or("missing first reference anchor")?;
        assert!(
            (actual - reference).abs() <= 0.5,
            "section {first} to {second}: actual advance {actual}, reference {reference}"
        );
    }
    Ok(())
}

pub(super) fn assert_badge_targets(reference: &LocalBadgeMetrics, targets: &[&ViewerTarget]) {
    let crop_scale = CROP_HEIGHT as f32 / KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT as f32;
    let mut mismatches = Vec::new();
    for (index, (row, target)) in reference
        .rows
        .iter()
        .zip(targets.iter())
        .take(2)
        .enumerate()
    {
        let center_inset = (BADGE_CONTROL_SIZE - BADGE_ICON_SIZE) / 2.0;
        let expected_top =
            ((row.min_y as f32 / crop_scale - center_inset) * crop_scale).floor() as usize;
        let expected_bottom =
            (((row.max_y + 1) as f32 / crop_scale + center_inset) * crop_scale).ceil() as usize;
        let actual_top = (target.rect.y * crop_scale).floor().max(0.0) as usize;
        let actual_bottom = ((target.rect.y + target.rect.height) * crop_scale)
            .ceil()
            .max(0.0) as usize;
        if actual_top.abs_diff(expected_top) > 2 || actual_bottom.abs_diff(expected_bottom) > 2 {
            mismatches.push(format!("index={index} expected_top={expected_top} actual_top={actual_top} expected_bottom={expected_bottom} actual_bottom={actual_bottom} reference_row={row:?} target={target:?}"));
        }
    }
    assert!(
        mismatches.is_empty(),
        "storybook badge target y-positions diverge from KatanA reference: {}",
        mismatches.join("; ")
    );
}

pub(super) fn assert_diagram_text_metrics(
    reference: &LocalTextMetrics,
    candidate: &LocalTextMetrics,
) {
    assert_diagram_title_metrics(reference, candidate);
    assert!(
        within_percent(
            candidate.body_first_height,
            reference.body_first_height,
            90,
            115
        ) && within_percent(
            candidate.body_first_width,
            reference.body_first_width,
            96,
            104
        ),
        "storybook dark sample diagrams intro body is crushed or too narrow relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
    assert!(
        within_percent(
            candidate.link_blue_width,
            reference.link_blue_width,
            95,
            110
        ),
        "storybook dark sample diagrams language link underline width diverges from KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
}

fn assert_diagram_title_metrics(reference: &LocalTextMetrics, candidate: &LocalTextMetrics) {
    assert!(
        within_percent(candidate.title_height, reference.title_height, 90, 115)
            && within_percent(candidate.title_width, reference.title_width, 96, 104),
        "storybook dark sample diagrams title is crushed or too narrow relative to KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
    assert!(
        candidate
            .title_to_body_gap()
            .abs_diff(reference.title_to_body_gap())
            <= 2,
        "storybook dark sample diagrams title/body spacing diverges from KatanA reference: reference={reference:?} candidate={candidate:?}"
    );
}
