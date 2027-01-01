use std::ops::Range;
pub(super) const KATANA_PREVIEW_CROP_MACOS_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top.png";
pub(super) const KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE: &str =
    "assets/reference/katana/preview_crops/sample-top-linux-x86_64.png";

pub(super) struct ReferenceSet {
    pub(super) preview: &'static str,
    pub(super) export: &'static str,
    pub(super) diagrams: &'static str,
    pub(super) tall: &'static str,
    pub(super) gantt_window: Range<usize>,
    pub(super) bottom_rows: Range<usize>,
}

const DEFAULT: ReferenceSet = ReferenceSet {
    preview: KATANA_PREVIEW_CROP_MACOS_REFERENCE,
    export: "assets/reference/katana/export_png/sample.png",
    diagrams: "assets/reference/katana/preview_crops/sample-diagrams-top.png",
    tall: "assets/reference/katana/preview_crops/sample-diagrams-tall.png",
    gantt_window: 2_400..2_630,
    bottom_rows: 2_568..2_584,
};

const LINUX: ReferenceSet = ReferenceSet {
    preview: KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE,
    export: "assets/reference/katana/export_png/sample-linux-x86_64.png",
    diagrams: "assets/reference/katana/preview_crops/sample-diagrams-top-linux.png",
    tall: "assets/reference/katana/preview_crops/sample-diagrams-tall-linux.png",
    gantt_window: 2_350..2_570,
    bottom_rows: 2_500..2_516,
};

/* WHY: 同じ KatanA でも描画環境と図の寸法によって後続の座標が変わるため、検査領域も撮影単位で選ぶ。 */
const LINUX_ARM64: ReferenceSet = ReferenceSet {
    preview: "assets/reference/katana/preview_crops/sample-top-linux-aarch64.png",
    export: "assets/reference/katana/export_png/sample-linux-aarch64.png",
    diagrams: "assets/reference/katana/preview_crops/sample-diagrams-top-linux-aarch64.png",
    tall: "assets/reference/katana/preview_crops/sample-diagrams-tall-linux-aarch64.png",
    gantt_window: 2_515..2_735,
    bottom_rows: 2_665..2_681,
};

pub(super) const REFERENCES: ReferenceSet =
    if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        LINUX_ARM64
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        LINUX
    } else if cfg!(target_os = "linux") {
        ReferenceSet {
            preview: DEFAULT.preview,
            export: DEFAULT.export,
            ..LINUX
        }
    } else {
        DEFAULT
    };

#[test]
fn independent_reference_inputs_are_pinned() -> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for &(path, expected) in PINNED_CAPTURES {
        let hash = Sha256::digest(std::fs::read(root.join(path))?);
        assert_eq!(
            expected,
            hash.iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            "{path}"
        );
    }
    if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        assert_eq!(REFERENCES.preview, LINUX_ARM64.preview);
        assert_eq!(REFERENCES.diagrams, LINUX_ARM64.diagrams);
        assert_eq!(REFERENCES.tall, LINUX_ARM64.tall);
        assert_eq!(REFERENCES.export, LINUX_ARM64.export);
    }
    assert_eq!(LINUX.gantt_window.len(), LINUX_ARM64.gantt_window.len());
    assert_eq!(LINUX.bottom_rows.len(), LINUX_ARM64.bottom_rows.len());
    Ok(())
}

const PINNED_CAPTURES: &[(&str, &str)] = &[
    (
        DEFAULT.export,
        "1247941c95ed01975115c19bdcd2b3cf293dec6daef8503c0b2ea3c6c3e24a96",
    ),
    (
        LINUX.export,
        "f2282792d75fa3a97c0097d52ea8a2f8fde86e0e2d72a1c7c0ef8376632f6ad6",
    ),
    (
        LINUX_ARM64.preview,
        "328eeba7dd8ae6c6de5827e481b69e5e1ce4e145af6fca564c9ac03220be9f35",
    ),
    (
        LINUX_ARM64.diagrams,
        "ba97f838cea0fa5cf533f320f9f21f9218d6ea8df7f410ad7941b912553d178f",
    ),
    (
        LINUX_ARM64.tall,
        "508341e8484c2fefaec0969ebc19339ab0899a99ae754da9eb66536f7d15b946",
    ),
    (
        LINUX_ARM64.export,
        "04a2e9e7aecdda196b0ecc2256bc3a9f80eca62c73d4b741dda3065182f5bf7b",
    ),
];
