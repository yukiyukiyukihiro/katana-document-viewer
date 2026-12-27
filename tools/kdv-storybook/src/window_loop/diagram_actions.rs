use super::{Canvas, DiagramSmokeAction, StorybookError, StorybookWindow, Window};

impl StorybookWindow {
    pub(super) fn apply_diagram_action_for_window_smoke(
        &mut self,
        window: &mut Window,
        action: &DiagramSmokeAction,
        width: usize,
        height: usize,
        before: &Canvas,
    ) -> Result<Canvas, StorybookError> {
        let pointer = self.capture_diagram_hover(window, action, width, height)?;
        self.finish_diagram_action(window, action, width, height, before, pointer)
    }

    fn finish_diagram_action(
        &mut self,
        window: &mut Window,
        action: &DiagramSmokeAction,
        width: usize,
        height: usize,
        before: &Canvas,
        pointer: super::StorybookPointer,
    ) -> Result<Canvas, StorybookError> {
        let before_viewports = self.diagram_viewports.clone();
        if !self.apply_canvas_click(pointer, width, height)? {
            return Err(format!(
                "window diagram screenshot smoke action did not dispatch: {}",
                action.command
            )
            .into());
        }
        self.update_full_height_diagram_scene_for_window_smoke(width, height)?;
        self.update_window_buffer(window, width, height, true)?;
        let after = self.presented_frame_for_current_window(width, height)?;
        self.require_diagram_viewport_update(&before_viewports, action)?;
        if self.diagram_smoke_requires_frame_diff(action) {
            crate::window::window_clipboard_smoke::require_frame_diff(
                before,
                &after,
                &format!(
                    "window diagram screenshot smoke {} frame did not change",
                    action.command
                ),
            )?;
        }
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            action.stage,
            &after,
        )?;
        Ok(after)
    }

    fn require_diagram_viewport_update(
        &self,
        before: &std::collections::BTreeMap<String, katana_document_viewer::DiagramViewportState>,
        action: &DiagramSmokeAction,
    ) -> Result<(), StorybookError> {
        if self.diagram_viewports == *before {
            return Err(format!(
                "window diagram screenshot smoke action did not update viewport state: {}",
                action.command
            )
            .into());
        }
        Ok(())
    }

    fn capture_diagram_hover(
        &mut self,
        window: &mut Window,
        action: &DiagramSmokeAction,
        width: usize,
        height: usize,
    ) -> Result<super::StorybookPointer, StorybookError> {
        self.scroll_to_host_action_for_window_smoke(action.command, width, height)?;
        self.clear_document_hover_state();
        self.update_window_buffer(window, width, height, true)?;
        let unhovered = self.presented_frame_for_current_window(width, height)?;
        let pointer = self.host_action_pointer_for_window_smoke(action.command, width, height)?;
        if !self.update_document_hover_for_canvas_point(pointer.x, pointer.y, width, height) {
            return Err(format!(
                "window diagram screenshot smoke hover did not resolve action: {}",
                action.command
            )
            .into());
        }
        self.update_window_buffer(window, width, height, true)?;
        let hovered = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            &unhovered,
            &hovered,
            &format!(
                "window diagram screenshot smoke {} hover frame did not change",
                action.command
            ),
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            &format!("hover-{}", action.stage),
            &hovered,
        )?;
        Ok(pointer)
    }
}
