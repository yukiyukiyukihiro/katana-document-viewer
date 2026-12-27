use super::{StorybookError, StorybookFrameCache, StorybookWindow};
use crate::canvas::SurfaceArea;
use crate::frame::StorybookFrameRenderer;

use crate::layout::{SIDEBAR_CONTENT_INSET, StorybookPreviewArea};
use crate::media_host_action::StorybookMediaHostAction;
use crate::mouse::{
    StorybookHostActionHits, StorybookHostActionRouter, StorybookMouseButton, StorybookPointer,
};
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use crate::settings_action::StorybookSettingsField;
use crate::sidebar::{StorybookSidebar, StorybookSidebarRequest};
use crate::sidebar_hit::{
    SidebarHit, SidebarHitRequest, SidebarHitResult, SidebarInteractionSurface,
};
use crate::window_host_event::StorybookHostEvent;
use katana_document_viewer::{ViewerMediaControlKind, ViewerMode, ViewerViewport};
use katana_ui_core::molecule::{FileTreeAction, SettingsListAction, SettingsValue};
use katana_ui_core::render_model::UiTextSpanAction;
use katana_ui_core_storybook::Canvas;
#[cfg(test)]
use katana_ui_core_storybook::StorybookPresentation;
use minifb::{Key, ScaleMode, Window, WindowOptions};
use std::{
    thread,
    time::{Duration, Instant},
};

#[path = "window_loop_changes.rs"]
mod changes;
#[path = "window_sidebar_diagnostics.rs"]
mod sidebar_diagnostics;
pub(crate) use changes::FrameLoopChanges;

const CAPTURE_TARGET_TOP_MARGIN: f32 = 120.0;
const TITLE: &str = "KDV KUC Storybook";
const KUC_DARK_ACCENT: u32 = 0x569cd6;
const ACTIVE_FRAME_DELAY: Duration = Duration::from_millis(16);
const INTERACTION_FRAME_DELAY: Duration = Duration::from_millis(8);
const IDLE_FRAME_DELAY: Duration = Duration::from_millis(33);
use capture_plan::{
    CODE_COPY_ACTION_ID, CODE_COPY_FIXTURE_LABEL, DIAGRAM_FIXTURE_LABEL, DIAGRAM_SMOKE_ACTIONS,
    DIAGRAM_SMOKE_DOCUMENT_HEIGHT, DiagramSmokeAction,
};

impl StorybookWindow {
    pub fn run(mut self) -> Result<(), StorybookError> {
        if !self.args.interactive {
            self.render_headless()?;
            return Ok(());
        }
        let mut window = self.create_window()?;
        self.run_window_loop(&mut window)?;
        Ok(())
    }

    fn run_window_loop(&mut self, window: &mut Window) -> Result<(), StorybookError> {
        let mut frame_index = 0;
        while self.should_continue(window, frame_index) {
            let frame_started = Instant::now();
            let (window_width, window_height) = window.get_size();
            let (width, height) = render_size_for_window(window_width, window_height);
            let size_changed = self.update_frame_size(width, height);
            let pre_input_scene_changed =
                self.refresh_scene_before_input_if_needed(size_changed, width, height)?;
            let changes = self.frame_input(window, width, height, pre_input_scene_changed)?;
            let asset_pending = self.asset_job.is_some();
            let animation_changed = if changes.should_pause_loading_animation() {
                false
            } else {
                self.update_loading_animation(asset_pending)
            };
            self.update_window_buffer_for_loop(window, width, height, changes, animation_changed)?;
            thread::sleep(changes.delay_after_frame(asset_pending, frame_started.elapsed()));
            frame_index += 1;
        }
        Ok(())
    }
}

pub(super) fn should_update_document_hover_for_loop(
    cursor_input_changed: bool,
    pointer_changed: bool,
    scroll_changed: bool,
) -> bool {
    !scroll_changed && (cursor_input_changed || pointer_changed)
}

fn changes_before_asset_update(scroll_changed: bool, input_changed: bool) -> FrameLoopChanges {
    FrameLoopChanges {
        scene_changed: false,
        input_changed,
        scroll_changed,
        hover_changed: false,
        asset_changed: false,
    }
}

#[path = "window_loop/scale.rs"]
mod scale;
#[cfg(test)]
use scale::default_storybook_scale_factor;
use scale::storybook_scale_factor;
pub(super) fn render_size_for_window(width: usize, height: usize) -> (usize, usize) {
    (width, height)
}

fn interactive_window_size(width: usize, height: usize) -> (usize, usize) {
    render_size_for_window(width, height)
}

fn render_size_for_minifb_window(window: &Window) -> (usize, usize) {
    let (width, height) = window.get_size();
    render_size_for_window(width, height)
}

#[cfg(test)]
#[path = "window_loop_tests.rs"]
mod tests;

#[path = "window_loop/capture_plan.rs"]
mod capture_plan;
#[path = "window_loop/copy_capture.rs"]
mod copy_capture;
#[path = "window_loop/diagram_actions.rs"]
mod diagram_actions;
#[path = "window_loop/diagram_capture.rs"]
mod diagram_capture;
#[path = "window_loop/lifecycle.rs"]
mod lifecycle;
#[path = "window_loop/live_acceptance.rs"]
mod live_acceptance;
#[path = "window_loop/media_targets.rs"]
mod media_targets;
#[path = "window_loop/presentation.rs"]
mod presentation;
#[cfg(test)]
#[path = "window_loop/redraw_tests_support.rs"]
mod redraw_tests_support;
#[path = "window_loop/sidebar_capture.rs"]
mod sidebar_capture;
#[path = "window_loop/sidebar_targets.rs"]
mod sidebar_targets;
#[path = "window_loop/slideshow_capture.rs"]
mod slideshow_capture;
#[path = "window_loop/text_capture.rs"]
mod text_capture;
#[path = "window_loop/text_targets.rs"]
mod text_targets;

#[path = "window_frame_input.rs"]
mod frame_input;
