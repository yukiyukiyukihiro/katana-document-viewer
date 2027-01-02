use cosmic_text::FontSystem;

use crate::export_surface_font_assets::EXPORT_FALLBACK_FONTS;

pub(super) fn font_system_with_embedded_fallbacks() -> FontSystem {
    let mut font_system = FontSystem::new();
    let database = font_system.db_mut();
    for font in EXPORT_FALLBACK_FONTS {
        database.load_font_data(font.to_vec());
    }
    font_system
}
