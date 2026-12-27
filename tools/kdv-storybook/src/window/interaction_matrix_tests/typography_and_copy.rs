use super::*;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_preview_font_setting_rebuilds_scene_and_preview_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert_preview_font_size(&storybook, 14)?;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let (font_x, font_y) =
        settings_field_point(&storybook, StorybookSettingsField::PreviewFontSize)?;
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(font_x, font_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert_eq!(16, storybook.typography.preview_font_size);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert_eq!(
        16,
        storybook
            .scene
            .as_ref()
            .ok_or("scene missing")?
            .typography
            .preview_font_size
    );
    assert_preview_font_changed(
        &before,
        &storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT),
    );
    Ok(())
}

fn assert_preview_font_size(
    storybook: &super::super::StorybookWindow,
    expected: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(expected, storybook.typography.preview_font_size);
    assert_eq!(
        expected,
        storybook
            .scene
            .as_ref()
            .ok_or("scene missing")?
            .typography
            .preview_font_size
    );
    Ok(())
}

#[test]
fn storybook_window_code_copy_click_returns_host_copy_from_visible_button()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let copy_hit = MouseFixture::pointer_for_media_action(&scene, "copy-code")?;
    storybook.scene = Some(scene.clone());
    storybook.scroll_y = copy_hit.scroll_y;
    let canvas = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let code_background = theme_color(&scene, "code-background")?;
    let copy_point = (
        copy_hit.pointer.x.round() as usize,
        copy_hit.pointer.y.round() as usize,
    );
    assert!(
        non_color_count_in_radius(&canvas, code_background, copy_point.0, copy_point.1, 14) > 8,
        "code copy button must be visible on top of the code block"
    );

    assert_copy_command(&scene, &copy_hit)?;

    assert!(storybook.apply_canvas_click(copy_hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("host", storybook.last_command_label);
    Ok(())
}

fn assert_preview_font_changed(before: &crate::canvas::Canvas, after: &crate::canvas::Canvas) {
    assert!(
        pixel_diff_count_in_rect(
            before,
            after,
            SIDEBAR_WIDTH + 16,
            HEADER_HEIGHT + 16,
            WINDOW_WIDTH - SIDEBAR_WIDTH - 16,
            WINDOW_HEIGHT - HEADER_HEIGHT - 16,
        ) > 256
    );
}

fn assert_copy_command(
    scene: &PreviewScene,
    copy_hit: &crate::mouse::mouse_test_support::PointerHit,
) -> Result<(), Box<dyn std::error::Error>> {
    let command = StorybookMouse::command_for_click(
        scene,
        copy_hit.scroll_y,
        copy_hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing code copy command"))?;
    let ViewerCommand::Host(HostCommand::CopyText(copy_command)) = command else {
        return Err(std::io::Error::other("expected code copy host command").into());
    };
    assert_eq!(
        katana_document_viewer::CopyTextSource::Code,
        copy_command.source
    );
    assert_eq!(copy_command.target.source.raw.text, copy_command.text);
    assert!(!copy_command.text.trim().is_empty());
    Ok(())
}

#[test]
fn storybook_window_code_copy_hover_draws_interactive_preset_border()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let copy = MouseFixture::pointer_for_media_action(&scene, "copy-code")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = copy.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        copy.pointer.x,
        copy.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            copy.pointer.x,
            copy.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "code copy hover must change KUC interactive preset pixels"
    );
    Ok(())
}
