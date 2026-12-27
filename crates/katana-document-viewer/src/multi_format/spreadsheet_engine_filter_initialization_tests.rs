use super::*;

#[test]
fn persisted_filter_tolerates_short_row_track_metadata() -> TestResult {
    let mut engine = SpreadsheetEngineSession::open(
        representative_with_auto_filter()?,
        "filter.xlsx",
        SpreadsheetViewerLimits::strict(),
    )?;
    engine.sheets[0].row_tracks.truncate(1);

    engine.initialize_persisted_filters()?;

    let filter = engine.auto_filter(0)?.ok_or("auto filter is missing")?;
    assert_eq!(vec![4, 5, 6], filter.filtered_out_rows);
    Ok(())
}

#[test]
fn model_backend_scan_count_reports_streaming_fixture_mismatch() -> TestResult {
    let engine = SpreadsheetEngineSession::open(
        representative_with_auto_filter()?,
        "filter.xlsx",
        SpreadsheetViewerLimits::strict(),
    )?;
    let error = streaming_support::streaming_filter_grid_scan_count(&engine)
        .err()
        .ok_or("expected model backend mismatch")?;
    assert_eq!(
        "large filter fixture must select the streaming backend",
        error.to_string()
    );
    Ok(())
}
