use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use katana_document_viewer::{ViewerDiagramKind, ViewerHtmlRole, ViewerNodeKind};
use katana_ui_core::render_model::UiDimension;
use katana_ui_core::render_model::UiNode;

const RULE_HEIGHT: f32 = 34.0;

#[test]
fn markdown_blocks_use_viewer_row_width_for_resize_and_hit_alignment() {
    let factory = KucNodeFactory::new(&[], 320);
    let blocks = markdown_blocks(&factory);
    assert_all_block_widths(&blocks);
}

fn markdown_blocks(factory: &KucNodeFactory<'_>) -> Vec<UiNode> {
    let body = factory.viewer_node(&viewer_node(ViewerNodeKind::Paragraph, "body"));
    let table = factory.viewer_node(&viewer_node(ViewerNodeKind::Table, "A | B\n1 | 2"));
    let mut rule_node = viewer_node(ViewerNodeKind::Rule, "");
    rule_node.rect.height = RULE_HEIGHT;
    let rule = factory.viewer_node(&rule_node);
    let diagram = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD; A-->B",
    ));
    let html = html_blocks(factory);
    vec![
        body,
        table,
        rule,
        diagram,
        html[0].clone(),
        html[1].clone(),
        html[2].clone(),
    ]
}

fn html_blocks(factory: &KucNodeFactory<'_>) -> Vec<UiNode> {
    [
        ViewerHtmlRole::Centered,
        ViewerHtmlRole::Right,
        ViewerHtmlRole::Left,
    ]
    .into_iter()
    .map(|role| factory.viewer_node(&viewer_node(ViewerNodeKind::Html { role }, "html")))
    .collect()
}

fn assert_all_block_widths(nodes: &[UiNode]) {
    for node in nodes {
        assert_eq!(UiDimension::Px(320), node.props().common.width);
    }
}
