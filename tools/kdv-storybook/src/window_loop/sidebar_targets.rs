use super::{
    FileTreeAction, SidebarHit, SidebarHitRequest, SidebarInteractionSurface, StorybookError,
    StorybookSettingsField, StorybookWindow,
};

pub(super) struct SidebarFileTarget {
    pub(super) file_id: String,
    pub(super) point: (f32, f32),
}
impl SidebarFileTarget {
    pub(super) fn verify_selection(&self, selected: &str) -> Result<(), StorybookError> {
        if selected != self.file_id {
            return Err(format!(
                "window sidebar screenshot smoke file click selected `{selected}`, expected `{}`",
                self.file_id
            )
            .into());
        }
        Ok(())
    }
}
#[test]
fn sidebar_click_rejects_dispatch_to_a_different_fixture() -> Result<(), StorybookError> {
    let target = SidebarFileTarget {
        file_id: "sample_basic.md".into(),
        point: (0.0, 0.0),
    };
    let error = target
        .verify_selection("sample.md")
        .err()
        .ok_or("wrong document was accepted")?;
    let detail = error.to_string();
    assert!(detail.contains("sample.md") && detail.contains("sample_basic.md"));
    target.verify_selection("sample_basic.md")
}

impl StorybookWindow {
    pub(super) fn dispatch_sidebar_file_for_smoke(
        &mut self,
        target: &SidebarFileTarget,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let (x, y) = target.point;
        let file_id = &target.file_id;
        let pointer = super::StorybookPointer::new(x, y, super::StorybookMouseButton::Left);
        if !self
            .apply_canvas_click(pointer, width, height)
            .map_err(|error| super::sidebar_diagnostics::context("click-file", error))?
        {
            return Err(format!(
                "window sidebar screenshot smoke file click did not dispatch: {file_id}"
            )
            .into());
        }
        target.verify_selection(&self.catalog.fixtures[self.selected_index].label)
    }

    pub(super) fn sidebar_file_point_for_window_smoke(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<SidebarFileTarget, StorybookError> {
        let selected = self.catalog.fixtures[self.selected_index].label.clone();
        self.sidebar_interaction_surface_for_window_smoke(width, height)?
            .file_tree_canvas_point(|action| {
                matches!(action, FileTreeAction::SelectFile { file_id } if file_id != &selected)
            })
            .and_then(|(action, x, y)| match action {
                FileTreeAction::SelectFile { file_id } => Some(SidebarFileTarget{file_id,point:(x,y)}),
                _ => None,
            })
            .ok_or_else(|| "window sidebar screenshot smoke file action hit missing".into())
    }

    pub(super) fn sidebar_settings_field_point_for_window_smoke(
        &mut self,
        field: StorybookSettingsField,
        width: usize,
        height: usize,
    ) -> Result<(f32, f32), StorybookError> {
        self.sidebar_interaction_surface_for_window_smoke(width, height)?
            .settings_field_canvas_point(field.id())
            .ok_or_else(|| {
                format!(
                    "window sidebar screenshot smoke settings action hit missing: {}",
                    field.id()
                )
                .into()
            })
    }

    fn sidebar_interaction_surface_for_window_smoke(
        &self,
        width: usize,
        height: usize,
    ) -> Result<SidebarInteractionSurface, StorybookError> {
        Ok(SidebarHit::interaction_surface(&SidebarHitRequest {
            fixtures: &self.catalog.fixtures,
            selected_index: self.selected_index,
            scene: self.scene.as_ref(),
            dark: self.dark,
            interaction: &self.interaction,
            typography: self.typography,
            settings_state: self.settings_state.clone(),
            file_tree_state: self.file_tree_state.clone(),
            scroll: self.sidebar_scroll,
            width,
            height,
        }))
    }
}
