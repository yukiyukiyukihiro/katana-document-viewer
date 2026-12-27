use super::*;
use crate::preview::PreviewScene;
use crate::sidebar_settings_state::StorybookSettingsState;

type LazySceneMetrics = (PreviewScene, Duration, Duration, Duration, Duration);
type RenderTiming = (Duration, Duration, Duration);
const LAZY_VIEWPORT: ViewerViewport = ViewerViewport {
    width: PREVIEW_WIDTH,
    height: PREVIEW_HEIGHT,
};

#[path = "fixture_switch_cached_tests.rs"]
mod cached;

#[test]
#[ignore = "release-only performance gate"]
fn cached_round_trip_storybook_switch_stays_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let (elapsed, scene_elapsed, render_elapsed, sidebar_misses) =
        cached::cached_round_trip_measurement()?;
    assert!(
        elapsed <= STORYBOOK_SWITCH_BUDGET,
        "cached round-trip switch took {elapsed:?}, scene {scene_elapsed:?}, render {render_elapsed:?}, sidebar_misses {sidebar_misses}, budget {STORYBOOK_SWITCH_BUDGET:?}"
    );
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn lazy_storybook_switch_renders_frame_inside_interactive_budget()
-> Result<(), Box<dyn std::error::Error>> {
    warm_storybook_renderer()?;
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let started = Instant::now();
    let (scene, source_elapsed, config_elapsed, output_elapsed, scene_elapsed) =
        build_lazy_switch_scene(&fixture)?;
    let build_elapsed = started.elapsed();
    let (render_elapsed, sidebar_elapsed, content_elapsed) =
        render_lazy_switch_frame(&fixture, &scene)?;
    let elapsed = started.elapsed();

    assert!(
        elapsed <= STORYBOOK_SWITCH_BUDGET,
        "lazy Storybook switch frame took {elapsed:?}, source {source_elapsed:?}, config {config_elapsed:?}, output {output_elapsed:?}, scene {scene_elapsed:?}, build {build_elapsed:?}, render {render_elapsed:?}, sidebar {sidebar_elapsed:?}, content {content_elapsed:?}, budget {STORYBOOK_SWITCH_BUDGET:?}"
    );
    Ok(())
}

fn build_lazy_switch_scene(
    fixture: &StorybookFixture,
) -> Result<LazySceneMetrics, Box<dyn std::error::Error>> {
    let builder = PreviewBuilder::default();
    let viewport = LAZY_VIEWPORT;
    let source_started = Instant::now();
    let source = builder.source_for_fixture(fixture)?;
    let source_elapsed = source_started.elapsed();
    let config_started = Instant::now();
    let config = PreviewBuildSupport::preview_config(
        viewport,
        0.0,
        true,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        Default::default(),
        ViewerSearchState::default(),
    );
    let config_elapsed = config_started.elapsed();
    let output_started = Instant::now();
    let output = builder.render_output(&source, &config)?;
    let output_elapsed = output_started.elapsed();
    let request = lazy_preview_request(fixture, viewport);
    let scene_started = Instant::now();
    let scene = builder.scene_from_output(&source, &request, output, Default::default())?;
    Ok((
        scene,
        source_elapsed,
        config_elapsed,
        output_elapsed,
        scene_started.elapsed(),
    ))
}

fn lazy_preview_request(
    fixture: &StorybookFixture,
    viewport: ViewerViewport,
) -> PreviewBuildRequest<'_> {
    PreviewBuildRequest {
        fixture,
        viewport,
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode: ViewerMode::Document,
        typography: Default::default(),
        search: ViewerSearchState::default(),
        diagram_viewports: BTreeMap::new(),
        image_viewports: BTreeMap::new(),
        task_state_overrides: BTreeMap::new(),
        accordion_open_overrides: BTreeMap::new(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::Lazy,
        attach_surface: false,
        export_surface: false,
    }
}

fn render_lazy_switch_frame(
    fixture: &StorybookFixture,
    scene: &PreviewScene,
) -> Result<RenderTiming, Box<dyn std::error::Error>> {
    let interaction = ViewerInteractionConfig::default();
    let settings_state = StorybookSettingsState::default();
    let request = lazy_frame_request(fixture, scene, &interaction, &settings_state);
    let render_started = Instant::now();
    let sidebar_started = Instant::now();
    let sidebar = StorybookFrameRenderer::render_sidebar(&request);
    let sidebar_elapsed = sidebar_started.elapsed();
    let content_started = Instant::now();
    let _canvas = StorybookFrameRenderer::render_with_sidebar(request, &sidebar);
    Ok((
        render_started.elapsed(),
        sidebar_elapsed,
        content_started.elapsed(),
    ))
}

fn lazy_frame_request<'a>(
    fixture: &'a StorybookFixture,
    scene: &'a PreviewScene,
    interaction: &'a ViewerInteractionConfig,
    settings_state: &'a StorybookSettingsState,
) -> FrameRenderRequest<'a> {
    FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: std::slice::from_ref(fixture),
        selected_index: 0,
        scene: Some(scene),
        scroll_y: 0.0,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state,
        dark: true,
        interaction,
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id: None,
        hovered_action_node_id: None,
        animation_phase: 0,
    }
}

pub(super) fn warm_storybook_renderer() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_basic.md".to_string(),
        path: fixture_path("katana/sample_basic.md"),
    };
    let scene = PreviewBuilder::default().build_lazy_with_mode_and_search(
        &fixture,
        ViewerViewport {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        ViewerSearchState::default(),
    )?;
    let sidebar = render_sidebar_for_scroll(&fixture, &scene);
    render_scroll_frame_with_sidebar(&fixture, &scene, 0.0, &sidebar);
    Ok(())
}
