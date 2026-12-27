use super::{SpreadsheetEngineBackend, SpreadsheetEngineSession};

pub(super) fn streaming_filter_grid_scan_count(
    engine: &SpreadsheetEngineSession,
) -> Result<usize, Box<dyn std::error::Error>> {
    match &engine.backend {
        SpreadsheetEngineBackend::Streaming(streaming) => Ok(streaming.filter_grid_scan_count()),
        SpreadsheetEngineBackend::Model(_) => Err(std::io::Error::other(
            "large filter fixture must select the streaming backend",
        )
        .into()),
    }
}

pub(super) fn assert_scan_count(
    engine: &SpreadsheetEngineSession,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(1, streaming_filter_grid_scan_count(engine)?);
    Ok(())
}
