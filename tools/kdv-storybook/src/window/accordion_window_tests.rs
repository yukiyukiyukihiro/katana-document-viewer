use crate::mouse::mouse_test_support::MouseFixture;
use crate::mouse::mouse_test_support::{WINDOW_HEIGHT, WINDOW_WIDTH};
use katana_ui_core::render_model::{UiNode, UiNodeKind};

use super::interaction_matrix_support::storybook_with_label;
use super::interaction_matrix_tests::accordion::AccordionBodyChange;

#[test]
fn storybook_window_closed_accordion_click_opens_body_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let accordion = MouseFixture::pointer_for_accordion(&scene)?;
    let accordion_node_id =
        first_accordion_node_id(scene.tree.root()).ok_or("accordion node missing")?;
    assert_eq!(
        Some(false),
        accordion_open_state(scene.tree.root(), accordion_node_id.as_str()),
        "sample_basic details must start closed"
    );

    storybook.scene = Some(scene);
    storybook.scroll_y = accordion.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(storybook.apply_canvas_click(accordion.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    assert_eq!("accordion", storybook.last_command_label);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let after_scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        Some(true),
        accordion_open_state(after_scene.tree.root(), accordion_node_id.as_str()),
        "accordion click must rebuild the KUC scene into open state"
    );

    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    AccordionBodyChange::assert(&before, &after, &accordion, "open");
    Ok(())
}

fn accordion_open_state(node: &UiNode, node_id: &str) -> Option<bool> {
    if node.kind() == UiNodeKind::Accordion && node.id().as_str() == node_id {
        return Some(node.props().interaction.open);
    }
    node.children()
        .iter()
        .find_map(|child| accordion_open_state(child, node_id))
}

fn first_accordion_node_id(node: &UiNode) -> Option<String> {
    if node.kind() == UiNodeKind::Accordion {
        return Some(node.id().as_str().to_string());
    }
    node.children().iter().find_map(first_accordion_node_id)
}
