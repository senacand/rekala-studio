// SPDX-License-Identifier: MPL-2.0
//! Local-only state shared by the media locator, session mailbox and desktop updates.
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

pub(crate) fn check(path: &Path) -> Result<()> {
    let md = match path.symlink_metadata() {
        Ok(md) => md,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).context("Cannot inspect the local path"),
    };
    ensure!(!md.is_symlink(), "Local state cannot be redirected");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            md.file_attributes() & 0x400 == 0,
            "Local state cannot point at a reparse point"
        );
    }
    Ok(())
}

pub(crate) fn private_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    let result = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(path)
    };
    #[cfg(not(unix))]
    let result = fs::create_dir(path);
    if let Err(e) = result
        && e.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(e).context("Cannot create the private application folder");
    }
    check(path)?;
    let md = fs::symlink_metadata(path)?;
    ensure!(md.is_dir(), "Expected a local folder");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            md.mode() & 0o077 == 0,
            "This folder must be private to this account"
        );
    }
    Ok(())
}
