use super::*;

const SCROLL_STEP: f32 = 48.0;
const HOVER_X_START: usize = 260;
const HOVER_X_STEP: usize = 8;
const HOVER_Y_START: usize = 220;
const HOVER_Y_STEP: usize = 4;
const HOVER_BASE_SCROLL: f32 = 1_800.0;
const HOVER_POINT_X: usize = 320;
const HOVER_POINT_Y: usize = 260;
type ScrollHoverSetup = (StorybookWindow, f32, f32, f32);

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_scroll_hover_frames_stay_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut storybook, base_scroll, hover_x, hover_y) = scroll_hover_setup()?;
    let (frame_times, hover_clear_times, render_times, elapsed) =
        collect_scroll_hover_frames(&mut storybook, base_scroll, hover_x, hover_y);
    assert!(
        elapsed <= WINDOW_SCROLL_HOVER_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive loaded diagram scroll+hover frames took {elapsed:?}, frames {frame_times:?}, hover_clear {hover_clear_times:?}, render {render_times:?}, budget {WINDOW_SCROLL_HOVER_BUDGET:?}"
    );
    Ok(())
}

fn scroll_hover_setup() -> Result<ScrollHoverSetup, Box<dyn std::error::Error>> {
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
    let base_scroll = max_scroll.min(HOVER_BASE_SCROLL);
    let hover_x = crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0)
        .x
        .saturating_add(HOVER_POINT_X) as f32;
    let hover_y = crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0)
        .y
        .saturating_add(HOVER_POINT_Y) as f32;
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    Ok((storybook, base_scroll, hover_x, hover_y))
}

fn collect_scroll_hover_frames(
    storybook: &mut StorybookWindow,
    base_scroll: f32,
    hover_x: f32,
    hover_y: f32,
) -> (Vec<Duration>, Vec<Duration>, Vec<Duration>, Duration) {
    let mut frame_times = Vec::new();
    let mut hover_clear_times = Vec::new();
    let mut render_times = Vec::new();
    storybook.update_document_hover_for_canvas_point(hover_x, hover_y, FRAME_WIDTH, FRAME_HEIGHT);
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        storybook.scroll_y_for_tests(base_scroll + (index as f32 * SCROLL_STEP));
        let frame_started = Instant::now();
        let hover_clear_started = Instant::now();
        storybook.clear_document_hover_state();
        hover_clear_times.push(hover_clear_started.elapsed());
        let render_started = Instant::now();
        let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
        render_times.push(render_started.elapsed());
        frame_times.push(frame_started.elapsed());
    }
    (
        frame_times,
        hover_clear_times,
        render_times,
        started.elapsed(),
    )
}

#[test]
#[ignore = "release-only performance gate"]
fn interactive_window_loaded_diagram_hover_resolution_stays_inside_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut storybook, preview_area) = hover_resolution_setup()?;
    let (hover_times, elapsed) = collect_hover_resolutions(&mut storybook, preview_area);
    assert!(
        elapsed <= WINDOW_HOVER_RESOLUTION_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive loaded diagram hover resolutions took {elapsed:?}, hover {hover_times:?}, budget {WINDOW_HOVER_RESOLUTION_BUDGET:?}"
    );
    Ok(())
}

fn hover_resolution_setup()
-> Result<(StorybookWindow, crate::layout::StorybookPreviewArea), Box<dyn std::error::Error>> {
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
    let base_scroll = max_scroll.min(HOVER_BASE_SCROLL);
    let preview_area =
        crate::layout::StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, 0.0);
    storybook.scroll_y_for_tests(base_scroll);
    let _canvas = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);

    Ok((storybook, preview_area))
}

fn collect_hover_resolutions(
    storybook: &mut StorybookWindow,
    preview_area: crate::layout::StorybookPreviewArea,
) -> (Vec<Duration>, Duration) {
    let mut hover_times = Vec::new();
    let started = Instant::now();
    for index in 0..WINDOW_SCROLL_FRAME_COUNT {
        let hover_started = Instant::now();
        storybook.update_document_hover_for_canvas_point(
            preview_area
                .x
                .saturating_add(HOVER_X_START + index * HOVER_X_STEP) as f32,
            preview_area
                .y
                .saturating_add(HOVER_Y_START + index * HOVER_Y_STEP) as f32,
            FRAME_WIDTH,
            FRAME_HEIGHT,
        );
        hover_times.push(hover_started.elapsed());
    }
    (hover_times, started.elapsed())
}
