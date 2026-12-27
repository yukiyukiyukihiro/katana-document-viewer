use super::{StorybookError, StorybookWindow, render_size_for_minifb_window};

impl StorybookWindow {
    pub(crate) fn run_window_slideshow_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let document = self.presented_frame_for_current_window(width, height)?;

        let mut previous = self.capture_slideshow_mode(&mut window, width, height, &document)?;
        use katana_document_viewer::ViewerSlideshowControlAction::{NextPage, PreviousPage};
        for (action, stage) in [(NextPage, "next"), (PreviousPage, "previous")] {
            previous =
                self.capture_slideshow_step(&mut window, width, height, previous, action, stage)?;
        }
        self.close_slideshow_capture(&mut window, width, height, &previous)?;
        println!(
            "storybook-window-slideshow-screenshot-smoke: ok path={} stages=mode,next,previous,close",
            self.args.screenshot_output.display()
        );
        Ok(())
    }

    fn close_slideshow_capture(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        previous: &super::Canvas,
    ) -> Result<(), StorybookError> {
        self.apply_slideshow_control_for_smoke(
            katana_document_viewer::ViewerSlideshowControlAction::Close,
            width,
            height,
        )?;
        self.update_scene_for_refresh(width, height)?;
        let closed = self.capture_slideshow_frame(window, width, height, previous, "close")?;
        crate::window::window_clipboard_smoke::write_canvas_png(
            &self.args.screenshot_output,
            &closed,
        )?;
        Ok(())
    }

    fn capture_slideshow_mode(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        document: &super::Canvas,
    ) -> Result<super::Canvas, StorybookError> {
        if !self.apply_settings_field(
            crate::settings_action::StorybookSettingsField::Mode,
            width,
            height,
        )? {
            return Err("window slideshow screenshot smoke mode switch did not update".into());
        }
        self.update_scene_for_refresh(width, height)?;
        self.capture_slideshow_frame(window, width, height, document, "mode")
    }

    fn capture_slideshow_step(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        previous: super::Canvas,
        action: katana_document_viewer::ViewerSlideshowControlAction,
        stage: &str,
    ) -> Result<super::Canvas, StorybookError> {
        self.apply_slideshow_control_for_smoke(action, width, height)?;
        self.capture_slideshow_frame(window, width, height, &previous, stage)
    }

    fn capture_slideshow_frame(
        &mut self,
        window: &mut super::Window,
        width: usize,
        height: usize,
        previous: &super::Canvas,
        stage: &str,
    ) -> Result<super::Canvas, StorybookError> {
        self.update_window_buffer(window, width, height, true)?;
        let frame = self.presented_frame_for_current_window(width, height)?;
        crate::window::window_clipboard_smoke::require_frame_diff(
            previous,
            &frame,
            &format!("window slideshow screenshot smoke {stage} frame did not change"),
        )?;
        crate::window::window_clipboard_smoke::write_stage_canvas_png(
            &self.args.screenshot_output,
            stage,
            &frame,
        )?;
        Ok(frame)
    }
}
