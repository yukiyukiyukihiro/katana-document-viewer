use super::*;

pub(super) fn write_scroll_performance_artifact(
    sample: &ScrollPerformanceSample,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var_os(SCROLL_PERFORMANCE_ARTIFACT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_SCROLL_PERFORMANCE_ARTIFACT));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = scroll_performance_artifact_text(sample)?;
    std::fs::write(path, text)?;
    Ok(())
}

fn scroll_performance_artifact_text(
    sample: &ScrollPerformanceSample,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut text = String::new();
    write_measurement_header(&mut text, sample)?;
    write_measurement_phase_maxima(&mut text, sample)?;
    write_measurement_fallback_count(&mut text, sample)?;
    Ok(text)
}

fn write_measurement_header(
    text: &mut String,
    sample: &ScrollPerformanceSample,
) -> std::fmt::Result {
    writeln!(text, "scenario=large_loaded_diagram_wheel_present")?;
    writeln!(text, "fixture={}", sample.fixture_label)?;
    writeln!(text, "window_width={LARGE_FRAME_WIDTH}")?;
    writeln!(text, "window_height={LARGE_FRAME_HEIGHT}")?;
    writeln!(text, "scale=2.0")?;
    writeln!(text, "frame_count={WINDOW_SCROLL_FRAME_COUNT}")?;
    writeln!(text, "budget_ms={}", duration_ms(WINDOW_SCROLL_BUDGET))?;
    writeln!(text, "elapsed_ms={}", duration_ms(sample.elapsed))?;
    Ok(())
}

fn write_measurement_phase_maxima(
    text: &mut String,
    sample: &ScrollPerformanceSample,
) -> std::fmt::Result {
    write_measurement_render_maxima(text, sample)?;
    write_measurement_phase_details(text, sample)
}

fn write_measurement_render_maxima(
    text: &mut String,
    sample: &ScrollPerformanceSample,
) -> std::fmt::Result {
    writeln!(
        text,
        "max_frame_ms={}",
        duration_ms(max_duration(&sample.frame_times))
    )?;
    writeln!(
        text,
        "max_render_ms={}",
        duration_ms(max_duration(&sample.render_times))
    )?;
    writeln!(
        text,
        "max_present_ms={}",
        duration_ms(max_duration(&sample.present_times))
    )?;
    Ok(())
}

fn write_measurement_phase_details(
    text: &mut String,
    sample: &ScrollPerformanceSample,
) -> std::fmt::Result {
    writeln!(
        text,
        "max_apply_ms={}",
        duration_ms(max_duration(&sample.apply_times))
    )?;
    writeln!(
        text,
        "max_ensure_presented_ms={}",
        duration_ms(max_duration(&sample.ensure_times))
    )?;
    writeln!(
        text,
        "max_redraw_band_ms={}",
        duration_ms(max_duration(&sample.redraw_times))
    )?;
    writeln!(
        text,
        "max_update_presented_ms={}",
        duration_ms(max_duration(&sample.update_times))
    )?;
    writeln!(
        text,
        "max_asset_defer_ms={}",
        duration_ms(max_duration(&sample.asset_times))
    )
}

fn write_measurement_fallback_count(
    text: &mut String,
    sample: &ScrollPerformanceSample,
) -> std::fmt::Result {
    writeln!(
        text,
        "full_preview_redraw_fallback_count={}",
        sample.full_preview_redraw_fallback_count
    )
}

pub(super) fn max_duration(values: &[Duration]) -> Duration {
    values.iter().copied().max().unwrap_or(Duration::ZERO)
}

pub(super) fn duration_ms(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1000.0)
}
