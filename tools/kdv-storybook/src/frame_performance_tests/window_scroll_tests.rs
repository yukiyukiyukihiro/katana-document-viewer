use super::*;

const WINDOW_SCROLL_STEP: f32 = 48.0;

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_deep_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("katana/sample.md"),
    };
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(10_000.0);
    storybook.scroll_y_for_tests(base_scroll);
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    assert_cached_scroll_budget(&mut storybook, base_scroll)?;
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_diagram_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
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
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(1_800.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    assert_canvas_scroll_budget(&mut storybook, base_scroll, "interactive diagram")?;
    Ok(())
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_scroll_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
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
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    let base_scroll = max_scroll.min(1_800.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    assert_canvas_scroll_budget(&mut storybook, base_scroll, "interactive loaded diagram")?;
    Ok(())
}

fn assert_cached_scroll_budget(
    storybook: &mut StorybookWindow,
    base_scroll: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let mut frame_times = Vec::new();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * WINDOW_SCROLL_STEP));
        let frame_started = Instant::now();
        storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;
        frame_times.push(frame_started.elapsed());
    }
    assert_scroll_elapsed(started.elapsed(), frame_times, "interactive window")
}

fn assert_canvas_scroll_budget(
    storybook: &mut StorybookWindow,
    base_scroll: f32,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let mut frame_times = Vec::new();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * WINDOW_SCROLL_STEP));
        let frame_started = Instant::now();
        let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
        frame_times.push(frame_started.elapsed());
    }
    assert_scroll_elapsed(started.elapsed(), frame_times, label)
}

fn assert_scroll_elapsed(
    elapsed: std::time::Duration,
    frame_times: Vec<std::time::Duration>,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if elapsed > WINDOW_SCROLL_BUDGET {
        return Err(format!(
            "{WINDOW_SCROLL_FRAME_COUNT} {label} scroll frames took {elapsed:?}, frames {frame_times:?}, budget {WINDOW_SCROLL_BUDGET:?}"
        )
        .into());
    }
    Ok(())
}
