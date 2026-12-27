use std::path::Path;

const HTML_MINIMUM_BYTES: usize = 512;
const RASTER_MINIMUM_BYTES: usize = 1024;

pub(crate) struct ReferenceArtifactPayload {
    pub(crate) relative_path: &'static str,
}

impl ReferenceArtifactPayload {
    pub(crate) const fn new(relative_path: &'static str) -> Self {
        Self { relative_path }
    }

    pub(crate) fn assert_valid(&self, root: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let path = root.join(self.relative_path);
        let bytes = std::fs::read(&path)?;
        self.assert_size(&bytes);
        self.assert_signature(&path, &bytes)
    }

    fn assert_size(&self, bytes: &[u8]) {
        assert!(
            bytes.len() >= self.minimum_size(),
            "KatanA reference artifact is too small to prove parity: {} bytes={} minimum={}",
            self.relative_path,
            bytes.len(),
            self.minimum_size()
        );
    }

    fn assert_signature(
        &self,
        path: &Path,
        bytes: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>> {
        match path.extension().and_then(std::ffi::OsStr::to_str) {
            Some("html") => self.assert_html(bytes)?,
            Some("pdf") => self.assert_starts_with(bytes, b"%PDF-", "PDF"),
            Some("png") => self.assert_starts_with(bytes, b"\x89PNG\r\n\x1a\n", "PNG"),
            Some(extension) => {
                return Err(format!(
                    "unsupported KatanA reference artifact extension `{}`: {}",
                    extension, self.relative_path
                )
                .into());
            }
            None => {
                return Err(format!(
                    "KatanA reference artifact has no extension: {}",
                    self.relative_path
                )
                .into());
            }
        }
        Ok(())
    }

    pub(crate) fn minimum_size(&self) -> usize {
        match Path::new(self.relative_path)
            .extension()
            .and_then(std::ffi::OsStr::to_str)
        {
            Some("html") => HTML_MINIMUM_BYTES,
            Some("pdf") => RASTER_MINIMUM_BYTES,
            Some("png") => RASTER_MINIMUM_BYTES,
            _ => 1,
        }
    }

    fn assert_html(&self, bytes: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(bytes).map_err(|_| {
            format!(
                "KatanA HTML reference artifact is not UTF-8: {}",
                self.relative_path
            )
        })?;
        assert!(
            text.trim_start().starts_with("<!doctype html>"),
            "KatanA HTML reference artifact must start with doctype: {}",
            self.relative_path
        );
        assert!(
            text.contains("data-kdv-export-style"),
            "KatanA HTML reference artifact must contain export style payload: {}",
            self.relative_path
        );
        Ok(())
    }

    pub(crate) fn assert_starts_with(&self, bytes: &[u8], signature: &[u8], label: &str) {
        assert!(
            bytes.starts_with(signature),
            "KatanA {label} reference artifact has invalid signature: {}",
            self.relative_path
        );
    }
}
