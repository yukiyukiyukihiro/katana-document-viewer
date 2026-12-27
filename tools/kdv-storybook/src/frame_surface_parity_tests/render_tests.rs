use super::*;

const FRAME_GUTTER: usize = 96;

impl SurfaceParitySupport {
    pub(super) fn build_export_tree_scene(
        path: &str,
        dark: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        let fixture = Self::fixture(path);
        let builder = PreviewBuilder::default();
        builder.build_scene(PreviewBuildRequest {
            fixture: &fixture,
            viewport: Self::viewport(PREVIEW_HEIGHT),
            dark,
            theme: None,
            interaction: Self::surface_parity_interaction(),
            mode: ViewerMode::Document,
            typography: Default::default(),
            search: ViewerSearchState::default(),
            diagram_viewports: BTreeMap::new(),
            image_viewports: BTreeMap::new(),
            task_state_overrides: BTreeMap::new(),
            accordion_open_overrides: BTreeMap::new(),
            copied_code_node_ids: Default::default(),
            asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
            attach_surface: false,
            export_surface: true,
        })
    }

    pub(super) fn render_fixture(
        path: &str,
        dark: bool,
    ) -> Result<RenderedSurfaceFixture, Box<dyn std::error::Error>> {
        let fixture = Self::fixture(path);
        let builder = PreviewBuilder::default();
        let initial_scene = Self::build_parity_scene_with_surface_attachment(
            &builder,
            &fixture,
            Self::viewport(PREVIEW_HEIGHT),
            dark,
            Self::surface_parity_interaction(),
            BTreeMap::new(),
            false,
        )?;
        let accordion_open_overrides = Self::accordion_open_overrides(&initial_scene);
        let scene = Self::build_parity_scene(
            &builder,
            &fixture,
            Self::viewport(initial_scene.content_height.max(PREVIEW_HEIGHT)),
            dark,
            Self::surface_parity_interaction(),
            accordion_open_overrides,
        )?;
        let frame_height = scene
            .surface
            .as_ref()
            .map(|surface| surface.height as usize + HEADER_HEIGHT + FRAME_GUTTER)
            .unwrap_or(FRAME_MIN_HEIGHT)
            .max(FRAME_MIN_HEIGHT);
        let canvas = Self::render_frame(&fixture, &scene, frame_height, dark);
        Ok(RenderedSurfaceFixture { canvas, scene })
    }

    fn render_frame(
        fixture: &StorybookFixture,
        scene: &crate::preview::PreviewScene,
        frame_height: usize,
        dark: bool,
    ) -> Canvas {
        let fixtures = [fixture.clone()];
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: FRAME_WIDTH,
            height: frame_height,
            fixtures: &fixtures,
            selected_index: 0,
            scene: Some(scene),
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark,
            interaction: &Self::surface_parity_interaction(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        })
    }

    pub(super) fn fixture(path: &str) -> StorybookFixture {
        StorybookFixture {
            label: path.to_string(),
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../assets/fixtures/{path}")),
        }
    }

    pub(super) fn viewport(height: f32) -> ViewerViewport {
        ViewerViewport {
            width: SURFACE_WIDTH as f32,
            height,
        }
    }
}
