use super::super::node_factory_tests_support::viewer_node;

const TABLE_COLUMN_COUNT: usize = 3;
const TABLE_WIDTH: u32 = 748;
const PIXEL_MASK: u32 = 0x00ff_ffff;
const DARK_PIXEL_LIMIT: u32 = 0x00d0_d0d0;
const CELL_INSET: usize = 8;
const ROW_SCAN_INSET: usize = 4;
const MAX_EMPTY_GAP: usize = 2;
const LOWER_LINE_OFFSET: usize = 3;
const CANVAS_BACKGROUND: u32 = 0xffffff;
use super::KucNodeFactory;
use crate::Canvas;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerNodeKind, ViewerTableAlignment, ViewerTableCellProjection, ViewerTableProjection,
    ViewerTableRowProjection, ViewerTableVerticalAlignment, ViewerTypographyConfig,
};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

pub(super) fn table_projection() -> ViewerTableProjection {
    ViewerTableProjection {
        rows: vec![
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("Left", ViewerTableAlignment::Left),
                    table_cell("Center", ViewerTableAlignment::Center),
                    table_cell("Right", ViewerTableAlignment::Right),
                ],
            },
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("A", ViewerTableAlignment::Left),
                    table_cell("long long long", ViewerTableAlignment::Center),
                    table_cell("C", ViewerTableAlignment::Right),
                ],
            },
        ],
        column_count: TABLE_COLUMN_COUNT,
    }
}
pub(super) fn table_cell(text: &str, alignment: ViewerTableAlignment) -> ViewerTableCellProjection {
    ViewerTableCellProjection {
        text: text.to_owned(),
        alignment,
        vertical_alignment: ViewerTableVerticalAlignment::Center,
        row_span: 1,
        column_span: 1,
    }
}
#[test]
fn table_projection_cell_merges_become_kuc_grid_spans() {
    let projection = ViewerTableProjection {
        rows: vec![ViewerTableRowProjection {
            cells: vec![ViewerTableCellProjection {
                text: "merged".to_owned(),
                alignment: ViewerTableAlignment::Center,
                vertical_alignment: ViewerTableVerticalAlignment::Center,
                row_span: 2,
                column_span: 3,
            }],
        }],
        column_count: TABLE_COLUMN_COUNT,
    };

    let spans = crate::document_viewer::node_factory::table::table_grid_spans(&projection);
    assert_eq!(1, spans.len());
    assert_eq!(2, spans[0].row_span);
    assert_eq!(3, spans[0].column_span);
}
#[test]
fn table_factory_long_cell_raster_probe_distinguishes_wrapped_second_line()
-> Result<(), Box<dyn std::error::Error>> {
    let projection = long_cell_projection();
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let (widths, row_heights, canvas) = render_long_cell_probe(projection, typography);
    let lower_line_pixels = lower_line_pixel_count(&canvas, &widths, &row_heights);
    assert!(row_heights[1] > row_heights[0]);
    /* WHY: A wrapped GenericGrid cell must paint text below its first line. A zero
     * count is the diagnostic signature of the pre-wrap raster path. */
    assert!(
        lower_line_pixels > 0,
        "long GenericGrid cell painted no second-line pixels; wrap_text is not active"
    );
    Ok(())
}

fn long_cell_projection() -> ViewerTableProjection {
    let long = "This text is a very long line to verify if horizontal scrolling and word wrapping are working correctly. ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 repeated many times over. ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    ViewerTableProjection {
        rows: vec![
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("Short", ViewerTableAlignment::Left),
                    table_cell("Long Column Test", ViewerTableAlignment::Left),
                    table_cell("Short", ViewerTableAlignment::Left),
                ],
            },
            ViewerTableRowProjection {
                cells: vec![
                    table_cell("ID", ViewerTableAlignment::Left),
                    table_cell(long, ViewerTableAlignment::Left),
                    table_cell("Notes", ViewerTableAlignment::Left),
                ],
            },
        ],
        column_count: TABLE_COLUMN_COUNT,
    }
}

fn render_long_cell_probe(
    projection: ViewerTableProjection,
    typography: ViewerTypographyConfig,
) -> (Vec<u32>, Vec<u32>, Canvas) {
    let widths = projection.column_widths(TABLE_WIDTH);
    let row_heights = projection.row_heights(TABLE_WIDTH, typography);
    let mut node = viewer_node(ViewerNodeKind::Table, "5.5 table raster probe");
    node.rect.width = TABLE_WIDTH as f32;
    node.rect.height = row_heights.iter().sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], TABLE_WIDTH)
        .typography(typography)
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: TABLE_WIDTH as usize,
        height: node.rect.height as usize,
        scroll_y: 0.0,
    };
    let host = KucThemeBridge::document_host(ThemeSnapshot::light(), typography);
    let mut canvas = Canvas::new(area.width, area.height, CANVAS_BACKGROUND);
    host.render(&mut canvas, &rendered, area);
    (widths, row_heights, canvas)
}

fn lower_line_pixel_count(canvas: &Canvas, widths: &[u32], row_heights: &[u32]) -> usize {
    let second_row_y = row_heights[0] as usize;
    let second_row_end = second_row_y.saturating_add(row_heights[1] as usize);
    let middle_x = widths[0] as usize;
    let middle_end = middle_x.saturating_add(widths[1] as usize);
    let first = (second_row_y.saturating_add(ROW_SCAN_INSET)
        ..second_row_end.saturating_sub(ROW_SCAN_INSET))
        .find(|y| dark_pixels_in_row(canvas, *y, middle_x, middle_end) > 0);
    let end = first_band_end(
        first,
        second_row_y,
        second_row_end,
        canvas,
        middle_x,
        middle_end,
    );
    (end.saturating_add(LOWER_LINE_OFFSET)..second_row_end.saturating_sub(ROW_SCAN_INSET))
        .map(|y| dark_pixels_in_row(canvas, y, middle_x, middle_end))
        .sum()
}

fn first_band_end(
    first: Option<usize>,
    fallback: usize,
    row_end: usize,
    canvas: &Canvas,
    middle_x: usize,
    middle_end: usize,
) -> usize {
    let Some(first) = first else { return fallback };
    let mut end = first;
    let mut gap = 0;
    for y in first.saturating_add(1)..row_end.saturating_sub(ROW_SCAN_INSET) {
        if dark_pixels_in_row(canvas, y, middle_x, middle_end) > 0 {
            end = y;
            gap = 0;
        } else {
            gap += 1;
            if gap > MAX_EMPTY_GAP {
                break;
            }
        }
    }
    end
}

fn dark_pixels_in_row(canvas: &Canvas, y: usize, middle_x: usize, middle_end: usize) -> usize {
    let width = canvas.width();
    (middle_x.saturating_add(CELL_INSET)..middle_end.saturating_sub(CELL_INSET))
        .map(|x| canvas.pixels()[y * width + x])
        .filter(|pixel| *pixel & PIXEL_MASK < DARK_PIXEL_LIMIT)
        .count()
}
