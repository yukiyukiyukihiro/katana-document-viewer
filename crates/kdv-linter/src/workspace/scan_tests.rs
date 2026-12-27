use super::WorkspaceModel;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn optional_source_directory_may_be_absent() -> TestResult {
    let root = tempfile::tempdir()?;
    assert!(WorkspaceModel::collect_rs_files(&root.path().join("absent"))?.is_empty());
    Ok(())
}

#[test]
fn invalid_ignore_file_cannot_change_the_scan_silently() -> TestResult {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join(".ignore"), b"unseen.rs\n\xff\n")?;
    fs::write(root.path().join("unseen.rs"), "pub struct Unseen;")?;
    let Err(error) = WorkspaceModel::collect_rs_files(root.path()) else {
        return Err("invalid ignore file changed the scan".into());
    };
    assert!(error.to_string().contains(".ignore"));
    Ok(())
}

#[test]
fn invalid_parent_filters_stop_workspace_loading() -> TestResult {
    let root = tempfile::tempdir()?;
    let directory = root.path().join("tools/kdv-storybook/src");
    fs::create_dir_all(&directory)?;
    fs::write(directory.join("story.rs"), "pub struct Story;")?;
    let path = root.path().join("tools/.ignore");
    fs::write(&path, b"story.rs\n\xff\n")?;
    let result = WorkspaceModel::load(root.path());
    assert!(matches!(result, Err(super::KdvLintError::Read { path: p, .. }) if p == path));
    Ok(())
}

#[test]
fn valid_ignore_file_still_controls_selection() -> TestResult {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join(".ignore"), "ignored.rs\n")?;
    fs::write(root.path().join("ignored.rs"), "intentionally ignored")?;
    let visible = root.path().join("visible.rs");
    fs::write(&visible, "pub struct Visible;")?;
    let files = WorkspaceModel::collect_rs_files(root.path())?;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path(), visible);
    Ok(())
}

#[test]
fn source_directory_replaced_by_a_file_is_an_error() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("src");
    fs::write(&path, "not a directory")?;
    let result = WorkspaceModel::collect_rs_files(&path);
    assert!(result.is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_broken_rust_link_must_not_be_skipped() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("broken.rs");
    std::os::unix::fs::symlink("absent", &path)?;
    let result = WorkspaceModel::collect_rs_files(root.path());
    assert!(matches!(result, Err(super::KdvLintError::Read { path: p, .. }) if p == path));
    Ok(())
}

#[cfg(unix)]
#[test]
fn unreadable_subtree_cannot_look_like_a_clean_scan() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir()?;
    let directory = root.path().join("inaccessible");
    fs::create_dir(&directory)?;
    fs::write(directory.join("hidden.rs"), "pub struct Hidden;")?;
    let original = fs::metadata(&directory)?.permissions();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000))?;
    let access = fs::read_dir(&directory);
    let result = WorkspaceModel::collect_rs_files(root.path());
    fs::set_permissions(&directory, original)?;
    match access {
        Ok(_) => assert_eq!(result?.len(), 1),
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
            let Err(blocked) = result else {
                return Err("linter ignored inaccessible directory".into());
            };
            assert!(blocked.to_string().contains("inaccessible"));
        }
    }
    Ok(())
}
