#[cfg(test)]
use super::*;
#[cfg(test)]
use katana_markdown_model::DiagramKind;
#[cfg(test)]
use std::path::Path;

#[test]
fn poisoned_diagram_cache_rejects_access_without_affecting_other_caches() {
    let memory = Mutex::new(DiagramCacheMap::new());
    let interrupted = std::panic::catch_unwind(|| {
        let _guard = memory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        std::panic::resume_unwind(Box::new("interrupted diagram cache write"));
    });
    assert!(interrupted.is_err());
    assert!(memory.is_poisoned());
    assert!(lock_memory(&memory).is_none());
    let other = Mutex::new(DiagramCacheMap::new());
    assert!(lock_memory(&other).is_some());
}

#[test]
fn source_key_normalizes_line_endings() {
    let crlf = PreviewDiagramAssetCache::source_key(&DiagramKind::Mermaid, "graph\r\nA --> B\rC");
    let normalized =
        PreviewDiagramAssetCache::source_key(&DiagramKind::Mermaid, "graph\nA --> B\nC");

    assert_eq!(crlf, normalized);
}

#[test]
fn hash_stays_stable_for_same_input() {
    let first = PreviewDiagramAssetCache::hash("diagram source");
    let second = PreviewDiagramAssetCache::hash("diagram source");
    let different = PreviewDiagramAssetCache::hash("other source");

    assert_eq!(first, second);
    assert_ne!(first, different);
}

#[test]
fn is_svg_distinguishes_svg_payload() {
    assert!(PreviewDiagramAssetCache::is_svg(
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"><text>ok</text></svg>"
    ));
    assert!(!PreviewDiagramAssetCache::is_svg(
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"><text>missing close</text>"
    ));
    assert!(!PreviewDiagramAssetCache::is_svg(b"\xFF\xFE\xFD"));
}

#[test]
fn cache_cleanup_only_removes_files_and_tolerates_a_second_reader() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    let file = root.path().join("broken.svg");
    std::fs::write(&file, b"not an svg")?;
    PreviewDiagramAssetCache::remove_cache_file(root.path());
    assert_eq!(std::fs::read(&file)?, b"not an svg");
    PreviewDiagramAssetCache::remove_cache_file(&file);
    PreviewDiagramAssetCache::remove_cache_file(&file);
    assert!(!file.try_exists()?);
    assert!(root.path().is_dir());
    Ok(())
}

#[test]
fn temp_path_includes_original_file_name_suffix() {
    let path = Path::new("/tmp/kdv/diagram.svg");
    let temp = PreviewDiagramAssetCache::temp_path(path);

    assert!(
        temp.file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|name| name.starts_with("diagram.svg.tmp."))
    );
    assert_eq!(path.parent(), temp.parent());
}
