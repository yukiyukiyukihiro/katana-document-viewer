use super::*;

#[test]
fn html_alignment_uses_preview_area_positions() -> Result<(), Box<dyn std::error::Error>> {
    let narrow = HtmlAlignmentFrameSupport::render(NARROW_FRAME_WIDTH)?;
    let wide = HtmlAlignmentFrameSupport::render(WIDE_FRAME_WIDTH)?;
    let narrow_bands = HtmlAlignmentFrameSupport::semantic_bands(&narrow.canvas)?;
    let wide_bands = HtmlAlignmentFrameSupport::semantic_bands(&wide.canvas)?;
    let narrow_preview = PreviewBounds::for_frame(NARROW_FRAME_WIDTH, narrow.canvas.height());
    let wide_preview = PreviewBounds::for_frame(WIDE_FRAME_WIDTH, wide.canvas.height());

    assert_alignment_bands(&narrow_bands, &wide_bands, narrow_preview, wide_preview);
    Ok(())
}

#[test]
fn katana_markdown_html_alignment_reaches_frame_positions() -> Result<(), Box<dyn std::error::Error>>
{
    let sample =
        HtmlAlignmentFrameSupport::render_fixture(WIDE_FRAME_WIDTH, "katana/sample_html.md")?;
    let bands = HtmlAlignmentFrameSupport::text_bands(&sample.canvas);
    let preview = PreviewBounds::for_frame(WIDE_FRAME_WIDTH, sample.canvas.height());
    let centered_count = bands
        .iter()
        .filter(|band| band.is_centered(preview))
        .count();

    assert!(
        centered_count >= 5,
        "expected KatanA markdown HTML blocks to keep centered frame positions: centered_count={centered_count} bands={bands:?}"
    );
    Ok(())
}

#[test]
fn katana_language_link_underline_reaches_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let sample = HtmlAlignmentFrameSupport::render_fixture(WIDE_FRAME_WIDTH, "katana/sample.md")?;
    let bands = HtmlAlignmentFrameSupport::text_bands(&sample.canvas);
    let preview = PreviewBounds::for_frame(WIDE_FRAME_WIDTH, sample.canvas.height());
    let link_band = bands
        .iter()
        .copied()
        .find_map(|band| link_blue_bounds(&sample.canvas, band).map(|bounds| (band, bounds)))
        .ok_or_else(|| format!("expected language link underline/text blue pixels: {bands:?}"))?;

    let (band, blue) = link_band;
    assert!(
        band.is_centered(preview),
        "language selector row must stay centered in preview: band={band:?} preview={preview:?}"
    );
    assert!(
        blue.count >= 80,
        "language link must paint enough link-blue pixels for text and underline: blue={blue:?} band={band:?}"
    );
    assert!(
        (20..=140).contains(&blue.width()),
        "language link underline must stay near the linked label, not cover the whole row: blue={blue:?} band={band:?}"
    );
    Ok(())
}

#[test]
fn katana_intro_text_keeps_readable_frame_band_heights() -> Result<(), Box<dyn std::error::Error>> {
    let sample = HtmlAlignmentFrameSupport::render_fixture(WIDE_FRAME_WIDTH, "katana/sample.md")?;
    let bands = HtmlAlignmentFrameSupport::text_bands(&sample.canvas);
    if bands.len() < 3 {
        return Err(format!("expected title and wrapped body text bands: {bands:?}").into());
    }
    let title = bands[0];
    let body_first_line = bands[1];
    let body_second_line = bands[2];

    assert!(
        title.height() >= 20,
        "KatanA title text band is too short and likely crushed: title={title:?}"
    );
    assert!(
        body_first_line.height() >= 12,
        "KatanA body text first line is too short and likely crushed: body={body_first_line:?}"
    );
    assert!(
        body_second_line.height() >= 12,
        "KatanA body text second line is too short and likely crushed: body={body_second_line:?}"
    );
    Ok(())
}

#[test]
fn direct_html_margin_left_fixture_reaches_frame_pixels() -> Result<(), Box<dyn std::error::Error>>
{
    let rendered = HtmlAlignmentFrameSupport::render_fixture(
        WIDE_FRAME_WIDTH,
        "direct/html-margin-left.html",
    )?;
    let bands = HtmlAlignmentFrameSupport::text_bands(&rendered.canvas);
    if bands.len() < 4 {
        return Err(format!("expected heading, baseline, and indented bands: {bands:?}").into());
    }
    let baseline = bands[1];
    let indented_link = bands[2];
    let indented_text = bands[3];
    let link_delta = indented_link.min_x().saturating_sub(baseline.min_x());
    let text_delta = indented_text.min_x().saturating_sub(baseline.min_x());
    let text_over_link_delta = indented_text.min_x().saturating_sub(indented_link.min_x());

    assert_margin_offsets(
        baseline,
        indented_link,
        indented_text,
        link_delta,
        text_delta,
        text_over_link_delta,
        count_link_blue_pixels(&rendered.canvas, indented_link),
    );
    Ok(())
}

fn assert_alignment_bands(
    narrow: &HtmlAlignmentBands,
    wide: &HtmlAlignmentBands,
    narrow_preview: PreviewBounds,
    wide_preview: PreviewBounds,
) {
    narrow.centered_heading.assert_centered(narrow_preview);
    narrow.centered_subheading.assert_centered(narrow_preview);
    narrow.centered_paragraph.assert_centered(narrow_preview);
    narrow.right_link.assert_right_aligned(narrow_preview);
    narrow
        .right_uppercase_link
        .assert_right_aligned(narrow_preview);
    narrow.left_text.assert_left_aligned(narrow_preview);
    wide.centered_heading.assert_centered(wide_preview);
    wide.right_link.assert_right_aligned(wide_preview);
    let center_delta = wide_preview.center_x() - narrow_preview.center_x();
    assert!(
        (wide.centered_heading.center_x() - narrow.centered_heading.center_x() - center_delta)
            .abs()
            <= 4.0,
        "centered HTML text did not follow viewport width: narrow={:?} wide={:?}",
        narrow.centered_heading,
        wide.centered_heading
    );
    let right_delta = wide_preview.right() - narrow_preview.right();
    assert!(
        wide.right_link
            .max_x
            .abs_diff(narrow.right_link.max_x + right_delta)
            <= 4,
        "right HTML text did not follow viewport width: narrow={:?} wide={:?}",
        narrow.right_link,
        wide.right_link
    );
}

fn assert_margin_offsets(
    baseline: TextBand,
    indented_link: TextBand,
    indented_text: TextBand,
    link_delta: usize,
    text_delta: usize,
    text_over_link_delta: usize,
    blue_pixels: usize,
) {
    assert!(
        (75..=85).contains(&link_delta),
        "margin-left:80px link must render at the logical CSS offset: baseline={baseline:?} link={indented_link:?} delta={link_delta}"
    );
    assert!(
        (115..=125).contains(&text_delta),
        "margin-left:120px text must render at the logical CSS offset: baseline={baseline:?} text={indented_text:?} delta={text_delta}"
    );
    assert!(
        (35..=45).contains(&text_over_link_delta),
        "margin-left:120px should be 40px beyond margin-left:80px: link={indented_link:?} text={indented_text:?} delta={text_over_link_delta}"
    );
    assert!(
        blue_pixels >= 80,
        "margin-left link underline/text must reach frame as link-blue pixels: link={indented_link:?}"
    );
}
