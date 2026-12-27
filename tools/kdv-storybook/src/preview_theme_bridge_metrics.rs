use super::{
    HEADING_LEVELS, KATANA_MARKDOWN_ITEM_SPACING_Y, KucThemeBridge, MeasuredViewerTypography,
    VIEWER_METRICS_CACHE, ViewerMetricsCache,
};
use katana_document_viewer::{ViewerNodePlanMetrics, ViewerTypographyConfig};
use katana_ui_core::text_raster::{
    PlatformTextMetricsRequest, PlatformTextRasterResources, PlatformTextRasterizer,
};
use katana_ui_core::theme::{FontFamily, FontToken};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static TEXT_RESOURCES: OnceLock<PlatformTextRasterResources> = OnceLock::new();

impl KucThemeBridge {
    pub(super) fn text_resources() -> &'static PlatformTextRasterResources {
        TEXT_RESOURCES
            .get_or_init(|| PlatformTextRasterResources::new(Self::katana_text_raster_config()))
    }

    pub(crate) fn measure_body_advance(
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> Result<f32, String> {
        let mut rasterizer = Self::text_resources()
            .rasterizer_with_face_selection(Self::katana_text_face_selection());
        let req = PlatformTextMetricsRequest::from_text(
            text,
            FontToken {
                name: "viewer-plan-metrics".to_string(),
                family: FontFamily::Proportional,
                size: f32::from(typography.preview_font_size),
                weight: 400,
            },
            1.0,
        );
        rasterizer
            .measure_text(&req)
            .map(|metrics| metrics.advance_px)
            .map_err(|error| format!("KUC body width measurement failed: {error:?}"))
    }

    pub(crate) fn viewer_node_plan_metrics(
        typography: ViewerTypographyConfig,
    ) -> Result<ViewerNodePlanMetrics, String> {
        Ok(Self::measured_viewer_typography(typography)?.plan)
    }

    pub(super) fn measure_viewer_node_plan_metrics(
        typography: ViewerTypographyConfig,
    ) -> Result<MeasuredViewerTypography, String> {
        let mut rasterizer = Self::text_resources()
            .rasterizer_with_face_selection(Self::katana_text_face_selection());
        let body_size = f32::from(typography.preview_font_size);
        let heading_sizes = Self::measured_heading_sizes(body_size);
        let body = Self::measure_line(&mut rasterizer, body_size)?;
        let mut heading_row_heights = [0.0; HEADING_LEVELS];
        let mut heading_baselines = [0.0; HEADING_LEVELS];
        let mut heading_shifts = [0.0; HEADING_LEVELS];
        for (index, size) in heading_sizes.into_iter().enumerate() {
            let metrics = Self::measure_line(&mut rasterizer, size)?;
            heading_row_heights[index] = metrics.line_height_px;
            heading_baselines[index] = Self::heading_baseline(&body, &metrics);
            heading_shifts[index] = heading_baselines[index] - metrics.baseline_px;
        }
        Ok(MeasuredViewerTypography {
            plan: ViewerNodePlanMetrics::new_with_layout(
                body.line_height_px,
                heading_row_heights,
                body.line_height_px - KATANA_MARKDOWN_ITEM_SPACING_Y,
                KATANA_MARKDOWN_ITEM_SPACING_Y,
            ),
            /* WHY: 折り返す本文は各行の描画時に KUC が行送りを反映する。 */
            body_baseline: body.baseline_px,
            heading_baselines,
            heading_shifts,
        })
    }

    fn heading_baseline(
        body: &katana_ui_core::text_raster::PlatformTextMetrics,
        line: &katana_ui_core::text_raster::PlatformTextMetrics,
    ) -> f32 {
        /* WHY: Linux のテキスト領域は本文の行送りと文字列の双方を中央に置く。
         * 見出し自身の余白を再び加えると階層ごとに文字原点がずれる。 */
        if cfg!(target_os = "linux") {
            let leading = (body.ascent_px - body.baseline_px) / 2.0;
            line.ascent_px - leading
        } else {
            line.baseline_px
        }
    }

    pub(crate) fn heading_text_inset(body: f32, heading: f32) -> f32 {
        /* WHY: Linux で KatanA が記録する見出しの当たり判定は、本文と見出しの
         * 行中心の中点を基準にする。行高差の半分をさらに二等分した分だけ
         * 文字の上端が低くなる。範囲そのものと後続ブロックは動かさない。 */
        if cfg!(target_os = "linux") {
            let centers = (heading - body).max(0.0) / 2.0;
            centers / 2.0
        } else {
            0.0
        }
    }

    pub(super) fn measure_line(
        rasterizer: &mut PlatformTextRasterizer,
        size: f32,
    ) -> Result<katana_ui_core::text_raster::PlatformTextMetrics, String> {
        let request = PlatformTextMetricsRequest::from_text(
            "Ag",
            FontToken {
                name: "viewer-plan-metrics".to_string(),
                family: FontFamily::Proportional,
                size,
                weight: 400,
            },
            1.0,
        );
        rasterizer
            .measure_text(&request)
            .map_err(|error| format!("KUC viewer line-height measurement failed: {error:?}"))
    }

    pub(crate) fn measured_viewer_typography(
        typography: ViewerTypographyConfig,
    ) -> Result<MeasuredViewerTypography, String> {
        let cache = VIEWER_METRICS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(measured) = cache
            .lock()
            .map_err(|_| "viewer metrics cache lock poisoned".to_string())?
            .get(&typography.preview_font_size)
            .cloned()
        {
            return Ok(measured);
        }
        let measured = Self::measure_viewer_node_plan_metrics(typography);
        Self::cache_successful_measurement(cache, typography.preview_font_size, measured)
    }

    pub(super) fn cache_successful_measurement(
        cache: &ViewerMetricsCache,
        font_size: u16,
        measured: Result<MeasuredViewerTypography, String>,
    ) -> Result<MeasuredViewerTypography, String> {
        let metrics = measured?;
        cache
            .lock()
            .map_err(|_| "viewer metrics cache lock poisoned".to_string())?
            .insert(font_size, metrics.clone());
        Ok(metrics)
    }
}
