use super::*;

const TEST_WIDTH: usize = 1000;
const TEST_HEIGHT: usize = 900;

#[test]
fn preview_scroll_does_not_start_new_asset_job_for_completed_loaded_scene()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(TEST_WIDTH, TEST_HEIGHT);
    storybook.update_scene(TEST_WIDTH, TEST_HEIGHT)?;
    let key = asset_key_for_scroll(&storybook, 0.0);
    let scene = storybook.scene.clone().ok_or("scene missing")?;
    storybook.loaded_asset_job_keys.push(key.clone());
    storybook
        .loaded_asset_scenes
        .push(StorybookLoadedAssetScene {
            key,
            scope_key: scene.asset_request_key.clone(),
            scene,
        });
    storybook.asset_job = None;

    assert!(storybook.apply_preview_scroll(-1.0, TEST_HEIGHT));
    storybook.start_asset_job_for_current_viewport(TEST_WIDTH, TEST_HEIGHT);

    assert!(storybook.asset_job.is_none());
    Ok(())
}

#[test]
fn preview_scroll_keeps_pending_asset_job_identity() -> Result<(), Box<dyn std::error::Error>> {
    let (mut storybook, pending_key) = pending_diagram_storybook()?;

    storybook.scroll_y = 1200.0;
    storybook.start_asset_job_for_current_viewport(TEST_WIDTH, TEST_HEIGHT);

    let scrolled_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing after scroll")?
        .key()
        .clone();

    assert_eq!(pending_key, scrolled_key);
    assert_eq!(
        asset_key_for_fixture_scroll(
            &storybook,
            "katana/drawio/basic/03-basic-flow.drawio",
            1200.0
        ),
        scrolled_key
    );
    Ok(())
}

fn pending_diagram_storybook() -> Result<
    (
        StorybookWindow,
        crate::window_asset_job::StorybookAssetJobKey,
    ),
    Box<dyn std::error::Error>,
> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(TEST_WIDTH, TEST_HEIGHT);
    storybook.update_scene(TEST_WIDTH, TEST_HEIGHT)?;
    let key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();
    Ok((storybook, key))
}

#[test]
fn interaction_setting_toggles_keep_pending_asset_job() -> Result<(), Box<dyn std::error::Error>> {
    for case in [
        InteractionSettingCase::new(StorybookSettingsField::Hover, false),
        InteractionSettingCase::new(StorybookSettingsField::Selection, true),
        InteractionSettingCase::new(StorybookSettingsField::ImageControls, true),
        InteractionSettingCase::new(StorybookSettingsField::DiagramControls, true),
        InteractionSettingCase::new(StorybookSettingsField::CodeControls, true),
    ] {
        assert_pending_setting_case(case)?;
    }
    Ok(())
}

fn assert_pending_setting_case(
    case: InteractionSettingCase,
) -> Result<(), Box<dyn std::error::Error>> {
    let (mut storybook, pending_key) = pending_diagram_storybook()?;
    assert!(storybook.apply_settings_field(case.field, TEST_WIDTH, TEST_HEIGHT)?);
    let preserved_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job must stay pending after interaction setting toggle")?
        .key()
        .clone();
    assert_eq!(pending_key, preserved_key, "{:?}", case.field);
    if case.rebuilds_scene {
        assert!(
            storybook.scene.is_none(),
            "setting toggle must rebuild the scene"
        );
    }
    Ok(())
}

#[test]
fn click_only_text_selection_does_not_poison_scroll_redraw_path()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(TEST_WIDTH, TEST_HEIGHT);
    storybook.update_scene(TEST_WIDTH, TEST_HEIGHT)?;

    assert!(storybook.apply_text_selection_drag_for_smoke((640.0, 240.0), (640.0, 240.0)));

    assert_eq!(
        (None, None),
        storybook.text_selection_for_tests(),
        "plain clicks must not leave an empty selection that disables cached scroll redraw"
    );
    Ok(())
}
