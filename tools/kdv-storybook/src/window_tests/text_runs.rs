use super::*;

const REQUIRED_SHELL_LABELS: &[&str] = &[
    "Files",
    "katana",
    "markdown",
    "sample_basic.md",
    "KDV settings",
    "Display",
    "Dark",
    "Theme",
    "Mode",
    "Preview font",
    "Viewport",
    "Interaction",
    "Hover highlight",
    "Selection",
    "Image controls",
    "Diagram controls",
    "Code controls",
    "State",
    "Slide",
    "Scene font",
    "Nodes",
    "Loaded assets",
    "Failed assets",
    "katana/sample_basic.md",
    "dark document",
    "KatanA Rendering",
    "Heading Levels",
    "Text Decoration",
    "command=none",
];

#[test]
fn storybook_window_full_selection_copy_covers_visible_shell_text()
-> Result<(), Box<dyn std::error::Error>> {
    let width = 1000;
    let height = 900;
    let mut storybook = sample_storybook(width, height)?;
    storybook.set_text_selection_for_tests((0, 0), (width, height));

    let payload = storybook
        .selected_text_payload_for_tests(width, height)
        .ok_or("selection payload missing")?;
    assert_visible_shell_labels(&payload);
    Ok(())
}

fn assert_visible_shell_labels(payload: &str) {
    let missing = REQUIRED_SHELL_LABELS
        .iter()
        .filter(|value| !payload.contains(**value))
        .copied()
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "selection payload missed labels {missing:?}: {payload}"
    );
}

#[test]
fn storybook_window_viewer_text_runs_are_individually_selectable_and_copyable()
-> Result<(), Box<dyn std::error::Error>> {
    let width = 1000;
    let height = 900;
    let mut storybook = sample_storybook(width, height)?;
    let canvas = storybook.render_canvas(width, height);
    let area = StorybookPreviewArea::for_window(width, height, storybook.scroll_y);
    assert_text_runs_copyable(&canvas, area);
    Ok(())
}

fn sample_storybook(
    width: usize,
    height: usize,
) -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    Ok(storybook)
}

fn assert_text_runs_copyable(canvas: &crate::canvas::Canvas, area: StorybookPreviewArea) {
    let required = ["KatanA Rendering", "Heading Levels", "Text Decoration"];
    let missing = required
        .iter()
        .filter(|needle| {
            !canvas
                .text_runs()
                .iter()
                .filter(|run| run.x() >= area.x && run.y() >= area.y)
                .filter(|run| run.text().contains(**needle))
                .any(|run| {
                    canvas
                        .copy_text_in_selection(
                            Some((run.x(), run.y())),
                            Some((run.right(), run.bottom())),
                        )
                        .is_some_and(|payload| payload.contains(run.text()))
                })
        })
        .copied()
        .collect::<Vec<_>>();
    assert!(missing.is_empty(), "viewer text runs missing: {missing:?}");
}

#[test]
fn storybook_window_visible_text_runs_are_individually_selectable_and_copyable()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    let width = 1000;
    let height = 900;
    storybook.update_frame_size(width, height);
    storybook.update_scene(width, height)?;
    let canvas = storybook.render_canvas(width, height);
    let missing = canvas
        .text_runs()
        .iter()
        .filter(|run| run.x() < width && run.y() < height)
        .filter(|run| {
            canvas
                .copy_text_in_selection(Some((run.x(), run.y())), Some((run.right(), run.bottom())))
                .is_none_or(|payload| !payload.contains(run.text()))
        })
        .map(|run| run.text().to_string())
        .collect::<Vec<_>>();

    assert!(
        missing.is_empty(),
        "every visible text run must be selectable and copyable by its rendered bounds: {missing:?}"
    );
    Ok(())
}
