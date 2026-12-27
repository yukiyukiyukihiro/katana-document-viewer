use super::{ViewerNodeKind, ViewerNodePlan};
use katana_document_viewer::ViewerNodePlanMetrics;

const HALF_LINE_HEIGHT: f32 = 0.5;

pub(super) fn heading_run_offset(
    plan: &ViewerNodePlan,
    index: usize,
    run_end: &mut usize,
    current: f32,
    font_size: f32,
) -> f32 {
    if index < *run_end {
        return current;
    }
    let nodes = &plan.nodes;
    if !matches!(nodes[index].kind, ViewerNodeKind::Heading { .. }) {
        return 0.0;
    }
    *run_end = index
        + nodes[index..]
            .iter()
            .take_while(|n| matches!(n.kind, ViewerNodeKind::Heading { .. }))
            .count();
    let Some(table) = nodes
        .get(*run_end)
        .filter(|n| matches!(n.kind, ViewerNodeKind::Table))
    else {
        return 0.0;
    };
    let last = &nodes[*run_end - 1].rect;
    let available = (table.rect.y - last.y - last.height).max(0.0);
    available.min(font_size * HALF_LINE_HEIGHT)
}

#[derive(Default)]
pub(super) struct LineOrigins {
    offset: f32,
}

impl LineOrigins {
    /* WHY: 見出し列内の丸めを積算し、列の外へ出る所で相殺する。
     * 文書の後半へ局所的な補正が蓄積しないよう、前の行との差だけを適用する。 */
    pub(super) fn adjustment(
        &mut self,
        plan: &ViewerNodePlan,
        index: usize,
        metrics: ViewerNodePlanMetrics,
        gap: f32,
    ) -> f32 {
        let next = self.next_offset(plan, index, metrics, gap);
        let delta = next - self.offset;
        self.offset = next;
        delta
    }

    fn next_offset(
        &self,
        plan: &ViewerNodePlan,
        index: usize,
        metrics: ViewerNodePlanMetrics,
        gap: f32,
    ) -> f32 {
        let Some(previous) = index.checked_sub(1).map(|i| &plan.nodes[i]) else {
            return 0.0;
        };
        let ViewerNodeKind::Heading { level } = &previous.kind else {
            return 0.0;
        };
        let line = metrics.heading_row_height(*level);
        let body = metrics.body_row_height();
        match plan.nodes[index].kind {
            ViewerNodeKind::Heading { level: next } => {
                let prior_inset = super::KucThemeBridge::heading_text_inset(body, line);
                let next_inset = super::KucThemeBridge::heading_text_inset(
                    body,
                    metrics.heading_row_height(next),
                );
                self.offset + Self::quantization(line) + Self::quantization(body) + prior_inset
                    - next_inset
            }
            ViewerNodeKind::Diagram { .. } => {
                let spacing = body - metrics.newline_advance();
                let origin = super::KucThemeBridge::heading_text_inset(body, line);
                spacing + origin - gap
            }
            _ => 0.0,
        }
    }

    /* WHY: KatanA の2倍密度の文字行は半論理ピクセル単位で確定する。 */
    fn quantization(value: f32) -> f32 {
        const DENSITY: f32 = 2.0;
        (value * DENSITY).round() / DENSITY - value
    }
}
