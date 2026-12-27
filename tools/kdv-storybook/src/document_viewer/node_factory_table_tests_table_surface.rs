use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use super::table_projection::{table_cell, table_projection};
use crate::Canvas;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerNodeKind, ViewerTableAlignment, ViewerTableRowProjection,
    ViewerTypographyConfig,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

const TABLE_WIDTH: u32 = 296;
const VIEWPORT_WIDTH: usize = 320;
const TABLE_X: f32 = 12.0;
const EXTRA_HEIGHT: usize = 16;
const WHITE: u32 = 0xff_ff_ff;
const DARK_BACKGROUND: u32 = 0x1e1e1e;
const ROW_START: usize = 4;
const ROW_END: usize = 5;
const BORDER_X: usize = 12;
const HEADER_BACKGROUND: [u8; 4] = [32, 45, 57, 255];
const ROW_BACKGROUND: [u8; 4] = [31, 35, 39, 255];
const RGB_MASK: u32 = 0x00ff_ffff;
const HEADER_RGB: u32 = 0x202d39;
const ROW_RGB: u32 = 0x1f2327;

#[test]
fn hovered_table_keeps_the_rendered_left_edge_of_the_normal_table() {
    let (normal_canvas, hovered_canvas, width) = render_hover_tables();
    assert_same_table_borders(&normal_canvas, &hovered_canvas, width);
}

fn render_hover_tables() -> (Canvas, Canvas, usize) {
    let (normal, hovered, height) = hover_table_nodes();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: VIEWPORT_WIDTH,
        height,
        scroll_y: 0.0,
    };
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let mut normal_canvas = Canvas::new(area.width, area.height, WHITE);
    let mut hovered_canvas = Canvas::new(area.width, area.height, WHITE);
    host.render(&mut normal_canvas, &normal, area);
    host.render(&mut hovered_canvas, &hovered, area);
    (normal_canvas, hovered_canvas, area.width)
}

fn hover_table_nodes() -> (UiNode, UiNode, usize) {
    let mut node = viewer_node(ViewerNodeKind::Table, "hovered table");
    let projection = table_projection();
    node.rect.height = projection
        .row_heights(TABLE_WIDTH, Default::default())
        .into_iter()
        .sum::<u32>() as f32;
    node.rect.width = TABLE_WIDTH as f32;
    node.rect.x = TABLE_X;
    let normal = KucNodeFactory::new(&[], VIEWPORT_WIDTH as u32)
        .with_table_projection(&node.node_id.0, projection.clone());
    let hovered = KucNodeFactory::new(&[], VIEWPORT_WIDTH as u32)
        .with_table_projection(&node.node_id.0, projection)
        .interaction(ViewerInteractionConfig {
            hover_highlight_enabled: true,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        })
        .hovered_node_id(Some(node.node_id.0.as_str()));
    let normal = UiNode::new(UiNodeKind::Column, "normal").child(normal.viewer_node(&node));
    let hovered = UiNode::new(UiNodeKind::Column, "hovered").child(hovered.viewer_node(&node));
    (normal, hovered, node.rect.height as usize + EXTRA_HEIGHT)
}

fn assert_same_table_borders(normal: &Canvas, hovered: &Canvas, width: usize) {
    let border_positions = |canvas: &Canvas| {
        let row = &canvas.pixels()[ROW_START * width..ROW_END * width];
        let border = row[BORDER_X];
        row.iter()
            .enumerate()
            .filter_map(|(x, &color)| (color == border).then_some(x))
            .collect::<Vec<_>>()
    };
    let expected = border_positions(normal);
    assert_eq!(expected.first(), Some(&BORDER_X));
    assert_eq!(expected.last(), Some(&(VIEWPORT_WIDTH - 13)));
    assert_eq!(border_positions(hovered), expected);
}
#[test]
fn table_grid_uses_theme_header_and_even_row_backgrounds() {
    let (rendered, canvas) = render_themed_table();
    assert_theme_cell_colors(&rendered.children()[0].props().grid.cells);
    assert_theme_pixels(&canvas);
}

fn render_themed_table() -> (UiNode, Canvas) {
    let (rendered, height) = themed_table_node();
    let mut canvas = Canvas::new(TABLE_WIDTH as usize, height, DARK_BACKGROUND);
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::dark(), ViewerTypographyConfig::default());
    host.render(
        &mut canvas,
        &rendered,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: TABLE_WIDTH as usize,
            height,
            scroll_y: 0.0,
        },
    );
    (rendered, canvas)
}

fn themed_table_node() -> (UiNode, usize) {
    let mut projection = table_projection();
    projection.rows.push(ViewerTableRowProjection {
        cells: vec![
            table_cell("third", ViewerTableAlignment::Left),
            table_cell("row", ViewerTableAlignment::Center),
            table_cell("value", ViewerTableAlignment::Right),
        ],
    });
    let mut node = viewer_node(ViewerNodeKind::Table, "themed table");
    node.rect.width = TABLE_WIDTH as f32;
    node.rect.height = projection
        .row_heights(TABLE_WIDTH, Default::default())
        .iter()
        .sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], TABLE_WIDTH)
        .table_backgrounds(Some(HEADER_BACKGROUND), Some(ROW_BACKGROUND))
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    (rendered, node.rect.height as usize)
}

fn assert_theme_cell_colors(cells: &[katana_ui_core::render_model::UiGridCell]) {
    assert_eq!(Some("#202d39"), cells[0].appearance.fill_color.as_deref());
    assert_eq!(None, cells[3].appearance.fill_color.as_deref());
    assert_eq!(Some("#1f2327"), cells[6].appearance.fill_color.as_deref());
}

fn assert_theme_pixels(canvas: &Canvas) {
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| pixel & RGB_MASK == HEADER_RGB)
    );
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| pixel & RGB_MASK == ROW_RGB)
    );
}
#[test]
fn table_grid_ignores_missing_and_transparent_theme_backgrounds() {
    let mut projection = table_projection();
    projection.rows.push(projection.rows[1].clone());
    let mut node = viewer_node(ViewerNodeKind::Table, "transparent table");
    node.rect.width = TABLE_WIDTH as f32;
    node.rect.height = projection
        .row_heights(TABLE_WIDTH, Default::default())
        .iter()
        .sum::<u32>() as f32;
    let rendered = KucNodeFactory::new(&[], TABLE_WIDTH)
        .table_backgrounds(None, Some([1, 2, 3, 0]))
        .with_table_projection(&node.node_id.0, projection)
        .viewer_node(&node);
    assert!(
        rendered.children()[0]
            .props()
            .grid
            .cells
            .iter()
            .all(|cell| cell.appearance.fill_color.is_none())
    );
}
