use super::super::html_height_test_support::table_row;
use super::SurfaceHeightCase;
use crate::{ViewerNodeKind, ViewerNodePlan};
use katana_markdown_model::{KmmNodeKind, TableNode};

const SENTENCE: &str = "↑ \"English | 日本語\" should appear on the same line, centered.";
const LINE_HEIGHT: f32 = 23.0;

pub(super) fn layouts() -> Result<[SurfaceHeightCase; 2], Box<dyn std::error::Error>> {
    let mut input = SurfaceHeightCase::sample_input()?;
    let paragraph = SurfaceHeightCase::from_input(input.clone());
    let node = input
        .snapshot
        .document
        .nodes
        .iter_mut()
        .find(|node| node.source.raw.text == SENTENCE)
        .ok_or("pipe sentence must be present")?;
    assert_eq!(KmmNodeKind::Paragraph, node.kind);

    /* WHY: KMM 0.2.8 は区切り行のない文を段落とする。表として渡された場合の従来の配置も固定する。 */
    let cells: Vec<_> = SENTENCE.split('|').map(str::trim).collect();
    node.kind = KmmNodeKind::Table(TableNode {
        alignments: Vec::new(),
        rows: vec![table_row(&cells)],
    });
    node.children.clear();
    Ok([paragraph, SurfaceHeightCase::from_input(input)])
}

#[test]
fn pipe_sentence_only_moves_following_nodes_by_one_line() -> Result<(), Box<dyn std::error::Error>>
{
    let [paragraph, table_fallback] = layouts()?;
    assert_eq!(188, paragraph.plan.nodes.len());
    assert_eq!(paragraph.plan.nodes.len(), table_fallback.plan.nodes.len());
    assert_layout_difference(&paragraph.plan, &table_fallback.plan);
    Ok(())
}

fn assert_layout_difference(paragraph: &ViewerNodePlan, table_fallback: &ViewerNodePlan) {
    let mut shift = 0.0;
    for (current, fallback) in paragraph.nodes.iter().zip(&table_fallback.nodes) {
        assert_eq!(current.source, fallback.source);
        assert_eq!(current.text, fallback.text);
        assert_eq!(current.kind, fallback.kind);
        assert_eq!(current.rect.x, fallback.rect.x);
        assert_eq!(current.rect.width, fallback.rect.width);
        assert_eq!(current.rect.y + shift, fallback.rect.y);
        if current.source.raw.text == SENTENCE {
            assert_eq!(0.0, shift);
            assert_eq!(ViewerNodeKind::Paragraph, current.kind);
            assert_eq!(SENTENCE, current.text);
            assert_eq!(626.0, current.rect.y);
            assert_eq!(LINE_HEIGHT, current.rect.height);
            assert_eq!(2.0 * LINE_HEIGHT, fallback.rect.height);
            shift = LINE_HEIGHT;
        } else {
            assert_eq!(current.rect.height, fallback.rect.height);
        }
    }
    assert_eq!(LINE_HEIGHT, shift);
    assert_eq!(
        paragraph.content_height + shift,
        table_fallback.content_height
    );
}
