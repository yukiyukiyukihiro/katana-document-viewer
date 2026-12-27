use super::{
    KATANA_PREVIEW_CROP_REFERENCE, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE, LocalDiagramBbox,
    PreviewCrop,
};
use std::ops::Range;
const MAX_VERTICAL_DRIFT: usize = 2;
const FOREGROUND_THRESHOLD: u8 = 200;
const HEADING_WIDTH: usize = 150;

#[test]
fn storybook_sample_successive_headings_track_katana_text_bands()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    for (level, rows) in [("H3", 1680..1730), ("H4", 1730..1780)] {
        let expected = ink_range(&reference, rows.clone()).ok_or("missing reference heading")?;
        let actual = ink_range(&candidate, rows).ok_or("missing candidate heading")?;
        assert!(
            expected.0.abs_diff(actual.0) <= MAX_VERTICAL_DRIFT
                && expected.1.abs_diff(actual.1) <= MAX_VERTICAL_DRIFT,
            "{level}: expected {expected:?} got {actual:?}"
        );
    }
    Ok(())
}

fn ink_range(crop: &PreviewCrop, rows: Range<usize>) -> Option<(usize, usize)> {
    let mut hits =
        rows.filter(|&y| (0..HEADING_WIDTH).any(|x| crop.brightness(x, y) < FOREGROUND_THRESHOLD));
    let first = hits.next()?;
    Some((first, hits.next_back().unwrap_or(first)))
}

#[test]
fn storybook_sample_diagrams_after_headings_follow_katana_origins()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE)?;
    let candidate =
        PreviewCrop::render_storybook_top_score_crop("katana/sample_diagrams.md", true)?;
    for rows in [300..850, 910..1_320, 1_415..1_900] {
        let expected = LocalDiagramBbox::collect(&reference, rows.clone(), 250)?;
        let actual = LocalDiagramBbox::collect(&candidate, rows, 250)?;
        assert!(
            expected.min_y.abs_diff(actual.min_y) <= MAX_VERTICAL_DRIFT,
            "expected {expected:?} got {actual:?}"
        );
    }
    Ok(())
}
