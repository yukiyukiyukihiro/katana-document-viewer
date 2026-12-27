use crate::diagnostics::KdvLintError;
use ignore::WalkBuilder;
use ignore::gitignore::GitignoreBuilder;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

fn read_error(path: &Path, source: Error) -> KdvLintError {
    KdvLintError::Read {
        path: path.to_owned(),
        source,
    }
}

impl super::WorkspaceModel {
    /* WHY: WalkBuilder は除外ファイルの I/O エラーを捨て、一部の規則だけを適用し得る。 */
    fn validate_filters(directory: &Path) -> Result<(), KdvLintError> {
        for name in [".ignore", ".gitignore"] {
            let path = directory.join(name);
            if !Self::entry_exists(&path)? {
                continue;
            }
            let mut builder = GitignoreBuilder::new(directory);
            if let Some(error) = builder.add(&path) {
                return Err(read_error(&path, Error::other(error)));
            }
            builder
                .build()
                .map_err(|error| read_error(&path, Error::other(error)))?;
        }
        Ok(())
    }

    pub(super) fn validate_parents(root: &Path, target: &Path) -> Result<(), KdvLintError> {
        for parent in target
            .ancestors()
            .skip(1)
            .take_while(|p| p.starts_with(root))
        {
            Self::validate_filters(parent)?;
        }
        Ok(())
    }

    /* WHY: リンク切れを任意入力の欠如と誤認すると、検査対象が黙って減ってしまう。 */
    pub(crate) fn entry_exists(path: &Path) -> Result<bool, KdvLintError> {
        match path.symlink_metadata() {
            Ok(_) => Ok(true),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
            Err(err) => Err(read_error(path, err)),
        }
    }

    pub(super) fn is_rust_file(path: &Path) -> Result<bool, KdvLintError> {
        if path.extension().is_none_or(|extension| extension != "rs") {
            return Ok(false);
        }
        Ok(path
            .metadata()
            .map_err(|err| read_error(path, err))?
            .is_file())
    }

    pub(super) fn rust_sources(root: &Path) -> Result<Vec<PathBuf>, KdvLintError> {
        let mut paths = Vec::new();
        if !Self::entry_exists(root)? {
            return Ok(paths);
        }
        if !root
            .metadata()
            .map_err(|err| read_error(root, err))?
            .is_dir()
        {
            return Err(read_error(root, ErrorKind::NotADirectory.into()));
        }
        for entry in WalkBuilder::new(root).standard_filters(true).build() {
            let entry = entry.map_err(|err| read_error(root, Error::other(err)))?;
            if let Some(error) = entry.error() {
                return Err(read_error(entry.path(), Error::other(error.to_string())));
            }
            if entry.file_type().is_some_and(|kind| kind.is_dir()) {
                Self::validate_filters(entry.path())?;
            } else if Self::is_rust_file(entry.path())? {
                paths.push(entry.into_path());
            }
        }
        paths.sort();
        Ok(paths)
    }
}
