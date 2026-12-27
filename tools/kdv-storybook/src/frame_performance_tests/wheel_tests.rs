use super::*;

const MAX_DIAGRAM_SCROLL: f32 = 1_800.0;

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_hovered_diagram_wheel_present_uses_kuc_presentation()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = loaded_diagram_window()?;
    let base_scroll = diagram_base_scroll(&storybook);
    let preview_area =
        crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    storybook.scroll_y_for_tests(base_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
    storybook.update_document_hover_for_canvas_point(
        preview_area.x.saturating_add(320) as f32,
        preview_area.y.saturating_add(260) as f32,
        FRAME_WIDTH,
        FRAME_HEIGHT,
    );

    storybook.render_wheel_scroll_presented_frame_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_pending_diagram_wheel_present_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = pending_diagram_window()?;
    let base_scroll = diagram_base_scroll(&storybook);
    storybook.scroll_y_for_tests(base_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    assert_pending_wheel_budget(&mut storybook)?;
    Ok(())
}

fn loaded_diagram_window() -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    Ok(storybook)
}

fn pending_diagram_window() -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample_diagrams.md".to_string(),
        path: fixture_path("katana/sample_diagrams.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    Ok(storybook)
}

fn diagram_base_scroll(storybook: &StorybookWindow) -> f32 {
    storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0)
        .min(MAX_DIAGRAM_SCROLL)
}

fn assert_pending_wheel_budget(
    storybook: &mut StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let mut frame_times = Vec::new();
    for _ in 0..WINDOW_SCROLL_FRAME_COUNT {
        let frame_started = Instant::now();
        storybook.render_pending_wheel_scroll_presented_frame_for_tests(
            -1.0,
            FRAME_WIDTH,
            FRAME_HEIGHT,
            2.0,
        )?;
        frame_times.push(frame_started.elapsed());
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive pending diagram wheel+present frames took {elapsed:?}, frames {frame_times:?}, budget {WINDOW_SCROLL_BUDGET:?}"
    );
    Ok(())
}
