use super::{
    Canvas, KUC_DARK_ACCENT, SIDEBAR_CONTENT_INSET, SettingsListAction, SettingsValue,
    SidebarHitResult, StorybookError, StorybookMouseButton, StorybookPointer,
    StorybookSettingsField, StorybookSidebar, StorybookSidebarRequest, StorybookWindow,
    SurfaceArea, interactive_window_size,
};
use crate::frame_ui_surface::FrameUiSurface;
use crate::layout::FrameLayout;

const SIDEBAR_SCAN_DIVISOR: usize = 3;

impl StorybookWindow {
    pub fn print_live_dark_toggle_point(mut self) -> Result<(), StorybookError> {
        let (width, height) = interactive_window_size(self.args.width, self.args.height);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        let (x, y) = self.live_dark_toggle_point_for_acceptance(width, height)?;
        println!("{x:.1} {y:.1}");
        Ok(())
    }

    pub fn run_live_acceptance_artifact(mut self) -> Result<(), StorybookError> {
        const ACCEPTANCE_SCALE: f32 = 2.0;

        let width = self.args.width;
        let height = self.args.height;
        let dark_output = self.args.screenshot_output.clone();
        let light_output = self.args.light_screenshot_output.clone();

        self.dark = true;
        self.update_frame_size(width, height);
        self.update_scene_loaded(width, height)?;
        self.write_acceptance_canvas(&dark_output, width, height, ACCEPTANCE_SCALE)?;

        let (x, y) = self.click_dark_toggle(width, height)?;

        self.update_scene_loaded(width, height)?;
        self.write_acceptance_canvas(&light_output, width, height, ACCEPTANCE_SCALE)?;

        println!(
            "storybook live acceptance headless artifact ready width={width} height={height} scale={ACCEPTANCE_SCALE:.1} dark={} light={}",
            dark_output.display(),
            light_output.display()
        );
        println!(
            "storybook live acceptance clicked dark toggle at x={x:.1} y={y:.1} source=headless-kuc-action"
        );
        Ok(())
    }

    fn click_dark_toggle(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(f32, f32), StorybookError> {
        let (x, y) = self.live_dark_toggle_point_for_acceptance(width, height)?;
        let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);
        if !self.apply_canvas_click(pointer, width, height)? {
            return Err("live acceptance headless click did not dispatch".into());
        }
        if self.dark {
            return Err("live acceptance headless click did not switch dark off".into());
        }
        Ok((x, y))
    }

    fn write_acceptance_canvas(
        &mut self,
        output: &std::path::Path,
        width: usize,
        height: usize,
        scale: f32,
    ) -> Result<(), StorybookError> {
        let canvas = self.render_canvas_scaled(width, height, scale);
        Ok(crate::window::window_clipboard_smoke::write_canvas_png(
            output, &canvas,
        )?)
    }

    pub(crate) fn live_dark_toggle_point_for_acceptance(
        &self,
        width: usize,
        height: usize,
    ) -> Result<(f32, f32), StorybookError> {
        let canvas = self.render_sidebar_canvas_for_live_acceptance(width, height);
        let (x, y) = dark_toggle_track_center_from_sidebar_canvas(&canvas)?;
        let interaction = self.compute_sidebar_interaction_for_canvas_point(x, y, width, height);
        match interaction.action {
            Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
                field_id,
                value: SettingsValue::Bool(false),
            })) if field_id == StorybookSettingsField::Dark.id() => Ok((x, y)),
            other => Err(format!(
                "live dark toggle point did not resolve to dark=false settings action: point=({x},{y}) action={other:?}"
            )
            .into()),
        }
    }

    fn render_sidebar_canvas_for_live_acceptance(&self, width: usize, height: usize) -> Canvas {
        let content_width = FrameLayout::sidebar_content_width();
        let content_height = FrameLayout::sidebar_content_height(height);
        let tree = StorybookSidebar::render(StorybookSidebarRequest {
            fixtures: &self.catalog.fixtures,
            selected_index: self.selected_index,
            scene: self.scene.as_ref(),
            dark: self.dark,
            interaction: &self.interaction,
            typography: self.typography,
            file_tree_state: self.file_tree_state.clone(),
            settings_state: &self.settings_state,
            width: content_width,
            height: content_height,
            preview_width: width,
            preview_height: height,
            scroll: self.sidebar_scroll,
        });
        let mut canvas = Canvas::new(content_width, content_height, 0);
        render_sidebar_tree(
            &mut canvas,
            tree.root(),
            content_width,
            content_height,
            self.dark,
        );
        canvas
    }
}

fn render_sidebar_tree(
    canvas: &mut Canvas,
    tree: &katana_ui_core::render_model::UiNode,
    width: usize,
    height: usize,
    dark: bool,
) {
    FrameUiSurface::render_ui_tree_for_theme_flag(
        canvas,
        tree,
        SurfaceArea {
            x: 0,
            y: 0,
            width,
            height,
            scroll_y: 0.0,
        },
        dark,
    );
}
fn dark_toggle_track_center_from_sidebar_canvas(
    canvas: &Canvas,
) -> Result<(f32, f32), StorybookError> {
    let (min_x, min_track_y, max_x, max_track_y) = dark_toggle_accent_bounds(canvas)?;
    let scale = canvas.scale_factor();
    let local_x = ((min_x + max_x) as f32 + 1.0) / (2.0 * scale);
    let local_y = ((min_track_y + max_track_y) as f32 + 1.0) / (2.0 * scale);
    Ok((
        FrameLayout::sidebar_content_x() as f32 + local_x,
        SIDEBAR_CONTENT_INSET as f32 + local_y,
    ))
}

fn dark_toggle_accent_bounds(
    canvas: &Canvas,
) -> Result<(usize, usize, usize, usize), StorybookError> {
    let min_y = canvas.height() / SIDEBAR_SCAN_DIVISOR;
    let mut bounds = (usize::MAX, usize::MAX, 0, 0);
    let mut found = false;
    for y in min_y..canvas.height() {
        let mut row_has_accent = false;
        for x in 0..canvas.width() {
            if canvas.pixels()[y * canvas.width() + x] == KUC_DARK_ACCENT {
                found = true;
                row_has_accent = true;
                bounds.0 = bounds.0.min(x);
                bounds.2 = bounds.2.max(x);
                bounds.1 = bounds.1.min(y);
                bounds.3 = bounds.3.max(y);
            }
        }
        if found && !row_has_accent && y.saturating_sub(bounds.3) > 2 {
            break;
        }
    }
    found
        .then_some(bounds)
        .ok_or_else(|| "live dark toggle track was not found in rendered KUC sidebar".into())
}
