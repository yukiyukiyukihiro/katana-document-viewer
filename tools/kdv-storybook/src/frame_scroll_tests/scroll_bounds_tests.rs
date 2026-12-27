use super::*;
use crate::sidebar_settings_state::StorybookSettingsState;

const PENDING_SCROLL_OFFSET: f32 = 480.0;
const PENDING_ANIMATION_SCROLL: f32 = 528.0;

#[test]
fn scrolled_katana_sample_frame_changes_preview_without_overdrawing_shell()
-> Result<(), Box<dyn std::error::Error>> {
    let top = ScrollFrameTestSupport::render_fixture("katana/sample.md", 0.0)?;
    let scrolled = ScrollFrameTestSupport::render_fixture("katana/sample.md", 480.0)?;

    assert!(
        preview_diff_pixel_count(&top, &scrolled) > 512,
        "scroll did not move visible preview content"
    );
    assert!(
        StorybookFramePixelGuard::preview_content_pixel_count(&scrolled, true) > 256,
        "scrolled preview content disappeared"
    );
    assert_shell_unchanged(&top, &scrolled);
    Ok(())
}

#[test]
fn bottom_scroll_shows_viewport_tail_space() -> Result<(), Box<dyn std::error::Error>> {
    assert_bottom_tail_space("katana/sample.md")?;
    assert_bottom_tail_space("katana/sample_basic.md")?;
    Ok(())
}

#[test]
fn bottom_scroll_aligns_last_target_top_before_tail_space() -> Result<(), Box<dyn std::error::Error>>
{
    assert_last_target_top_at_bottom_scroll("katana/sample.md")?;
    assert_last_target_top_at_bottom_scroll("katana/sample_basic.md")?;
    Ok(())
}

pub(super) fn assert_bottom_tail_space(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let prepared = ScrollFrameTestSupport::prepare_scene(path, COMPACT_FRAME_HEIGHT)?;
    let bottom_scroll = (prepared.content_height - preview_height(COMPACT_FRAME_HEIGHT)).max(0.0);
    let bottom = ScrollFrameTestSupport::render_prepared(prepared, bottom_scroll);
    let theme_background = dark_theme_rgb("background")?;
    let ratio = tail_background_ratio(&bottom, theme_background);

    assert!(
        ratio > 90,
        "bottom scroll did not expose stable viewport tail space: ratio={ratio}"
    );
    Ok(())
}

pub(super) fn assert_last_target_top_at_bottom_scroll(
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let prepared = ScrollFrameTestSupport::prepare_scene(path, COMPACT_FRAME_HEIGHT)?;
    let last_target = prepared
        .scene
        .targets
        .iter()
        .max_by(|left, right| {
            (left.rect.y + left.rect.height)
                .partial_cmp(&(right.rect.y + right.rect.height))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .ok_or("last target missing")?;
    let last_node_id = last_target.node_id.0.clone();
    let last_rect = last_target.rect;
    let bottom_scroll = (prepared.content_height - preview_height(COMPACT_FRAME_HEIGHT)).max(0.0);

    assert!(
        (bottom_scroll - last_rect.y).abs() <= 0.5,
        "bottom scroll must align the last target with the preview top: path={path} bottom_scroll={bottom_scroll} node_id={} last_rect={:?}",
        last_node_id,
        last_rect
    );
    Ok(())
}

#[test]
fn same_scroll_renders_identically_for_rebuilt_scroll_independent_scene()
-> Result<(), Box<dyn std::error::Error>> {
    let stale_scene = ScrollFrameTestSupport::prepare_scene("katana/sample.md", FRAME_HEIGHT)?;
    let rebuilt_scene = ScrollFrameTestSupport::prepare_scene("katana/sample.md", FRAME_HEIGHT)?;

    let stale_canvas = ScrollFrameTestSupport::render_prepared(stale_scene, 240.0);
    let rebuilt_canvas = ScrollFrameTestSupport::render_prepared(rebuilt_scene, 240.0);

    assert_eq!(
        0,
        preview_diff_pixel_count(&stale_canvas, &rebuilt_canvas),
        "scroll offset was applied differently after scene rebuild"
    );
    Ok(())
}

#[test]
fn pending_asset_animation_does_not_disable_scroll_delta_redraw()
-> Result<(), Box<dyn std::error::Error>> {
    assert_pending_animation_redraw()?;
    Ok(())
}

fn assert_pending_animation_redraw() -> Result<(), Box<dyn std::error::Error>> {
    let prepared =
        ScrollFrameTestSupport::prepare_scene("katana/sample_diagrams.md", FRAME_HEIGHT)?;
    let mut canvas =
        ScrollFrameTestSupport::render_prepared(prepared.clone(), PENDING_SCROLL_OFFSET);
    let interaction = ViewerInteractionConfig::default();
    let settings_state = StorybookSettingsState::default();
    let request = pending_animation_request(&prepared, &interaction, &settings_state);
    assert!(
        StorybookFrameRenderer::redraw_preview_scroll_delta(
            &mut canvas,
            &request,
            PENDING_SCROLL_OFFSET
        ),
        "pending asset animation must not force full preview redraw during scroll"
    );
    Ok(())
}

fn pending_animation_request<'a>(
    prepared: &'a PreparedFrame,
    interaction: &'a ViewerInteractionConfig,
    settings_state: &'a StorybookSettingsState,
) -> FrameRenderRequest<'a> {
    FrameRenderRequest {
        width: FRAME_WIDTH,
        height: prepared.frame_height,
        fixtures: std::slice::from_ref(&prepared.fixture),
        selected_index: 0,
        scene: Some(&prepared.scene),
        scroll_y: PENDING_ANIMATION_SCROLL,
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
        animation_phase: 1,
    }
}
