use super::*;

type CachedTiming = (Duration, Duration, Duration, usize);

pub(super) fn cached_round_trip_measurement() -> Result<CachedTiming, Box<dyn std::error::Error>> {
    let mut storybook = cached_storybook();
    prime_cached_storybook(&mut storybook)?;
    let started = Instant::now();
    storybook.select_fixture_index_for_tests(0);
    let scene_started = Instant::now();
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let scene_elapsed = scene_started.elapsed();
    let render_started = Instant::now();
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    Ok((
        started.elapsed(),
        scene_elapsed,
        render_started.elapsed(),
        storybook.sidebar_frame_cache_misses_for_tests(),
    ))
}

fn cached_storybook() -> StorybookWindow {
    let fixtures = vec![
        StorybookFixture {
            label: "katana/sample.md".to_string(),
            path: fixture_path("katana/sample.md"),
        },
        StorybookFixture {
            label: "katana/sample_basic.md".to_string(),
            path: fixture_path("katana/sample_basic.md"),
        },
    ];
    StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog { fixtures },
        PreviewBuilder::default(),
    )
}

fn prime_cached_storybook(
    storybook: &mut StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    storybook.select_fixture_index_for_tests(1);
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let _ = storybook.render_canvas_for_tests(FRAME_WIDTH, FRAME_HEIGHT);
    Ok(())
}
