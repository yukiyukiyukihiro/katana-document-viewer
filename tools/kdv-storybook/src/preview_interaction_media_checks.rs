use super::{CommandFixture, ViewerCommandFactory, ViewerInteractionConfig};
pub(super) fn assert_image_actions() -> Result<(), Box<dyn std::error::Error>> {
    let scene = CommandFixture::build_scene(
        "direct/kdv-icon.png",
        ViewerInteractionConfig {
            image_controls_enabled: true,
            ..ViewerInteractionConfig::default()
        },
    )?;
    let actions = CommandFixture::collect_image_actions(scene.tree.root());
    for expected in ["fit", "open", "copy", "reveal-in-os", "zoom-in", "zoom-out"] {
        assert!(actions.iter().any(|value| value == expected), "{expected}");
    }
    for action in actions {
        assert!(
            ViewerCommandFactory::image_control_from_action(CommandFixture::target(), &action)
                .is_some()
        );
    }
    Ok(())
}

pub(super) fn assert_diagram_actions() -> Result<(), Box<dyn std::error::Error>> {
    let scene = CommandFixture::build_scene(
        "katana/sample_diagrams.md",
        ViewerInteractionConfig {
            diagram_controls_enabled: true,
            ..ViewerInteractionConfig::default()
        },
    )?;
    let actions = CommandFixture::collect_diagram_actions(scene.tree.root());
    for expected in diagram_action_values() {
        assert!(actions.iter().any(|value| value == expected), "{expected}");
    }
    assert!(
        actions
            .iter()
            .all(|action| diagram_action_values().contains(&action.as_str())),
        "KDV host must only receive diagram host controls; pan/zoom/reset stay inside KUC: {actions:?}"
    );
    for action in actions {
        assert!(
            ViewerCommandFactory::diagram_control_from_action(
                CommandFixture::target(),
                &action,
                false
            )
            .is_some()
        );
    }
    Ok(())
}

pub(super) fn assert_code_actions() -> Result<(), Box<dyn std::error::Error>> {
    let scene =
        CommandFixture::build_scene("katana/sample_basic.md", ViewerInteractionConfig::default())?;
    let actions = CommandFixture::collect_code_actions(scene.tree.root());

    assert!(actions.iter().any(|value| value == "copy-code"));
    for action in actions {
        assert!(
            ViewerCommandFactory::code_control_from_action(CommandFixture::target(), &action)
                .is_some()
        );
    }
    Ok(())
}

fn diagram_action_values() -> [&'static str; 1] {
    ["fullscreen"]
}
