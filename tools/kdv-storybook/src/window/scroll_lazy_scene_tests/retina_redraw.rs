use super::*;

const PRESENTED_SCROLL_STEP: f32 = 48.0;
type SequenceFrames = (
    crate::canvas::Canvas,
    crate::canvas::Canvas,
    crate::canvas::Canvas,
    crate::canvas::Canvas,
);

#[test]
fn table_presented_scroll_matches_full_redraw_at_retina_scale()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = sample_window();
    let target_scroll = prepare_table_scroll(&mut storybook)?;
    let cached_source = storybook.cached_source_frame_for_tests()?;
    let cached = storybook.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let (full_source, full) = full_table_frame(target_scroll)?;

    assert_eq!(
        DiffStats::default(),
        source_diff_stats(&cached_source, &full_source),
        "table source cache after cached presented-scroll must match full redraw"
    );
    assert_eq!(
        DiffStats::default(),
        preview_diff_stats(&cached, &full),
        "table viewport cached presented-scroll must match a full redraw at the same scroll offset"
    );
    Ok(())
}

fn prepare_table_scroll(
    storybook: &mut StorybookWindow,
) -> Result<f32, Box<dyn std::error::Error>> {
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let start_scroll = table_start_scroll(storybook, FRAME_HEIGHT)?;
    let target_scroll = start_scroll + PRESENTED_SCROLL_STEP;
    storybook.scroll_y_for_tests(start_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    storybook.render_wheel_scroll_presented_frame_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;
    assert_eq!(target_scroll, storybook.scroll_y_value_for_tests());
    Ok(target_scroll)
}

fn full_table_frame(
    target_scroll: f32,
) -> Result<(crate::canvas::Canvas, crate::canvas::Canvas), Box<dyn std::error::Error>> {
    let mut reference = sample_window();
    reference.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    reference.scroll_y_for_tests(target_scroll);
    reference.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    Ok((
        reference.cached_source_frame_for_tests()?,
        reference.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?,
    ))
}

#[test]
fn sequence_diagram_presented_scroll_matches_full_redraw_at_retina_scale()
-> Result<(), Box<dyn std::error::Error>> {
    let (cached_source, cached, full_source, full) = sequence_frame_pair()?;
    assert_eq!(
        DiffStats::default(),
        source_diff_stats(&cached_source, &full_source)
    );
    assert_eq!(DiffStats::default(), preview_diff_stats(&cached, &full));
    Ok(())
}

fn sequence_frame_pair() -> Result<SequenceFrames, Box<dyn std::error::Error>> {
    let mut storybook = sample_window_with_fast_diagram_engine();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let start_scroll = sequence_diagram_start_scroll(&storybook, FRAME_HEIGHT)?;
    let target_scroll = start_scroll + PRESENTED_SCROLL_STEP;
    storybook.scroll_y_for_tests(start_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    storybook.render_wheel_scroll_presented_frame_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;
    assert_eq!(target_scroll, storybook.scroll_y_value_for_tests());
    let cached_source = storybook.cached_source_frame_for_tests()?;
    let cached = storybook.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;

    let mut reference = sample_window_with_fast_diagram_engine();
    reference.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    reference.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    reference.scroll_y_for_tests(target_scroll);
    reference.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    let full_source = reference.cached_source_frame_for_tests()?;
    let full = reference.present_cached_frame_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;

    Ok((cached_source, cached, full_source, full))
}

#[test]
fn sequence_diagram_scroll_uses_presented_band_redraw_without_full_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = sample_window_with_fast_diagram_engine();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let start_scroll = sequence_diagram_start_scroll(&storybook, FRAME_HEIGHT)?;
    storybook.scroll_y_for_tests(start_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    let phases = storybook.render_wheel_scroll_cached_frame_phase_times_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;

    assert!(
        !phases.full_preview_redraw_fallback,
        "Sequence Diagram scroll must preserve presented-band redraw: {phases:?}"
    );
    Ok(())
}
