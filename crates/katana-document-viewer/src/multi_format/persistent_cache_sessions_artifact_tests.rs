use super::{CachedPage, cache, key, page};
use crate::multi_format::PdfRenderedPage;
use std::fs;

pub(super) fn assert_saved_page_format() -> super::TestResult {
    let (_root, cache) = cache()?;
    let key = key(0, 1.0);
    let value = page(0, 1.0, 1, 1);
    CachedPage::save(&cache, &key, &value)?;
    let bytes = fs::read(cache.directory().join(&key))?;
    /* WHY: 実装と別に保存形式を固定し、読出し時のフレーム境界と生のRGBAも照合する。 */
    const V1_HEADER: usize = 72;
    const PREFIX: usize = size_of::<u64>();
    assert!(bytes.starts_with(b"KDVC0001"));
    let payload = &bytes[V1_HEADER..];
    assert_eq!(cache.load(&key)?.as_deref(), Some(payload));
    let metadata_len = usize::try_from(u64::from_le_bytes(payload[..PREFIX].try_into()?))?;
    let (metadata, rgba) = payload[PREFIX..].split_at(metadata_len);
    let decoded = serde_json::from_slice::<PdfRenderedPage>(metadata)?;
    assert_eq!(decoded.page_index, value.page_index);
    assert_eq!(rgba, value.surface.rgba);
    Ok(())
}
