use super::*;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_media_control_hover_draws_interactive_preset_border()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = MouseFixture::sample_diagram_controls_scene()?;
    let hit = MouseFixture::pointer_for_media_action(&scene, "fullscreen")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    assert_media_hover_and_click(&mut storybook, &hit)?;
    Ok(())
}

#[test]
fn storybook_window_link_hover_draws_block_hover_surface() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let link = MouseFixture::pointer_for_link(&scene, "Normal link", "https://github.com")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = link.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        link.pointer.x,
        link.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert_hover_surface_increased(&normal, &hovered, "link");
    Ok(())
}

#[test]
fn storybook_window_plain_block_hover_draws_viewer_hover_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = pointer_for_plain_block(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert!(
        storybook.hovered_node_id.is_some(),
        "plain block hover must resolve a viewer target"
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "plain block hover must change viewer pixels"
    );
    Ok(())
}

#[test]
fn storybook_window_plain_block_hover_uses_kuc_node_hit_cache()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = pointer_for_plain_block(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered_node_id = storybook
        .hovered_node_id
        .as_ref()
        .ok_or_else(|| std::io::Error::other("missing hovered node id"))?;
    let cache = storybook
        .document_interaction_surface_cache
        .as_ref()
        .ok_or_else(|| std::io::Error::other("missing interaction cache"))?;

    assert_hover_cache_contains(cache, hovered_node_id);
    Ok(())
}

fn assert_media_hover_and_click(
    storybook: &mut super::super::StorybookWindow,
    hit: &crate::mouse::mouse_test_support::PointerHit,
) -> Result<(), Box<dyn std::error::Error>> {
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert!(storybook.hovered_node_id.is_some());
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(pixel_diff_count(&normal, &hovered) > 0);
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    Ok(())
}

fn assert_hover_cache_contains(
    cache: &crate::window::window_types::StorybookDocumentInteractionSurfaceCache,
    node_id: &str,
) {
    assert!(
        cache
            .node_hits
            .iter()
            .any(|hit| hit.node_id.as_str() == node_id),
        "window hover must resolve viewer hover from KUC node hit cache"
    );
}
