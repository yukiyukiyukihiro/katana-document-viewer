use super::{
    FrameLoopChanges, StorybookError, StorybookWindow, Window, changes_before_asset_update,
    should_update_document_hover_for_loop,
};
impl StorybookWindow {
    pub(super) fn frame_input(
        &mut self,
        window: &mut Window,
        width: usize,
        height: usize,
        pre_input_scene_changed: bool,
    ) -> Result<FrameLoopChanges, StorybookError> {
        let keyboard_changed = self.apply_keyboard(window)?;
        let mouse_changed = self.apply_mouse(window)?;
        let host_changed = self.apply_host_window_events(window);
        let pointer_changed = self.update_pointer_position(window);
        let scroll_changed = self.apply_scroll(window);
        let input_changed = keyboard_changed || mouse_changed || host_changed;
        let post_input_scene_changed = self.scene_refresh_needed(false);
        let scene_changed = pre_input_scene_changed || post_input_scene_changed;
        let cursor_input_changed = scene_changed || input_changed;
        let hover_changed = self.loop_hover(
            window,
            cursor_input_changed,
            pointer_changed,
            scroll_changed,
        );
        let asset_changed = self.loop_assets(
            width,
            height,
            post_input_scene_changed,
            scroll_changed,
            input_changed,
        )?;
        Ok(FrameLoopChanges {
            scene_changed,
            input_changed,
            scroll_changed,
            hover_changed,
            asset_changed,
        })
    }
    fn loop_hover(
        &mut self,
        window: &mut Window,
        cursor_input_changed: bool,
        pointer_changed: bool,
        scroll_changed: bool,
    ) -> bool {
        if scroll_changed {
            let changed = self.clear_document_hover_state();
            self.apply_cursor(window);
            changed
        } else if should_update_document_hover_for_loop(
            cursor_input_changed,
            pointer_changed,
            scroll_changed,
        ) {
            let changed = self.apply_hover(window);
            self.apply_cursor(window);
            changed
        } else {
            false
        }
    }
    fn loop_assets(
        &mut self,
        width: usize,
        height: usize,
        post_input_scene_changed: bool,
        scroll_changed: bool,
        input_changed: bool,
    ) -> Result<bool, StorybookError> {
        Ok(if post_input_scene_changed {
            self.update_scene_for_refresh(width, height)?;
            false
        } else if changes_before_asset_update(scroll_changed, input_changed)
            .should_defer_asset_update()
        {
            false
        } else {
            self.apply_asset_job()?
        })
    }
}
