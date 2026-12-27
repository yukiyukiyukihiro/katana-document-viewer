use super::{
    AssetWorkerMessage, PreviewAssetRequestScope, PreviewAssetSceneEvent, PreviewBuildRequest,
    PreviewBuildSupport, PreviewBuilder, PreviewScene,
};
use crate::preview_theme_bridge::MeasurementHosts;
use katana_document_viewer::{
    MarkdownSource, PreviewAssetLoadReport, PreviewConfig, PreviewOutput,
};
pub(super) struct AssetSession {
    source: MarkdownSource,
    config: PreviewConfig,
    pub(super) output: PreviewOutput,
    report: PreviewAssetLoadReport,
    hosts: MeasurementHosts,
}
impl AssetSession {
    pub(super) fn new(
        builder: &PreviewBuilder,
        request: &PreviewBuildRequest<'_>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let source = builder.source_for_fixture(request.fixture)?;
        let config = PreviewBuildSupport::preview_config(
            request.viewport,
            request.scene_scroll_y(),
            request.dark,
            request.interaction.clone(),
            request.mode.clone(),
            request.typography,
            request.search.clone(),
        );
        let output = builder.render_output(&source, &config)?;
        let output =
            builder.output_with_cached_artifacts(&source, &config, request.dark, output)?;

        Ok(Self {
            source,
            config,
            output,
            report: PreviewAssetLoadReport::default(),
            hosts: MeasurementHosts::default(),
        })
    }
    pub(super) fn apply(
        &mut self,
        builder: &PreviewBuilder,
        request: &PreviewBuildRequest<'_>,
        messages: Vec<AssetWorkerMessage>,
    ) -> Result<PreviewScene, String> {
        for message in messages {
            if let Some(artifact) = message.artifact {
                PreviewAssetRequestScope::append_artifact(
                    &mut self.output,
                    artifact,
                    &mut self.report,
                );
            }
        }
        builder
            .store_artifacts(&self.source, &self.config, request.dark, &self.output)
            .map_err(|error| error.to_string())?;
        builder
            .scene_with_hosts(&self.source, request, self.output.clone(), &mut self.hosts)
            .map_err(|error| error.to_string())
    }
    pub(super) fn finish(
        self,
        builder: &PreviewBuilder,
        request: &PreviewBuildRequest<'_>,
        mut emit: impl FnMut(PreviewAssetSceneEvent) -> Result<(), String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scene = builder.scene_from_output(&self.source, request, self.output, self.report)?;
        emit(PreviewAssetSceneEvent {
            scene,
            complete: true,
        })
        .map_err(std::io::Error::other)?;
        Ok(())
    }
}
