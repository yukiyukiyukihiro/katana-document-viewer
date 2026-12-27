use super::link_target::LinkPointer;
use super::*;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_paragraph_link_hover_and_click_use_same_kuc_action_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let link = paragraph_link_pointer(&scene)?;
    storybook.scene = Some(scene.clone());
    storybook.scroll_y = link.scroll_y;

    assert_paragraph_link_hover(&mut storybook, &link);
    assert_paragraph_link_command(&scene, &link)?;

    assert!(storybook.apply_canvas_click(link.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("link", storybook.last_command_label);
    Ok(())
}

fn assert_paragraph_link_hover(storybook: &mut super::super::StorybookWindow, link: &LinkPointer) {
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        link.pointer.x,
        link.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            link.pointer.x,
            link.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_hover_surface_increased(&normal, &hovered, "paragraph link");
}

fn assert_paragraph_link_command(
    scene: &PreviewScene,
    link: &LinkPointer,
) -> Result<(), Box<dyn std::error::Error>> {
    let command = StorybookMouse::command_for_click(
        scene,
        link.scroll_y,
        link.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing paragraph link command"))?;
    let ViewerCommand::Link(command) = command else {
        return Err(std::io::Error::other("expected paragraph link command").into());
    };
    assert!(command.target.source.raw.text.contains("日本語"));
    assert!(!command.target.source.raw.text.contains("- [Normal link]"));
    Ok(())
}
