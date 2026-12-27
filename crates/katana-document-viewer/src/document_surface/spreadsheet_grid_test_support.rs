use crate::{
    SpreadsheetBorderSideArtifact, SpreadsheetCellArtifact, SpreadsheetCellBorderArtifact,
    SpreadsheetCellStyleArtifact, SpreadsheetCellValue, SpreadsheetConditionalFormattingArtifact,
    SpreadsheetCoordinate, SpreadsheetDataBarArtifact, SpreadsheetHorizontalAlignment,
    SpreadsheetIconArtifact, SpreadsheetMergedCellArtifact, SpreadsheetRatingArtifact,
    SpreadsheetSheetArtifact, SpreadsheetTrackArtifact, SpreadsheetVerticalAlignment,
};

const TEXT_COLOR: [u8; 3] = [0x10, 0x20, 0x30];
const FILL_COLOR: [u8; 3] = [0xF0, 0xF1, 0xF2];
const ICON_COLOR: [u8; 3] = [0x00, 0x88, 0x00];
const RGB_CHANNEL_COUNT: usize = 3;
const RATING_COLOR: [u8; RGB_CHANNEL_COUNT] = [0xFF, 0xCC, 0x00];
const POSITIVE_COLOR: [u8; RGB_CHANNEL_COUNT] = [0x00, 0xAA, 0x00];
const NEGATIVE_COLOR: [u8; RGB_CHANNEL_COUNT] = [0xAA, 0x00, 0x00];
const SHEET_INDEX: usize = 3;
const SHEET_ROW_COUNT: usize = 1_000;
const SHEET_COLUMN_COUNT: usize = 100;
const SAMPLE_FONT_SIZE: f32 = 11.6;
const SAMPLE_NUMBER: f64 = 42.0;
const ICON_COUNT: u32 = 4;
const ICON_MAXIMUM: u32 = 5;
const DATA_BAR_VALUE: f64 = 0.625;
const DATA_BAR_AXIS_POSITION: f64 = 0.25;
const BORDER_RED: u8 = 183;
const BORDER_GREEN: u8 = 196;
const BORDER_BLUE: u8 = 206;

pub(super) fn sample_sheet() -> SpreadsheetSheetArtifact {
    SpreadsheetSheetArtifact {
        index: SHEET_INDEX,
        name: "Quarterly".to_owned(),
        row_count: SHEET_ROW_COUNT,
        column_count: SHEET_COLUMN_COUNT,
        row_tracks: sample_row_tracks(),
        column_tracks: vec![SpreadsheetTrackArtifact {
            size: 96.4,
            hidden: false,
        }],
        frozen_rows: 1,
        frozen_columns: 1,
        merged_cells: vec![SpreadsheetMergedCellArtifact {
            anchor: SpreadsheetCoordinate::new(2, 2),
            row_span: 1,
            column_span: 2,
        }],
        show_grid_lines: true,
    }
}

fn sample_row_tracks() -> Vec<SpreadsheetTrackArtifact> {
    vec![
        SpreadsheetTrackArtifact {
            size: 24.0,
            hidden: false,
        },
        SpreadsheetTrackArtifact {
            size: 0.0,
            hidden: true,
        },
    ]
}

pub(super) fn sample_cell(coordinate: SpreadsheetCoordinate) -> SpreadsheetCellArtifact {
    SpreadsheetCellArtifact {
        coordinate,
        display_text: "42.0".to_owned(),
        value: SpreadsheetCellValue::Number(SAMPLE_NUMBER),
        formula: Some("=SUM(A1:A2)".to_owned()),
        style: sample_style(),
        conditional_formatting: sample_conditional_formatting(),
    }
}

pub(super) fn sample_materialized_cell(
    coordinate: SpreadsheetCoordinate,
) -> crate::multi_format::SpreadsheetMaterializedCell {
    crate::multi_format::SpreadsheetMaterializedCell {
        cell: sample_cell(coordinate),
        borders: sample_borders(),
    }
}

fn sample_style() -> SpreadsheetCellStyleArtifact {
    SpreadsheetCellStyleArtifact {
        font_name: "Aptos".to_owned(),
        font_size: SAMPLE_FONT_SIZE,
        font_color: Some(color(TEXT_COLOR)),
        fill_color: Some(color(FILL_COLOR)),
        bold: true,
        italic: true,
        underline: true,
        strike: true,
        horizontal_alignment: SpreadsheetHorizontalAlignment::CenterContinuous,
        vertical_alignment: SpreadsheetVerticalAlignment::Center,
        wrap_text: true,
        number_format: "0.0".to_owned(),
    }
}

fn sample_borders() -> SpreadsheetCellBorderArtifact {
    SpreadsheetCellBorderArtifact {
        left: Some(SpreadsheetBorderSideArtifact {
            style: "thin".to_owned(),
            color: Some(color([BORDER_RED, BORDER_GREEN, BORDER_BLUE])),
        }),
        ..SpreadsheetCellBorderArtifact::default()
    }
}

fn sample_conditional_formatting() -> SpreadsheetConditionalFormattingArtifact {
    SpreadsheetConditionalFormattingArtifact {
        applied: true,
        data_bar: Some(sample_data_bar()),
        icon: Some(SpreadsheetIconArtifact {
            name: "arrow-up".to_owned(),
            color: Some(color(ICON_COLOR)),
            show_value: true,
        }),
        rating: Some(SpreadsheetRatingArtifact {
            icon_name: "star".to_owned(),
            count: ICON_COUNT,
            maximum: ICON_MAXIMUM,
            color: Some(color(RATING_COLOR)),
            show_value: false,
        }),
    }
}

fn sample_data_bar() -> SpreadsheetDataBarArtifact {
    SpreadsheetDataBarArtifact {
        positive_color: Some(color(POSITIVE_COLOR)),
        negative_color: Some(color(NEGATIVE_COLOR)),
        value: DATA_BAR_VALUE,
        axis_position: DATA_BAR_AXIS_POSITION,
        gradient: true,
        show_value: false,
    }
}

fn color([red, green, blue]: [u8; RGB_CHANNEL_COUNT]) -> String {
    format!("#{red:02X}{green:02X}{blue:02X}")
}
