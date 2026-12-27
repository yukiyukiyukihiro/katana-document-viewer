use katana_document_viewer::ViewerTaskState;

pub(super) fn only_task_override(
    storybook: &super::super::StorybookWindow,
    expected: ViewerTaskState,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut overrides = storybook.task_state_overrides.iter();
    let Some((state_id, state)) = overrides.next() else {
        return Err("task override missing".into());
    };
    if overrides.next().is_some() {
        return Err("multiple task overrides".into());
    }
    assert_eq!(expected, *state);
    Ok(state_id.clone())
}
