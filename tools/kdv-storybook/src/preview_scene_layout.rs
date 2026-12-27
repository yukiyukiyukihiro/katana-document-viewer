use super::{
    KucViewerPlan, MeasurementHosts, PreviewBuildRequest, PreviewBuildSupport, PreviewBuilder,
    PreviewConfig, PreviewOutput, PreviewScene, ThemeSnapshot, ViewerNodePlan, diagram_node_ids,
    scene_asset_report,
};
use crate::preview_search_targets::StorybookSearchTargets;
use katana_document_viewer::ViewerTarget;
use katana_ui_core::raster_host::UiTreeDocumentTypography;
use katana_ui_core::render_model::UiTree;

pub(super) struct SceneLayout {
    tree: UiTree,
    theme: ThemeSnapshot,
    document_typography: UiTreeDocumentTypography,
    plan: ViewerNodePlan,
    targets: Vec<ViewerTarget>,
    content_height: f32,
}
impl SceneLayout {
    pub(super) fn measure(
        projected: KucViewerPlan,
        hosts: &mut MeasurementHosts,
        theme: ThemeSnapshot,
        document_typography: UiTreeDocumentTypography,
        config: &PreviewConfig,
        export_surface: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let KucViewerPlan {
            paint_request,
            node_plan,
            content_height,
        } = projected;
        let tree = paint_request.into_tree();
        let targets = PreviewScene::viewer_targets(
            &node_plan,
            &tree,
            hosts.get(&theme, document_typography),
            config.viewport.width,
            content_height,
        )?;
        let content_height = PreviewBuilder::content_height_for_targets(
            content_height,
            &targets,
            config,
            export_surface,
        );
        Ok(Self {
            tree,
            theme,
            document_typography,
            plan: node_plan,
            targets,
            content_height,
        })
    }
    pub(super) fn into_scene(
        self,
        document_id: String,
        request: &PreviewBuildRequest<'_>,
        output: PreviewOutput,
    ) -> PreviewScene {
        let plan = &self.plan;
        let report = scene_asset_report(&output, plan);
        let search = StorybookSearchTargets::collect(
            plan,
            &output.input.artifacts,
            &output.input.search.query,
        );
        let ready = self.index(&output);
        self.finish(document_id, request, output, report, search, ready)
    }
    fn finish(
        self,
        document_id: String,
        request: &PreviewBuildRequest<'_>,
        output: PreviewOutput,
        report: katana_document_viewer::PreviewAssetLoadReport,
        search_targets: Vec<katana_document_viewer::ViewerSearchTarget>,
        ready: SceneIndex,
    ) -> PreviewScene {
        PreviewScene {
            document_id,
            image_surface_count: PreviewBuildSupport::count_image_surfaces(self.tree.root()),
            tree: self.tree,
            theme: self.theme,
            host_action_cache: Default::default(),
            node_count: self.plan.nodes.len(),
            mode: output.state.mode,
            typography: request.typography,
            document_typography: self.document_typography,
            export_surface: request.export_surface,
            asset_request_count: ready.count,
            asset_request_key: ready.key,
            loaded_asset_count: report.loaded_artifact_count,
            failed_asset_count: report.failed_artifact_count,
            surface: output.surface,
            content_height: self.content_height,
            scroll_redraw_sensitive_rects: ready.sensitive,
            scroll_redraw_diagram_boundary_rects: ready.boundaries,
            slideshow_current_page: output.state.slideshow.current_page_index,
            slideshow_max_page: output.state.slideshow.max_page_index,
            diagram_viewports: request.diagram_viewports.clone(),
            diagram_node_ids: diagram_node_ids(&self.plan),
            search_targets,
            targets: self.targets,
            target_lookup: ready.target,
            internal_anchor_lookup: ready.anchors,
            warnings: output.diagnostics.warnings,
        }
    }
    fn index(&self, output: &PreviewOutput) -> SceneIndex {
        SceneIndex {
            count: PreviewBuilder::pending_asset_count(output, &self.plan),
            key: PreviewBuilder::pending_asset_key(output, &self.plan),
            target: PreviewScene::viewer_target_lookup(&self.targets),
            anchors: PreviewScene::viewer_internal_anchor_lookup(&self.plan, &self.targets),
            sensitive: PreviewScene::scroll_redraw_sensitive_rects(&self.plan, &self.targets),
            boundaries: PreviewScene::scroll_redraw_diagram_boundary_rects(
                &self.plan,
                &self.targets,
            ),
        }
    }
}
struct SceneIndex {
    count: usize,
    key: String,
    target: std::collections::BTreeMap<String, usize>,
    anchors: std::collections::BTreeMap<String, usize>,
    sensitive: Vec<katana_document_viewer::ViewerRect>,
    boundaries: Vec<katana_document_viewer::ViewerRect>,
}
