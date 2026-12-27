use super::{
    SpreadsheetGridSurface,
    test_support::{sample_cell, sample_sheet},
};
use crate::{
    DocumentGridHorizontalAlignment, DocumentGridVerticalAlignment, DocumentSurfaceError,
    DocumentViewport, SpreadsheetCoordinate, SpreadsheetHorizontalAlignment,
    SpreadsheetVerticalAlignment,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn every_alignment_variant_maps_without_host_format_semantics() -> TestResult {
    for (source, expected) in horizontal_cases() {
        let mut cell = sample_cell(SpreadsheetCoordinate::new(0, 0));
        cell.style.horizontal_alignment = source;
        let mut surface = surface()?;
        surface.supply_cells(vec![cell])?;
        let frame = surface.frame()?;
        let Some(grid) = frame.grid() else {
            return Err("spreadsheet did not produce a grid frame".into());
        };
        assert_eq!(expected, grid.cells[0].appearance.horizontal_alignment);
    }
    assert_vertical_alignments()
}

fn assert_vertical_alignments() -> TestResult {
    for (source, expected) in vertical_cases() {
        let mut cell = sample_cell(SpreadsheetCoordinate::new(0, 0));
        cell.style.vertical_alignment = source;
        let mut surface = surface()?;
        surface.supply_cells(vec![cell])?;
        let frame = surface.frame()?;
        let Some(grid) = frame.grid() else {
            return Err("spreadsheet did not produce a grid frame".into());
        };
        assert_eq!(expected, grid.cells[0].appearance.vertical_alignment);
    }
    Ok(())
}

fn surface() -> Result<SpreadsheetGridSurface, DocumentSurfaceError> {
    const VIEWPORT_WIDTH: u32 = 100;
    const VIEWPORT_HEIGHT: u32 = 40;
    SpreadsheetGridSurface::new(
        &sample_sheet(),
        DocumentViewport::new(VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    )
}

fn horizontal_cases() -> [(
    SpreadsheetHorizontalAlignment,
    DocumentGridHorizontalAlignment,
); HORIZONTAL_CASE_COUNT] {
    use DocumentGridHorizontalAlignment as Target;
    use SpreadsheetHorizontalAlignment as Source;
    [
        (Source::General, Target::General),
        (Source::Left, Target::Left),
        (Source::Center, Target::Center),
        (Source::CenterContinuous, Target::Center),
        (Source::Right, Target::Right),
        (Source::Fill, Target::Fill),
        (Source::Justify, Target::Justify),
        (Source::Distributed, Target::Distributed),
    ]
}

const HORIZONTAL_CASE_COUNT: usize = 8;
const VERTICAL_CASE_COUNT: usize = 5;

fn vertical_cases()
-> [(SpreadsheetVerticalAlignment, DocumentGridVerticalAlignment); VERTICAL_CASE_COUNT] {
    use DocumentGridVerticalAlignment as Target;
    use SpreadsheetVerticalAlignment as Source;
    [
        (Source::Bottom, Target::Bottom),
        (Source::Center, Target::Center),
        (Source::Top, Target::Top),
        (Source::Justify, Target::Justify),
        (Source::Distributed, Target::Distributed),
    ]
}
