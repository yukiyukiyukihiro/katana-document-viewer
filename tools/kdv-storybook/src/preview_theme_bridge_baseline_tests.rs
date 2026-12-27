use super::KucThemeBridge;
use katana_document_viewer::ViewerTypographyConfig;

#[test]
fn body_uses_native_baseline_and_heading_displacement_is_counted_once() -> Result<(), String> {
    let mut rasterizer = KucThemeBridge::text_resources()
        .rasterizer_with_face_selection(KucThemeBridge::katana_text_face_selection());
    for preview_font_size in [14, 20] {
        let config = ViewerTypographyConfig { preview_font_size };
        let measured = KucThemeBridge::measured_viewer_typography(config)?;
        let body = f32::from(preview_font_size);
        let native = KucThemeBridge::measure_line(&mut rasterizer, body)?;
        assert_eq!(measured.body_baseline, native.baseline_px);
        let sizes = KucThemeBridge::measured_heading_sizes(body);
        for (index, size) in sizes.into_iter().enumerate() {
            let level = u8::try_from(index + 1).map_err(|error| error.to_string())?;
            let original = KucThemeBridge::measure_line(&mut rasterizer, size)?;
            let shift = measured.heading_shift(level);
            assert_eq!(
                measured.heading_baselines[index],
                original.baseline_px + shift
            );
        }
    }
    Ok(())
}
