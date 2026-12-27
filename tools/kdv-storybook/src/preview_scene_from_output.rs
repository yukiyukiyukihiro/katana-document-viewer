use katana_document_viewer::PreviewConfig;
use katana_ui_core::theme::ThemeSnapshot;
#[path = "preview_scene_layout.rs"]
mod layout;
use super::PreviewBuilder;
use crate::KucViewerPlan;
use crate::preview_build_request::PreviewBuildRequest;
use crate::preview_build_support::{KucConfigState, PreviewBuildSupport};
use crate::preview_scene::PreviewScene;
use crate::preview_theme_bridge::{KucThemeBridge, MeasurementHosts};
use katana_document_viewer::{
    MarkdownSource, PreviewAssetLoadReport, PreviewOutput, ViewerNodeKind, ViewerNodePlan,
};
use layout::SceneLayout;
use std::collections::BTreeSet;

#[path = "preview_scene_asset_report.rs"]
mod asset_report;
use asset_report::scene_asset_report;

impl PreviewBuilder {
    pub(crate) fn scene_from_output(
        &self,
        source: &MarkdownSource,
        request: &PreviewBuildRequest<'_>,
        output: PreviewOutput,
        _asset_report: PreviewAssetLoadReport,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        self.scene_with_hosts(source, request, output, &mut MeasurementHosts::default())
    }

    pub(super) fn scene_with_hosts(
        &self,
        source: &MarkdownSource,
        request: &PreviewBuildRequest<'_>,
        mut output: PreviewOutput,
        hosts: &mut MeasurementHosts,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        let (theme_snapshot, config) = Self::render_config(request);
        if request.attach_surface {
            self.engine.attach_surface(&mut output, &config);
        }
        let kuc_theme = if request.export_surface {
            KucThemeBridge::from_kdv_export_surface(&theme_snapshot)?
        } else {
            KucThemeBridge::from_kdv(&theme_snapshot)?
        };
        let theme = PreviewBuildSupport::with_document_typography(kuc_theme, request.typography);
        let document_typography = if request.export_surface {
            katana_ui_core::raster_host::UiTreeDocumentTypography::new()
        } else {
            KucThemeBridge::try_document_typography(request.typography)?
        };
        let projected = self.project_scene(&output, request, &config, &theme, hosts)?;
        let layout = SceneLayout::measure(
            projected,
            hosts,
            theme,
            document_typography,
            &config,
            request.export_surface,
        )?;
        let document_id = Self::document_id(source, request);
        Ok(layout.into_scene(document_id, request, output))
    }

    fn project_scene(
        &self,
        output: &PreviewOutput,
        request: &PreviewBuildRequest<'_>,
        config: &PreviewConfig,
        theme: &ThemeSnapshot,
        hosts: &mut MeasurementHosts,
    ) -> Result<KucViewerPlan, Box<dyn std::error::Error>> {
        let state = KucConfigState {
            diagram_viewports: request.diagram_viewports.clone(),
            image_viewports: request.image_viewports.clone(),
            task_state_overrides: request.task_state_overrides.clone(),
            accordion_open_overrides: request.accordion_open_overrides.clone(),
            copied_code_node_ids: request.copied_code_node_ids.clone(),
        };
        let kuc =
            PreviewBuildSupport::kuc_config(config, theme.clone(), request.typography, state)?
                .export_surface(request.export_surface);
        Ok(self.host.project_with_hosts(output, &kuc, hosts)?)
    }

    fn content_height_for_targets(
        content_height: f32,
        targets: &[katana_document_viewer::ViewerTarget],
        config: &katana_document_viewer::PreviewConfig,
        export_surface: bool,
    ) -> f32 {
        if export_surface {
            return content_height;
        }
        let Some(last_target_y) = targets
            .iter()
            .map(|target| target.rect.y)
            .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
        else {
            return content_height;
        };
        /* WHY: KUC host の矩形をスクロール契約とし、adapter の事前 geometry が持つ 二重の末尾余白を残すと最終 target の下で bottom scroll が止まるため。 */
        last_target_y + config.viewport.height
    }

    fn document_id(source: &MarkdownSource, request: &PreviewBuildRequest<'_>) -> String {
        source
            .document_id
            .clone()
            .unwrap_or_else(|| request.fixture.label.clone())
    }
}

fn diagram_node_ids(node_plan: &ViewerNodePlan) -> BTreeSet<String> {
    node_plan
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, ViewerNodeKind::Diagram { .. }))
        .map(|node| node.node_id.0.clone())
        .collect()
}
