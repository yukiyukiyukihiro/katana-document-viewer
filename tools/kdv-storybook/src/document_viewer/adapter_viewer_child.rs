#[path = "adapter_heading_spacing.rs"]
mod heading_spacing;
use super::{
    BTreeMap, Column, EMPTY_VIEWER_TEXT, KucNodeFactory, KucThemeBridge, KucViewerAdapter,
    KucViewerConfig, KucViewerError, PreviewOutput, Text, UiDimension, UiNode, UiNodeKind,
    UiTreeRenderArea, ViewerNode, ViewerNodeKind, ViewerNodePlan, ViewerTableRowMetrics,
};
use heading_spacing::{LineOrigins, heading_run_offset};

const HEIGHT_EPSILON: f32 = 0.01;

#[path = "adapter_row_measurement.rs"]
mod measurement;
use measurement::InteractiveRows;

impl KucViewerAdapter {
    pub(super) fn viewer_child(
        output: &PreviewOutput,
        plan: &ViewerNodePlan,
        config: &KucViewerConfig,
        tables: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
        hosts: &mut super::MeasurementHosts,
    ) -> Result<(UiNode, f32), KucViewerError> {
        if plan.nodes.is_empty() {
            return Ok((Text::new(EMPTY_VIEWER_TEXT).into(), 0.0));
        }
        let rows = DocumentRows::prepare(output, config, tables, hosts)?;
        let mut column = Column::new();
        let mut cursor = RowCursor::default();
        for (index, node) in plan.nodes.iter().enumerate() {
            let gap = cursor.next_gap(plan, index, &rows);
            column = Self::append_gap_from_plan(column, gap);
            let child = rows.render(node, &mut cursor.added_height)?;
            column = column.child(child);
        }
        Ok((
            Self::viewer_content_node(column, config),
            cursor.added_height,
        ))
    }
}

struct DocumentRows<'a> {
    factory: KucNodeFactory<'a>,
    interactive: Option<InteractiveRows<'a>>,
    display_height: f32,
    font_size: f32,
}

impl<'a> DocumentRows<'a> {
    fn prepare(
        output: &'a PreviewOutput,
        config: &'a KucViewerConfig,
        tables: Option<&BTreeMap<String, ViewerTableRowMetrics>>,
        hosts: &'a mut super::MeasurementHosts,
    ) -> Result<Self, KucViewerError> {
        let typography = output.input.typography;
        let display_height = KucThemeBridge::body_line_height(typography);
        let width = KucViewerAdapter::content_width(config.viewport.width, config);
        let media_width = KucViewerAdapter::media_content_width(config.viewport.width, config);
        let interactive = InteractiveRows::measure(typography, config, width, hosts)?;
        let metrics = interactive.as_ref().map(|row| row.metrics);
        let factory = KucViewerAdapter::node_factory(output, config, width, media_width)
            .viewer_node_plan_metrics(metrics)
            .table_row_metrics(tables.cloned().unwrap_or_default())
            .measured_body_line_height(metrics.map_or(display_height, |m| m.body_row_height()))
            .with_list_host(interactive.as_ref().map(|row| row.host));
        Ok(Self {
            factory,
            interactive,
            display_height,
            font_size: f32::from(typography.preview_font_size),
        })
    }

    fn render(&self, node: &ViewerNode, added_height: &mut f32) -> Result<UiNode, KucViewerError> {
        let child = self.factory.viewer_node(node);
        if let Some(error) = self.factory.take_measurement_error() {
            return Err(KucViewerError::ViewerMetrics(error));
        }
        let Some(interactive) = &self.interactive else {
            return Ok(child);
        };
        if let ViewerNodeKind::Heading { level } = &node.kind
            && !node.text.trim().is_empty()
        {
            return interactive.heading(node, child, *level, added_height);
        }
        if cfg!(target_os = "linux")
            && self.is_one_line(node.rect.height)
            && Self::displays_as_body(node, &child)
        {
            return Ok(child.height(KucViewerAdapter::logical_height(self.display_height)));
        }
        Ok(child)
    }

    fn is_one_line(&self, height: f32) -> bool {
        self.interactive
            .as_ref()
            .is_some_and(|row| (height - row.metrics.body_row_height()).abs() < HEIGHT_EPSILON)
    }

    fn displays_as_body(node: &ViewerNode, child: &UiNode) -> bool {
        matches!(node.kind, ViewerNodeKind::Rule)
            || (matches!(node.kind, ViewerNodeKind::Paragraph)
                && child.kind() == UiNodeKind::Text
                && !node.text.contains('\n')
                && !node.spans.iter().any(|s| !s.link_target.is_empty()))
    }
}

#[derive(Default)]
struct RowCursor {
    y: f32,
    added_height: f32,
    measured_spacers: f64,
    previous_one_line_body: bool,
    origins: LineOrigins,
    heading_offset: f32,
    heading_run_end: usize,
}

impl RowCursor {
    fn next_gap(&mut self, plan: &ViewerNodePlan, index: usize, rows: &DocumentRows<'_>) -> f32 {
        let node = &plan.nodes[index];
        let mut gap = node.rect.y - self.y;
        if cfg!(target_os = "linux")
            && let Some(measurement) = &rows.interactive
        {
            if self.previous_one_line_body
                && matches!(node.kind, ViewerNodeKind::Heading { .. })
                && rows.is_one_line(gap)
            {
                gap = rows.display_height;
            }
            /* WHY: 表の前の連続見出しをまとめて動かし、直後で差し引いて表の位置を保つ。 */
            let offset = heading_run_offset(
                plan,
                index,
                &mut self.heading_run_end,
                self.heading_offset,
                rows.font_size,
            );
            gap += self
                .origins
                .adjustment(plan, index, measurement.metrics, gap);
            gap += offset - self.heading_offset;
            self.heading_offset = offset;
        }
        self.previous_one_line_body =
            matches!(node.kind, ViewerNodeKind::Paragraph) && rows.is_one_line(node.rect.height);
        self.y = node.rect.y + node.rect.height;
        KucViewerAdapter::project_gap(gap, rows.interactive.is_none(), &mut self.measured_spacers)
    }
}
