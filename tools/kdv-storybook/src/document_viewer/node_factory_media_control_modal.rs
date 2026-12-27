use super::super::media_control_tests_support::assert_absolute_overlay;
use katana_ui_core::render_model::{UiDimension, UiNode};

const CONTROL_OVERLAY_OFFSET: u16 = 20;

pub(super) fn assert_close_modal_control(top_controls: &UiNode, close: &UiNode) {
    assert_absolute_overlay(
        top_controls,
        CONTROL_OVERLAY_OFFSET,
        CONTROL_OVERLAY_OFFSET,
        0,
        0,
    );
    assert_eq!("fullscreen", close.props().interaction.value);
    assert_eq!(UiDimension::Px(32), close.props().common.width);
    assert_eq!(UiDimension::Px(32), close.props().common.height);
    assert_eq!("surface.close-modal", close.props().icon.role);
    assert_eq!("katana.ui.close_modal", close.props().icon.path_summary);
    assert!(close.props().icon.svg_source.contains(r#"x1="3" y1="3""#));
}
