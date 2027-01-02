use super::{DocumentPreview, FrameRequest};
use crate::frame::{PreviewFrame, Surface};
use crate::protocol::{PreviewCommand, SheetHeader};
use gpui::{Context, Pixels, Point};

#[derive(Default)]
pub(super) struct ScrollTarget(Option<(f64, f64)>);

impl DocumentPreview {
    pub(super) fn scroll(&mut self, delta: Point<Pixels>, cx: &mut Context<Self>) {
        if self.pending.is_some_and(FrameRequest::changes_item) {
            return;
        }
        if let Some(Surface::Sheet(sheet)) = self.frame.as_ref().map(|frame| &frame.surface) {
            self.scroll_target.apply_delta(sheet, delta);
            self.flush_sheet_input(cx);
        }
    }

    pub(super) fn select_cell(&mut self, row: usize, column: usize, cx: &mut Context<Self>) {
        if !self.pending.is_some_and(FrameRequest::changes_item) {
            self.queued_selection = Some((row, column));
            self.flush_sheet_input(cx);
        }
    }

    pub(super) fn update_sheet_input(&mut self, received: &PreviewFrame, request: FrameRequest) {
        if let Some(previous) = &self.frame
            && previous.index == received.index
            && !request.changes_item()
            && let (Surface::Sheet(before), Surface::Sheet(after)) =
                (&previous.surface, &received.surface)
        {
            let anchor = match request {
                FrameRequest::Command(PreviewCommand::Scroll { x, y }) => (x, y),
                _ => (before.scroll_x, before.scroll_y),
            };
            self.scroll_target.rebase(anchor, after);
        } else {
            self.scroll_target = ScrollTarget::default();
            self.queued_selection = None;
        }
    }

    pub(super) fn flush_sheet_input(&mut self, cx: &mut Context<Self>) {
        if self.is_loading() {
            return;
        }
        let Some(Surface::Sheet(sheet)) = self.frame.as_ref().map(|frame| &frame.surface) else {
            return;
        };
        let command = self
            .queued_selection
            .take()
            .map(|(row, column)| PreviewCommand::Select { row, column })
            .or_else(|| self.scroll_target.command(sheet));
        if let Some(command) = command {
            self.dispatch(command, cx);
        }
    }
}

impl FrameRequest {
    fn changes_item(self) -> bool {
        matches!(
            self,
            Self::Open | Self::Command(PreviewCommand::Previous | PreviewCommand::Next)
        )
    }
}

impl ScrollTarget {
    fn apply_delta(&mut self, sheet: &SheetHeader, delta: Point<Pixels>) {
        let (x, y) = self.0.unwrap_or_else(|| position(sheet));
        self.0 = Some(clamp(
            (
                x - f64::from(delta.x.as_f32()),
                y - f64::from(delta.y.as_f32()),
            ),
            sheet,
        ));
    }

    fn rebase(&mut self, anchor: (u32, u32), sheet: &SheetHeader) {
        /* WHY: ワーカーの確定位置へ、送信後の移動量と小数の端数を引き継ぐ。 */
        let actual = position(sheet);
        self.0 = self.0.map(|(x, y)| {
            let pending = (x - f64::from(anchor.0), y - f64::from(anchor.1));
            clamp((actual.0 + pending.0, actual.1 + pending.1), sheet)
        });
    }

    fn command(&self, sheet: &SheetHeader) -> Option<PreviewCommand> {
        let (x, y) = self.0?;
        let (x, y) = (x as u32, y as u32);
        ((x, y) != (sheet.scroll_x, sheet.scroll_y)).then_some(PreviewCommand::Scroll { x, y })
    }
}

fn position(sheet: &SheetHeader) -> (f64, f64) {
    (f64::from(sheet.scroll_x), f64::from(sheet.scroll_y))
}

fn clamp((x, y): (f64, f64), sheet: &SheetHeader) -> (f64, f64) {
    let max_x = f64::from(sheet.total_width.saturating_sub(sheet.viewport_width));
    let max_y = f64::from(sheet.total_height.saturating_sub(sheet.viewport_height));
    (x.clamp(0., max_x), y.clamp(0., max_y))
}
