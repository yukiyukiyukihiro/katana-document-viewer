use super::*;

const TEST_WIDTH: usize = 1000;
const TEST_HEIGHT: usize = 900;
const ASSET_TIMEOUT_SECS: u64 = 10;
const HOVER_X: f32 = 24.0;
const HOVER_Y: f32 = 120.0;
const EXPIRED_AGE_MS: u64 = 20;

#[test]
fn asset_job_result_updates_scene_and_clears_pending_count()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = pending_asset_storybook()?;
    assert!(storybook.asset_job.is_some());
    assert!(
        storybook
            .scene
            .as_ref()
            .is_some_and(|scene| scene.asset_request_count > 0)
    );

    wait_for_asset_completion(&mut storybook)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(0, scene.asset_request_count);
    assert!(scene.loaded_asset_count > 0);
    assert!(scene.image_surface_count > 0);
    let stats = storybook.preview.builder_cache_stats()?;
    assert!(stats.parsed_hits >= 1);
    assert_eq!(1, stats.parsed_misses);
    Ok(())
}

fn pending_asset_storybook() -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(TEST_WIDTH, TEST_HEIGHT);
    storybook.update_scene(TEST_WIDTH, TEST_HEIGHT)?;
    Ok(storybook)
}

fn wait_for_asset_completion(
    storybook: &mut StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    let deadline = Instant::now() + Duration::from_secs(ASSET_TIMEOUT_SECS);
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            return Ok(());
        }
        std::thread::yield_now();
    }
    Err("asset job did not complete before deadline".into())
}

#[test]
fn asset_job_result_invalidates_scene_dependent_render_caches()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = pending_asset_storybook()?;
    let pending_scene = storybook.scene.as_ref().ok_or("scene missing")?.clone();
    seed_pending_caches(&mut storybook, &pending_scene);

    assert!(storybook.frame_cache.is_some());
    assert!(storybook.document_interaction_surface_cache.is_some());
    assert!(storybook.sidebar_interaction_cache.is_some());
    assert!(storybook.sidebar_interaction_surface_cache.is_some());
    assert!(!storybook.sidebar_frame_cache.is_empty());

    wait_for_asset_completion(&mut storybook)?;
    assert!(storybook.frame_cache.is_none());
    assert!(storybook.document_interaction_surface_cache.is_none());
    assert!(storybook.sidebar_interaction_cache.is_none());
    assert!(storybook.sidebar_interaction_surface_cache.is_none());
    assert!(storybook.sidebar_frame_cache.is_empty());
    Ok(())
}

fn seed_pending_caches(storybook: &mut StorybookWindow, scene: &crate::preview::PreviewScene) {
    let _ = storybook.render_canvas(TEST_WIDTH, TEST_HEIGHT);
    storybook.frame_cache = Some(StorybookFrameCache::new(Canvas::new_scaled(
        TEST_WIDTH,
        TEST_HEIGHT,
        2.0,
        0,
    )));
    storybook.document_interaction_surface_cache =
        Some(StorybookDocumentInteractionSurfaceCache::new(
            TEST_WIDTH,
            TEST_HEIGHT,
            storybook.scroll_y,
            scene,
            Arc::new(Vec::new()),
            Vec::new(),
        ));
    storybook.update_sidebar_hover(Some((HOVER_X, HOVER_Y)), TEST_WIDTH, TEST_HEIGHT);
}

#[test]
fn asset_job_timeout_closes_pending_scene_without_window_error()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let pending_scene = storybook.scene.clone().ok_or("pending scene missing")?;
    let pending_count = pending_scene.asset_request_count;
    let key = expire_asset_job(&mut storybook, pending_scene.asset_request_key.clone());

    assert!(storybook.apply_asset_job()?);

    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert!(storybook.asset_job.is_none());
    assert_eq!(0, scene.asset_request_count);
    assert!(scene.failed_asset_count >= pending_count.max(1));
    assert!(
        storybook
            .loaded_asset_scenes
            .iter()
            .any(|loaded| loaded.key == key)
    );
    Ok(())
}

fn expire_asset_job(
    storybook: &mut StorybookWindow,
    scope_key: String,
) -> crate::window_asset_job::StorybookAssetJobKey {
    let key = asset_key_for_fixture_scroll(
        storybook,
        "katana/drawio/basic/03-basic-flow.drawio",
        storybook.scroll_y,
    );
    let (_sender, receiver) = std::sync::mpsc::channel();
    storybook.asset_job = Some(StorybookAssetJob::from_receiver_for_test(
        key.clone(),
        scope_key,
        receiver,
        Instant::now() - Duration::from_millis(EXPIRED_AGE_MS),
        Duration::from_millis(1),
    ));
    key
}
