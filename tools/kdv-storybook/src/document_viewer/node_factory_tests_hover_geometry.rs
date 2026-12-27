use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{ViewerInteractionConfig, ViewerNodeKind, ViewerTypographyConfig};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

const HOVER_ROW_X: f32 = 12.0;
const HOVER_TEXT_WIDTH: f32 = 184.0;
const HOVER_ROW_HEIGHT: f32 = 36.0;
const HOVER_VIEWPORT: u32 = 240;
const HOVER_CANVAS_HEIGHT: usize = 36;
const HOVER_BACKGROUND: u32 = 0xffffff;
const RGB_RED_SHIFT: u32 = 16;
const RGB_GREEN_SHIFT: u32 = 8;
const RGB_CHANNEL_MASK: u32 = 255;
const SHIFTED_TEXT_X: usize = 12;

#[test]
fn hover_surface_preserves_natural_host_geometry_and_semantic_id()
-> Result<(), Box<dyn std::error::Error>> {
    for kind in [
        ViewerNodeKind::Paragraph,
        ViewerNodeKind::Heading { level: 3 },
    ] {
        assert_hover_origin(kind)?;
    }
    Ok(())
}
fn assert_hover_origin(kind: ViewerNodeKind) -> Result<(), Box<dyn std::error::Error>> {
    let mut node = viewer_node(kind, "Body");
    node.rect.x = HOVER_ROW_X;
    node.rect.width = HOVER_TEXT_WIDTH;
    node.rect.height = HOVER_ROW_HEIGHT;
    let interaction = ViewerInteractionConfig {
        hover_highlight_enabled: true,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    };
    let normal_node = KucNodeFactory::new(&[], HOVER_VIEWPORT)
        .interaction(interaction.clone())
        .viewer_node(&node);
    let hovered_node = KucNodeFactory::new(&[], HOVER_VIEWPORT)
        .interaction(interaction)
        .hovered_node_id(Some(node.node_id.0.as_str()));

    let hovered_node = hovered_node.viewer_node(&node);

    assert_hover_surface(&hovered_node, &node);
    assert_hover_geometry(&normal_node, &hovered_node, &node)?;
    assert_hover_pixels(&normal_node, &hovered_node);
    assert_following_row(&normal_node, &hovered_node)?;
    Ok(())
}

fn assert_hover_surface(node: &UiNode, source: &katana_document_viewer::ViewerNode) {
    assert_eq!(UiVisualRole::HoverSurface, node.props().visual_role);
    assert_eq!(
        UiDimension::Px(HOVER_VIEWPORT as u16),
        node.props().common.width
    );
    assert_eq!(source.node_id.0, node.props().common.semantic_node_id);
    assert_eq!(source.node_id.0, node.children()[0].id().as_str());
}

fn hover_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: HOVER_VIEWPORT as usize,
        height: HOVER_CANVAS_HEIGHT,
        scroll_y: 0.0,
    }
}

fn assert_hover_geometry(
    normal: &UiNode,
    hovered: &UiNode,
    node: &katana_document_viewer::ViewerNode,
) -> Result<(), Box<dyn std::error::Error>> {
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let area = hover_area();
    let normal_hit = host
        .document_node_hits(normal, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == node.node_id.0)
        .ok_or("normal text must expose its semantic node hit")?;
    let hovered_hit = host
        .document_node_hits(hovered, area)
        .into_iter()
        .find(|hit| hit.node_id.as_str() == node.node_id.0)
        .ok_or("hovered text must retain its semantic node hit")?;
    assert_eq!(normal_hit.rect, hovered_hit.rect);
    assert_eq!(
        (HOVER_VIEWPORT as usize) - SHIFTED_TEXT_X,
        hovered_hit.rect.width
    );
    assert!(
        hovered_hit
            .semantic_node_id
            .as_ref()
            .is_some_and(|id| id.as_str() == node.node_id.0)
    );
    Ok(())
}

fn assert_hover_pixels(normal: &UiNode, hovered: &UiNode) {
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let area = hover_area();
    let mut normal_canvas = crate::canvas::Canvas::new(
        HOVER_VIEWPORT as usize,
        HOVER_CANVAS_HEIGHT,
        HOVER_BACKGROUND,
    );
    let mut hovered_canvas = crate::canvas::Canvas::new(
        HOVER_VIEWPORT as usize,
        HOVER_CANVAS_HEIGHT,
        HOVER_BACKGROUND,
    );
    host.render(&mut normal_canvas, normal, area);
    host.render(&mut hovered_canvas, hovered, area);
    let ink = |pixel: &u32| {
        (pixel >> RGB_RED_SHIFT) & RGB_CHANNEL_MASK < 100
            && (pixel >> RGB_GREEN_SHIFT) & RGB_CHANNEL_MASK < 100
            && pixel & RGB_CHANNEL_MASK < 100
    };
    let normal_ink: Vec<_> = normal_canvas.pixels().iter().map(ink).collect();
    let hovered_ink: Vec<_> = hovered_canvas.pixels().iter().map(ink).collect();
    assert_ink_preserved(&normal_ink, &hovered_ink);
}

fn assert_ink_preserved(normal: &[bool], hovered: &[bool]) {
    assert!(normal.iter().filter(|pixel| **pixel).count() > 20);
    assert_eq!(
        0,
        normal
            .iter()
            .zip(hovered)
            .filter(|(a, b)| **a && !**b)
            .count()
    );
    let shifted = normal
        .iter()
        .enumerate()
        .filter(|(index, pixel)| {
            **pixel
                && (index % (HOVER_VIEWPORT as usize) < SHIFTED_TEXT_X
                    || !hovered[index - SHIFTED_TEXT_X])
        })
        .count();
    assert!(shifted > 20);
}

fn assert_following_row(
    normal: &UiNode,
    hovered: &UiNode,
) -> Result<(), Box<dyn std::error::Error>> {
    let following = UiNode::new(UiNodeKind::Text, "Following").stable_node_id("following");
    let normal_row = UiNode::new(UiNodeKind::Column, "")
        .child(normal.clone())
        .child(following.clone());
    let hovered_row = UiNode::new(UiNodeKind::Column, "")
        .child(hovered.clone())
        .child(following);
    let host =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default());
    let y = |row: &UiNode| {
        host.document_node_hits(row, hover_area())
            .into_iter()
            .find(|hit| hit.node_id.as_str() == "following")
            .map(|hit| hit.rect.y)
            .ok_or("following node must be hit-testable")
    };
    assert_eq!(y(&normal_row)?, y(&hovered_row)?);
    Ok(())
}
