use katana_document_viewer::ViewerNodePlanMetrics;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const HEADING_LEVELS: usize = 6;

const KATANA_HEADING_1_SIZE_RATIO: f32 = 1.5;
const KATANA_HEADING_2_PROGRESS: f32 = 0.835;
const KATANA_HEADING_3_PROGRESS: f32 = 0.668;
const KATANA_HEADING_4_PROGRESS: f32 = 0.501;
const KATANA_HEADING_5_PROGRESS: f32 = 0.334;
const KATANA_HEADING_6_PROGRESS: f32 = 0.167;
/* WHY: KatanAと同じ論理間隔を使う。倍率は描画面で適用するため二重に掛けない。 */
const KATANA_MARKDOWN_ITEM_SPACING_Y: f32 = 4.0;

pub(crate) struct KucThemeBridge;

#[derive(Clone)]
pub(crate) struct MeasuredViewerTypography {
    pub(crate) plan: ViewerNodePlanMetrics,
    body_baseline: f32,
    heading_baselines: [f32; HEADING_LEVELS],
    heading_shifts: [f32; HEADING_LEVELS],
}

impl MeasuredViewerTypography {
    pub(crate) fn heading_shift(&self, level: u8) -> f32 {
        let index = usize::from(level.saturating_sub(1)).min(HEADING_LEVELS - 1);
        self.heading_shifts[index]
    }
}

type ViewerMetricsCache = Mutex<HashMap<u16, MeasuredViewerTypography>>;

static VIEWER_METRICS_CACHE: OnceLock<ViewerMetricsCache> = OnceLock::new();

#[path = "preview_theme_bridge_colors.rs"]
mod colors;
#[path = "preview_theme_bridge_fonts.rs"]
mod fonts;
#[path = "preview_measurement_hosts.rs"]
mod measurement_hosts;
pub(crate) use measurement_hosts::MeasurementHosts;
#[cfg(test)]
#[path = "preview_theme_bridge_baseline_tests.rs"]
mod baseline_tests;
#[path = "preview_theme_bridge_metrics.rs"]
mod metrics;
#[cfg(test)]
#[path = "preview_theme_bridge_tests.rs"]
mod tests;
#[path = "preview_theme_bridge_typography.rs"]
mod typography;
