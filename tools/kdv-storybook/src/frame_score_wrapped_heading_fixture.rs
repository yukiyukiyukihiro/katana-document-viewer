use super::{
    PREVIEW_FONT_SIZE, PreviewBuilder, StorybookFixture, UiNode, ViewerTypographyConfig,
    ViewerViewport, score_visual_interaction,
};
const WRAP_VIEWPORT_WIDTH: f32 = 240.0;
const WRAP_VIEWPORT_HEIGHT: f32 = 600.0;

fn build_wrapped_heading_scene(
    dir: &tempfile::TempDir,
    filename: &str,
    heading: &str,
    with_table: bool,
) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
    let path = dir.path().join(filename);
    let contents = if with_table {
        format!(
            "## {heading}\n\n| Name |\n| --- |\n| Value |\n\n```mermaid\ngraph TD\nA --> B\n```\n"
        )
    } else {
        format!("## {heading}\n\nParagraph.\n")
    };
    std::fs::write(&path, contents)?;
    let fixture = StorybookFixture {
        label: filename.to_owned(),
        path,
    };
    PreviewBuilder::default().build_with_typography_and_interaction(
        &fixture,
        ViewerViewport {
            width: WRAP_VIEWPORT_WIDTH,
            height: WRAP_VIEWPORT_HEIGHT,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: PREVIEW_FONT_SIZE,
        },
        score_visual_interaction(),
    )
}

fn find_scroll(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == katana_ui_core::render_model::UiNodeKind::ScrollArea {
        return Some(node);
    }
    node.children().iter().find_map(find_scroll)
}

fn assert_wrapped_table_scene(
    scene: &crate::preview::PreviewScene,
    heading_rect: (f32, f32),
) -> Result<(), Box<dyn std::error::Error>> {
    let table = scene
        .targets
        .iter()
        .find(|item| item.source.raw.text.contains("| Name |"))
        .ok_or("table target missing")?;
    let diagram = scene
        .targets
        .iter()
        .find(|item| item.source.raw.text.contains("graph TD"))
        .ok_or("diagram target missing")?;
    assert!(
        table.rect.y >= heading_rect.0 + heading_rect.1,
        "table must follow all wrapped heading lines"
    );
    assert!(
        diagram.rect.y >= table.rect.y + table.rect.height,
        "diagram must follow the table after heading height correction"
    );
    assert!(
        scene.scroll_redraw_sensitive_rects.contains(&table.rect),
        "scroll redraw sensitivity must use the rendered table position"
    );
    let scroll = find_scroll(scene.tree.root()).ok_or("scroll area missing")?;
    assert!(
        scroll.props().scroll_area.content_height as f32 >= table.rect.y + table.rect.height,
        "scroll extent must include the final table"
    );
    Ok(())
}

pub(super) fn measure_wrapped_heading(
    dir: &tempfile::TempDir,
    filename: &str,
    heading: &str,
    with_table: bool,
) -> Result<f32, Box<dyn std::error::Error>> {
    let scene = build_wrapped_heading_scene(dir, filename, heading, with_table)?;
    let target = scene
        .targets
        .iter()
        .find(|target| target.source.raw.text.contains(heading))
        .ok_or("heading target missing")?;
    if with_table {
        assert_wrapped_table_scene(&scene, (target.rect.y, target.rect.height))?;
    } else {
        let paragraph = scene
            .targets
            .iter()
            .find(|item| item.source.raw.text.contains("Paragraph."))
            .ok_or("paragraph target missing")?;
        assert!(
            paragraph.rect.y >= target.rect.y + target.rect.height,
            "paragraph must follow all wrapped heading lines"
        );
    }
    Ok(target.rect.height)
}
