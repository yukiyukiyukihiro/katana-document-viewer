use super::sidebar_targets::SidebarFileTarget;
use super::{
    StorybookError, StorybookMouseButton, StorybookPointer, StorybookSettingsField,
    StorybookWindow, render_size_for_minifb_window, sidebar_diagnostics,
};

type HoveredSetting = ((f32, f32), super::Canvas);
impl StorybookWindow {
    pub(crate) fn run_window_sidebar_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let mut window = self
            .create_window()
            .map_err(|error| sidebar_diagnostics::context("create-window", error))?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)
            .map_err(|error| sidebar_diagnostics::context("refresh-scene", error))?;
        self.update_window_buffer(&mut window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let base = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        let (target, file_hover) = self.sidebar_file_hover(&mut window, width, height, &base)?;
        let file_click =
            self.sidebar_file_click(&mut window, width, height, &target, &file_hover)?;
        self.sidebar_settings_smoke(&mut window, width, height, &file_click)?;
        println!(
            "storybook-window-sidebar-screenshot-smoke: ok path={} stages=file-hover,file-click,settings-hover,settings-click",
            self.args.screenshot_output.display()
        );
        Ok(())
    }

    fn sidebar_file_hover(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        base: &super::Canvas,
    ) -> Result<(SidebarFileTarget, super::Canvas), StorybookError> {
        let target = self
            .sidebar_file_point_for_window_smoke(width, height)
            .map_err(|error| sidebar_diagnostics::context("find-file-target", error))?;
        let file_id = &target.file_id;
        if !self.update_sidebar_hover(Some(target.point), width, height) {
            return Err(
                format!("window sidebar screenshot smoke file hover missing: {file_id}").into(),
            );
        }
        self.update_window_buffer(window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let hovered = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            base,
            &hovered,
            "window sidebar screenshot smoke file hover frame did not change",
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "file-hover",
            &hovered,
        )?;
        Ok((target, hovered))
    }

    fn sidebar_file_click(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        target: &SidebarFileTarget,
        hovered: &super::Canvas,
    ) -> Result<super::Canvas, StorybookError> {
        self.dispatch_sidebar_file_for_smoke(target, width, height)?;
        self.update_scene_for_refresh(width, height)
            .map_err(|error| sidebar_diagnostics::context("refresh-scene", error))?;
        self.update_window_buffer(window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let clicked = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        self.write_sidebar_stage(
            hovered,
            &clicked,
            "file-click",
            "window sidebar screenshot smoke file click frame did not change",
        )?;
        Ok(clicked)
    }

    fn sidebar_settings_smoke(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        file_click: &super::Canvas,
    ) -> Result<(), StorybookError> {
        let ((x, y), hovered) = self.sidebar_settings_hover(window, width, height, file_click)?;
        let clicked = self.sidebar_settings_click(window, width, height, x, y, &hovered)?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &clicked,
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            "settings-click",
            &clicked,
        )?;
        Ok(())
    }

    fn sidebar_settings_hover(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        file_click: &super::Canvas,
    ) -> Result<HoveredSetting, StorybookError> {
        let point = self
            .sidebar_settings_field_point_for_window_smoke(
                StorybookSettingsField::Hover,
                width,
                height,
            )
            .map_err(|error| sidebar_diagnostics::context("find-setting-target", error))?;
        if !self.update_sidebar_hover(Some(point), width, height) {
            return Err("window sidebar screenshot smoke settings hover missing".into());
        }
        self.update_window_buffer(window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let hovered = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        self.write_sidebar_stage(
            file_click,
            &hovered,
            "settings-hover",
            "window sidebar screenshot smoke settings hover frame did not change",
        )?;
        Ok((point, hovered))
    }

    fn sidebar_settings_click(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        x: f32,
        y: f32,
        hovered: &super::Canvas,
    ) -> Result<super::Canvas, StorybookError> {
        let before = self.interaction.hover_highlight_enabled;
        if !self
            .apply_canvas_click(
                StorybookPointer::new(x, y, StorybookMouseButton::Left),
                width,
                height,
            )
            .map_err(|error| sidebar_diagnostics::context("click-setting", error))?
        {
            return Err("window sidebar screenshot smoke settings click did not dispatch".into());
        }
        if self.interaction.hover_highlight_enabled == before {
            return Err(
                "window sidebar screenshot smoke settings click did not toggle hover".into(),
            );
        }
        self.update_window_buffer(window, width, height, true)
            .map_err(|error| sidebar_diagnostics::context("update-window-buffer", error))?;
        let clicked = self
            .presented_frame_for_current_window(width, height)
            .map_err(|error| sidebar_diagnostics::context("capture-presented-frame", error))?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            hovered,
            &clicked,
            "window sidebar screenshot smoke settings click frame did not change",
        )?;
        Ok(clicked)
    }

    fn write_sidebar_stage(
        &self,
        before: &super::Canvas,
        after: &super::Canvas,
        stage: &str,
        message: &str,
    ) -> Result<(), StorybookError> {
        crate::window::window_clipboard_smoke::require_frame_diff(before, after, message)?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            stage,
            after,
        )?;
        Ok(())
    }
}
