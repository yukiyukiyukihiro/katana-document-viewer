use crate::test_assert::KucTestExpect;
use katana_ui_core::render_model::{UI_TASK_SET_STATE_ACTION_ID, UiHostActionPayload, UiNode};

pub(super) fn assert_task_done_action(ui_node: &UiNode) {
    let action = ui_node.children()[0].children()[0]
        .props()
        .context_menu
        .items
        .iter()
        .find(|item| item.label == "完了")
        .kuc_expect("done context menu item")
        .host_action
        .as_ref()
        .kuc_expect("context menu item must carry typed action");
    assert_eq!(UI_TASK_SET_STATE_ACTION_ID, action.action_id);
    assert!(action.payload.is_empty());
    let UiHostActionPayload::TaskControlState(payload) = &action.typed_payload else {
        assert!(
            matches!(
                action.typed_payload,
                UiHostActionPayload::TaskControlState(_)
            ),
            "expected typed task state payload: {:?}",
            action.typed_payload
        );
        return;
    };
    assert_eq!("list", payload.node_id);
    assert_eq!(0, payload.row_index);
    assert_eq!("ui-task-state:list:0", payload.state_id);
    assert_eq!("[x]", payload.marker);
}
