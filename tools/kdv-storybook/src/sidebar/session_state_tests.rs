use crate::catalog::StorybookFixture;
use crate::sidebar::{StorybookSidebar, StorybookSidebarRequest, StorybookSidebarScroll};
use crate::sidebar_settings_state::StorybookSettingsState;
use crate::sidebar_settings_task_change::StorybookTaskStateChangeInput;
use katana_document_viewer::{
    ArtifactId, ByteRange, KmmNodeId, LineColumn, LineColumnRange, RawSnippet, SourceSpan,
    ViewerInteractionConfig, ViewerRect, ViewerTarget, ViewerTaskState,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use std::path::PathBuf;

const SIDEBAR_TEST_WIDTH: usize = 300;
const SIDEBAR_TEST_HEIGHT: usize = 900;
const FIRST_CHANGE_LINE: usize = 7;
const SECOND_CHANGE_LINE: usize = 9;

#[test]
fn sidebar_state_shows_task_session_changes() {
    let fixtures = vec![fixture("direct/sample.md")];
    let mut settings_state = StorybookSettingsState::default();
    let target = target("ui-task-state:list:0", "- [ ] Pending task");
    settings_state.record_task_change(StorybookTaskStateChangeInput {
        document_id: "direct/sample.md",
        target: &target,
        previous_state: Some(ViewerTaskState::Empty),
        next_state: ViewerTaskState::Progress,
    });

    let tree = render_sidebar_with_state(&fixtures, &settings_state);

    assert_task_session_labels(tree.root());
}

fn assert_task_session_labels(root: &UiNode) {
    assert!(contains_label(root, "Task changes"));
    assert!(contains_input_value(root, "1"));
    assert!(contains_label(root, "Last task"));
    assert!(contains_input_value(
        root,
        "ui-task-state:list:0 7:3 [ ] -> [/]"
    ));
    assert!(contains_label(root, "Changed location"));
    assert!(contains_input_value(
        root,
        "direct/sample.md:7:3-7:21 bytes 0..18 artifact=ui-task-state:list:0 node=list-node"
    ));
    assert!(contains_label(root, "Changed target"));
    assert!(contains_input_value(
        root,
        "document=direct/sample.md artifact=ui-task-state:list:0 node=list-node"
    ));
    assert!(contains_label(root, "Changed span"));
    assert!(contains_input_value(root, "line 7:3-7:21 bytes 0..18"));
    assert!(contains_label(root, "Changed history"));
    assert!(contains_input_value(
        root,
        "#1 direct/sample.md:7:3-7:21 bytes 0..18 artifact=ui-task-state:list:0 node=list-node"
    ));
    assert!(contains_label(root, "Task source"));
    assert!(contains_input_value(
        root,
        "direct/sample.md list-node - [ ] Pending task"
    ));
}

fn render_sidebar_with_state(
    fixtures: &[StorybookFixture],
    settings_state: &StorybookSettingsState,
) -> katana_ui_core::render_model::UiTree {
    StorybookSidebar::render(StorybookSidebarRequest {
        fixtures,
        selected_index: 0,
        scene: None,
        dark: true,
        interaction: &ViewerInteractionConfig::default(),
        typography: Default::default(),
        file_tree_state: Default::default(),
        settings_state,
        width: SIDEBAR_TEST_WIDTH,
        height: SIDEBAR_TEST_HEIGHT,
        preview_width: SIDEBAR_TEST_WIDTH,
        preview_height: SIDEBAR_TEST_HEIGHT,
        scroll: StorybookSidebarScroll::default(),
    })
}

#[test]
fn sidebar_state_keeps_multiple_task_change_locations() {
    let fixtures = vec![fixture("direct/sample.md")];
    let tree = render_sidebar_with_state(&fixtures, &multiple_location_state());

    assert!(contains_label(tree.root(), "Changed history"));
    assert!(contains_input_value_parts(
        tree.root(),
        &[
            "#1 direct/sample.md:7:3-7:",
            "artifact=ui-task-state:list:0 node=first-node",
            "#2 direct/sample.md:9:3-9:",
            "artifact=ui-task-state:list:1 node=second-node",
        ],
    ));
}

fn multiple_location_state() -> StorybookSettingsState {
    let mut state = StorybookSettingsState::default();
    record_location_change(
        &mut state,
        "ui-task-state:list:0",
        "- [ ] Pending task",
        FIRST_CHANGE_LINE,
        "first-node",
        ViewerTaskState::Done,
    );
    record_location_change(
        &mut state,
        "ui-task-state:list:1",
        "- [-] Blocked task",
        SECOND_CHANGE_LINE,
        "second-node",
        ViewerTaskState::Blocked,
    );
    state
}

fn record_location_change(
    state: &mut StorybookSettingsState,
    artifact: &str,
    text: &str,
    line: usize,
    node: &str,
    next_state: ViewerTaskState,
) {
    let target = target_at(artifact, text, line, node);
    state.record_task_change(StorybookTaskStateChangeInput {
        document_id: "direct/sample.md",
        target: &target,
        previous_state: Some(ViewerTaskState::Empty),
        next_state,
    });
}

#[path = "session_state_tests/fixture_support_tests.rs"]
mod fixture_support;

use fixture_support::{
    contains_input_value, contains_input_value_parts, contains_label, fixture, target, target_at,
};
