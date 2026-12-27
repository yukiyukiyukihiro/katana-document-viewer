use super::{
    KucThemeBridge, KucViewerAdapter, KucViewerConfig, KucViewerError, UiDimension, UiNode,
    UiNodeKind, UiTreeRenderArea, ViewerNode,
};
use crate::preview_theme_bridge::{MeasuredViewerTypography, MeasurementHosts};
use katana_document_viewer::ViewerTypographyConfig;
use katana_ui_core_storybook::UiTreeSurfaceHost;

const NATURAL_HEIGHT_MULTIPLIER: f32 = 1.5;

pub(super) struct InteractiveRows<'a> {
    pub(super) host: &'a UiTreeSurfaceHost,
    pub(super) metrics: MeasuredViewerTypography,
    pub(super) font_size: f32,
    width: usize,
}

impl<'a> InteractiveRows<'a> {
    pub(super) fn measure(
        typography: ViewerTypographyConfig,
        config: &KucViewerConfig,
        width: u32,
        hosts: &'a mut MeasurementHosts,
    ) -> Result<Option<Self>, KucViewerError> {
        if config.export_surface {
            return Ok(None);
        }
        let metrics = KucThemeBridge::measured_viewer_typography(typography)
            .map_err(KucViewerError::ViewerMetrics)?;
        let document = KucThemeBridge::try_document_typography(typography)
            .map_err(KucViewerError::ViewerMetrics)?;
        Ok(Some(Self {
            host: hosts.get(&config.theme, document),
            metrics,
            font_size: f32::from(typography.preview_font_size),
            width: width as usize,
        }))
    }

    pub(super) fn heading(
        &self,
        node: &ViewerNode,
        child: UiNode,
        level: u8,
        added_height: &mut f32,
    ) -> Result<UiNode, KucViewerError> {
        let natural = self.natural_height(&child, &node.node_id.0)?;
        if natural <= self.metrics.plan.heading_row_height(level) * NATURAL_HEIGHT_MULTIPLIER {
            return Ok(child);
        }
        /* WHY: 折り返しで計画高を超えた分だけ後続ブロックを下げる。 */
        let height = natural.max(node.rect.height);
        *added_height += height - node.rect.height;
        Ok(UiNode::new(UiNodeKind::Stack, "")
            .height(KucViewerAdapter::logical_height(height))
            .child(child.height(KucViewerAdapter::logical_height(height))))
    }

    fn natural_height(&self, child: &UiNode, id: &str) -> Result<f32, KucViewerError> {
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: self.width,
            height: u16::MAX as usize,
            scroll_y: 0.0,
        };
        /* WHY: 自然高の測定時だけ計画高の固定を外して、実際の折り返しを反映する。 */
        let natural = child.clone().height(UiDimension::Auto);
        self.host
            .document_node_hits(&natural, area)
            .iter()
            .filter(|hit| hit.node_id.as_str() == id)
            .map(|hit| hit.rect.height)
            .max()
            .map(|height| height as f32)
            .ok_or_else(|| {
                KucViewerError::ViewerMetrics(format!(
                    "missing KUC document hit for heading node {id}"
                ))
            })
    }
}
