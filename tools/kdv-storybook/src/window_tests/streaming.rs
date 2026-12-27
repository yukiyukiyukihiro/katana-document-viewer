use super::*;

const STREAM_WIDTH: usize = 1280;
const STREAM_HEIGHT: usize = 720;
const STREAM_TIMEOUT_SECS: u64 = 10;
const TEST_WIDTH: usize = 1000;
const TEST_HEIGHT: usize = 900;

#[test]
fn asset_job_streams_partial_scene_before_completion() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = streaming_storybook()?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;

    assert!(scene.asset_request_count >= 2);
    assert!(node_role_count(scene.tree.root(), "media-pending") >= 2);

    let (saw_partial, saw_complete) = observe_streamed_assets(&mut storybook)?;
    assert!(
        saw_partial,
        "asset job did not stream an intermediate scene"
    );
    assert!(saw_complete, "asset job did not complete before deadline");
    Ok(())
}

fn streaming_storybook() -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let fixture = temp_markdown_fixture(
        "tmp/streaming-diagrams.md",
        "\
```mermaid
graph TD
  A --> B
```

```mermaid
graph TD
  C --> D
```",
    )?;
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(STREAM_WIDTH, STREAM_HEIGHT);
    storybook.update_scene(STREAM_WIDTH, STREAM_HEIGHT)?;
    Ok(storybook)
}

fn observe_streamed_assets(
    storybook: &mut StorybookWindow,
) -> Result<(bool, bool), Box<dyn std::error::Error>> {
    let deadline = Instant::now() + Duration::from_secs(STREAM_TIMEOUT_SECS);
    let mut saw_partial = false;
    let mut saw_complete = false;
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            let scene = storybook.scene.as_ref().ok_or("scene missing")?;
            if storybook.asset_job.is_some() {
                saw_partial = true;
                assert!(scene.loaded_asset_count + scene.failed_asset_count >= 1);
                assert!(scene.asset_request_count >= 1);
            } else {
                saw_complete = true;
                assert_eq!(0, scene.asset_request_count);
                break;
            }
        }
        std::thread::yield_now();
    }
    Ok((saw_partial, saw_complete))
}

#[test]
fn active_asset_job_key_survives_scroll_change() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = pending_stream_storybook("katana/drawio/basic/03-basic-flow.drawio")?;
    let stale_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();

    storybook.scroll_y = 1200.0;
    let current_key = asset_key_for_fixture_scroll(
        &storybook,
        "katana/drawio/basic/03-basic-flow.drawio",
        storybook.scroll_y,
    );
    assert_eq!(stale_key, current_key);

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let _changed = storybook.apply_asset_job()?;
        if let Some(job) = storybook.asset_job.as_ref() {
            assert_eq!(&current_key, job.key());
        } else {
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("asset job did not complete after scroll changed".into())
}

fn pending_stream_storybook(fixture: &str) -> Result<StorybookWindow, Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with(fixture),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(TEST_WIDTH, TEST_HEIGHT);
    storybook.update_scene(TEST_WIDTH, TEST_HEIGHT)?;
    Ok(storybook)
}

#[test]
fn interaction_setting_toggles_preserve_pending_asset_job() -> Result<(), Box<dyn std::error::Error>>
{
    for field in [
        StorybookSettingsField::Hover,
        StorybookSettingsField::Selection,
        StorybookSettingsField::ImageControls,
        StorybookSettingsField::DiagramControls,
        StorybookSettingsField::CodeControls,
    ] {
        assert_pending_stream_setting(field)?;
    }
    Ok(())
}

fn assert_pending_stream_setting(
    field: StorybookSettingsField,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = pending_stream_storybook("katana/sample_diagrams.md")?;
    let before_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();
    assert!(storybook.apply_settings_field(field, TEST_WIDTH, TEST_HEIGHT)?);
    let after_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job dropped")?
        .key()
        .clone();
    assert_eq!(
        before_key, after_key,
        "setting toggle must keep asset job: {field:?}"
    );
    Ok(())
}
