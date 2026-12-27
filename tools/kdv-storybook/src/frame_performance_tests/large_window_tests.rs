use super::*;

const SCROLL_LIMIT: f32 = 1_800.0;

struct LargeWindowTimings {
    frame_times: Vec<Duration>,
    render_times: Vec<Duration>,
    present_times: Vec<Duration>,
    apply_times: Vec<Duration>,
    ensure_times: Vec<Duration>,
    redraw_times: Vec<Duration>,
    update_times: Vec<Duration>,
    asset_times: Vec<Duration>,
    full_preview_redraw_fallback_count: usize,
}

impl LargeWindowTimings {
    fn new() -> Self {
        Self {
            frame_times: Vec::new(),
            render_times: Vec::new(),
            present_times: Vec::new(),
            apply_times: Vec::new(),
            ensure_times: Vec::new(),
            redraw_times: Vec::new(),
            update_times: Vec::new(),
            asset_times: Vec::new(),
            full_preview_redraw_fallback_count: 0,
        }
    }

    fn record(
        &mut self,
        storybook: &mut StorybookWindow,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let frame_started = Instant::now();
        let render_started = Instant::now();
        let phases = storybook.render_wheel_scroll_cached_frame_phase_times_for_tests(
            -1.0,
            LARGE_FRAME_WIDTH,
            LARGE_FRAME_HEIGHT,
            2.0,
        )?;
        self.full_preview_redraw_fallback_count += usize::from(phases.full_preview_redraw_fallback);
        self.apply_times.push(phases.apply);
        self.ensure_times.push(phases.ensure_presented);
        self.redraw_times.push(phases.redraw_band);
        self.update_times.push(phases.update_presented);
        self.asset_times.push(phases.asset_defer);
        self.render_times.push(render_started.elapsed());
        let present_started = Instant::now();
        let presented =
            storybook.present_cached_frame_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
        if presented.pixels().is_empty() {
            return Err("presented large wheel scroll frame is empty".into());
        }
        self.present_times.push(present_started.elapsed());
        self.frame_times.push(frame_started.elapsed());
        Ok(())
    }
}

pub(super) fn large_window_loaded_diagram_wheel_performance_sample()
-> Result<ScrollPerformanceSample, Box<dyn std::error::Error>> {
    let (fixture_label, mut storybook) = prepare_large_window_storybook()?;
    let phases = collect_large_window_frames(&mut storybook)?;
    Ok(ScrollPerformanceSample {
        fixture_label,
        ..phases
    })
}

fn prepare_large_window_storybook() -> Result<(String, StorybookWindow), Box<dyn std::error::Error>>
{
    let fixture = StorybookFixture {
        label: SCROLL_PERFORMANCE_DIAGRAM_FIXTURE.to_string(),
        path: fixture_path(SCROLL_PERFORMANCE_DIAGRAM_FIXTURE),
    };
    let fixture_label = fixture.label.clone();
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_scene_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(LARGE_FRAME_WIDTH, LARGE_FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    storybook.scroll_y_for_tests(max_scroll.min(SCROLL_LIMIT));
    storybook.render_cached_scroll_canvas_scaled_for_tests(
        LARGE_FRAME_WIDTH,
        LARGE_FRAME_HEIGHT,
        2.0,
    )?;
    Ok((fixture_label, storybook))
}

fn collect_large_window_frames(
    storybook: &mut StorybookWindow,
) -> Result<ScrollPerformanceSample, Box<dyn std::error::Error>> {
    let mut timings = LargeWindowTimings::new();
    let started = Instant::now();
    for _ in 0..WINDOW_SCROLL_FRAME_COUNT {
        timings.record(storybook)?;
    }
    let elapsed = started.elapsed();

    Ok(ScrollPerformanceSample {
        fixture_label: String::new(),
        elapsed,
        frame_times: timings.frame_times,
        render_times: timings.render_times,
        present_times: timings.present_times,
        apply_times: timings.apply_times,
        ensure_times: timings.ensure_times,
        redraw_times: timings.redraw_times,
        update_times: timings.update_times,
        asset_times: timings.asset_times,
        full_preview_redraw_fallback_count: timings.full_preview_redraw_fallback_count,
    })
}

pub(super) fn assert_large_window_loaded_diagram_scroll_performance(
    sample: &ScrollPerformanceSample,
) {
    assert!(
        sample.elapsed <= WINDOW_SCROLL_BUDGET,
        "{WINDOW_SCROLL_FRAME_COUNT} interactive large window loaded diagram wheel+present frames took {:?}, frames {:?}, render {:?}, apply {:?}, ensure {:?}, redraw {:?}, update {:?}, asset {:?}, present {:?}, full redraw fallbacks {}, budget {WINDOW_SCROLL_BUDGET:?}",
        sample.elapsed,
        sample.frame_times,
        sample.render_times,
        sample.apply_times,
        sample.ensure_times,
        sample.redraw_times,
        sample.update_times,
        sample.asset_times,
        sample.present_times,
        sample.full_preview_redraw_fallback_count,
    );
    assert_eq!(
        SCROLL_PERFORMANCE_MAX_FULL_REDRAW_FALLBACKS, sample.full_preview_redraw_fallback_count,
        "large loaded diagram wheel scroll must keep the presented-band path and avoid full preview redraw fallback"
    );
}
