// SPDX-License-Identifier: MPL-2.0
//! The project contains an opaque key and a display name. Only a file explicitly
//! chosen on this machine can mint a locator. A document, package or tool call
//! cannot grant itself access by specifying an absolute path.
use crate::{model::s, profile};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) fn record(root: &Path, project: &str, asset: &Value, write: bool) -> Result<PathBuf> {
    let base = directories::BaseDirs::new().context("Local profile unavailable")?;
    locator(base.data_local_dir(), root, project, asset, write)
}

fn locator(base: &Path, root: &Path, project: &str, asset: &Value, write: bool) -> Result<PathBuf> {
    if write {
        fs::create_dir_all(base)?;
    }
    let home = base.canonicalize()?.join(".rekala-studio-video");
    let folder = root.canonicalize()?;
    ensure!(
        !home.starts_with(&folder) && !folder.starts_with(&home),
        "Choose a separate project folder or use Copy to project"
    );
    if write {
        profile::private_dir(&home)?;
    } else {
        profile::check(&home)?;
    }
    let mut hash = Sha256::new();
    for part in [
        folder.as_os_str().as_encoded_bytes(),
        project.as_bytes(),
        s(asset, "id").as_bytes(),
        s(&asset["videoLink"], "key").as_bytes(),
    ] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    let path = home.join(format!("{:x}.path", hash.finalize()));
    profile::check(&path)?;
    Ok(path)
}

pub(super) fn remember(record: &Path, path: &Path) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(record.parent().context("Invalid media folder")?)?;
    let text = path.to_str().context("Choose a video with a Unicode path")?;
    ensure!(text.len() <= 131072, "Video path is too long");
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(record)
        .context("Could not remember this video. Try Copy to project")?;
    Ok(())
}

pub(super) fn restore(record: &Path) -> Result<PathBuf> {
    let md = record.symlink_metadata()?;
    ensure!(md.is_file() && md.len() <= 131072, "Invalid local video link");
    let path = PathBuf::from(fs::read_to_string(record)?);
    ensure!(path.is_absolute(), "Invalid local video path");
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_is_private_and_bound_to_project_asset_and_folder() -> Result<()> {
        let t = tempfile::tempdir()?;
        let base = t.path().join("profile");
        let root = t.path().join("project");
        let other = t.path().join("copy");
        fs::create_dir(&root)?;
        fs::create_dir(&other)?;
        let mut a = serde_json::json!({"id":"a","videoLink":{"key":"opaque"}});
        let file = locator(&base, &root, "one", &a, true)?;
        let target = t.path().canonicalize()?.join("source.mp4");
        remember(&file, &target)?;
        assert_eq!(restore(&file)?, target);
        assert!(remember(&file, &root).is_err());
        assert!(!locator(&base, &other, "one", &a, false)?.exists());
        assert!(!locator(&base, &root, "two", &a, false)?.exists());
        a["id"] = "b".into();
        assert!(!locator(&base, &root, "one", &a, false)?.exists());
        assert!(locator(&root, &root, "one", &a, true).is_err());
        Ok(())
    }
}
