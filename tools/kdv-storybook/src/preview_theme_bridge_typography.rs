use super::{
    HEADING_LEVELS, KATANA_HEADING_1_SIZE_RATIO, KATANA_HEADING_2_PROGRESS,
    KATANA_HEADING_3_PROGRESS, KATANA_HEADING_4_PROGRESS, KATANA_HEADING_5_PROGRESS,
    KATANA_HEADING_6_PROGRESS, KucThemeBridge,
};
use katana_document_viewer::ViewerTypographyConfig;
use katana_ui_core::raster_host::{
    UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography as Baseline,
};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeSurfaceHost;

const BODY_FONT: f32 = 14.0;
const BODY_HEIGHT: f32 = 21.0;
const BODY_BASELINE: f32 = 12.5;
const HEADING_DELTA: f32 = KATANA_HEADING_1_SIZE_RATIO - 1.0;
const DEFAULT_HEADINGS: [(f32, f32); HEADING_LEVELS] = [
    (31.5, 18.5),
    (30.0, 17.5),
    (28.0, 16.5),
    (26.5, 15.5),
    (24.5, 14.5),
    (23.0, 13.5),
];
const LEVELS: [u8; HEADING_LEVELS] = [1, 2, 3, 4, 5, 6];

impl KucThemeBridge {
    pub(crate) fn body_line_height(typography: ViewerTypographyConfig) -> f32 {
        BODY_HEIGHT * f32::from(typography.preview_font_size) / BODY_FONT
    }

    pub(super) fn heading_sizes(body: f32, delta: f32) -> [f32; HEADING_LEVELS] {
        [
            body * KATANA_HEADING_1_SIZE_RATIO,
            body + delta * KATANA_HEADING_2_PROGRESS,
            body + delta * KATANA_HEADING_3_PROGRESS,
            body + delta * KATANA_HEADING_4_PROGRESS,
            body + delta * KATANA_HEADING_5_PROGRESS,
            body + delta * KATANA_HEADING_6_PROGRESS,
        ]
    }

    fn assemble_typography(
        body: Baseline,
        [title, second, third, fourth, fifth, sixth]: [Baseline; HEADING_LEVELS],
    ) -> UiTreeDocumentTypography {
        UiTreeDocumentTypography::new()
            .with_body_baseline(body)
            .with_heading_1_baseline(title)
            .with_heading_2_baseline(second)
            .with_heading_3_baseline(third)
            .with_heading_4_baseline(fourth)
            .with_heading_5_baseline(fifth)
            .with_heading_6_baseline(sixth)
    }

    pub(crate) fn document_typography(
        typography: ViewerTypographyConfig,
    ) -> UiTreeDocumentTypography {
        let size = f32::from(typography.preview_font_size);
        let scale = size / BODY_FONT;
        let sizes = Self::heading_sizes(size, size * HEADING_DELTA);
        let body = Baseline::new(
            size,
            Self::body_line_height(typography),
            BODY_BASELINE * scale,
        );
        let headings = std::array::from_fn(|index| {
            let (height, baseline) = DEFAULT_HEADINGS[index];
            Baseline::new(sizes[index], height * scale, baseline * scale)
        });
        Self::assemble_typography(body, headings)
    }

    pub(crate) fn try_document_typography(
        typography: ViewerTypographyConfig,
    ) -> Result<UiTreeDocumentTypography, String> {
        let size = f32::from(typography.preview_font_size);
        let sizes = Self::measured_heading_sizes(size);
        let measured = Self::measured_viewer_typography(typography)?;
        let body = Baseline::new(
            size,
            measured.plan.body_row_height(),
            measured.body_baseline,
        );
        let headings = std::array::from_fn(|index| {
            Baseline::new(
                sizes[index],
                measured.plan.heading_row_height(LEVELS[index]),
                measured.heading_baselines[index],
            )
        });
        Ok(Self::assemble_typography(body, headings))
    }

    pub(super) fn measured_heading_sizes(size: f32) -> [f32; HEADING_LEVELS] {
        Self::heading_sizes(size, size * KATANA_HEADING_1_SIZE_RATIO - size)
    }

    #[cfg(test)]
    pub(crate) fn document_host(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
    ) -> UiTreeSurfaceHost {
        Self::document_host_for_surface(theme, typography, false)
    }

    pub(crate) fn document_host_for_surface(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
        export_surface: bool,
    ) -> UiTreeSurfaceHost {
        /* WHY: export role は KUC 自身が KDV export と同じ compact metrics を持つ。 interactive 用 baseline override を重ねると独立 export reference とずれるため分離する。 */
        let document_typography = if export_surface {
            UiTreeDocumentTypography::new()
        } else {
            Self::document_typography(typography)
        };
        UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
            theme,
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
            document_typography,
        )
    }

    #[cfg(test)]
    pub(crate) fn try_document_host(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
    ) -> Result<UiTreeSurfaceHost, String> {
        Ok(
            UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
                theme,
                Self::katana_text_raster_config(),
                Self::katana_text_face_selection(),
                Self::try_document_typography(typography)?,
            ),
        )
    }

    pub(crate) fn document_host_with_typography(
        theme: ThemeSnapshot,
        document_typography: UiTreeDocumentTypography,
    ) -> UiTreeSurfaceHost {
        UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
            theme,
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
            document_typography,
        )
    }
}
