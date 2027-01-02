pub(crate) const EXPORT_FALLBACK_FONTS: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/export-fallback/Ubuntu-Light.ttf"),
    include_bytes!("../../assets/fonts/export-fallback/Hack-Regular.ttf"),
    include_bytes!("../../assets/fonts/export-fallback/NotoEmoji-Regular.ttf"),
    include_bytes!("../../assets/fonts/export-fallback/emoji-icon-font.ttf"),
];

#[test]
fn export_fallback_fonts_match_the_published_bytes_in_registration_order() {
    use sha2::{Digest, Sha256};

    let mut digest = Sha256::new();
    for font in EXPORT_FALLBACK_FONTS {
        /* WHY: 資産の境界も含め、連結したバイト列と登録順を固定する。 */
        digest.update((font.len() as u64).to_le_bytes());
        digest.update(font);
    }
    let actual = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    assert_eq!(
        actual,
        "d5d88f7199f913723ccc21ea6d03d1420895986a4e0b8d8aacf9b5e4dfbb29f4"
    );
}
