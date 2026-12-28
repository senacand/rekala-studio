// SPDX-License-Identifier: MPL-2.0
//! Discovery contract with tools/bridge/rekala_mcp.py. The project path is
//! a routing key, never a place to publish a session. Access follows the
//! current user's local profile. Other processes under that user are trusted.
use super::check;
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn directory(project: &Path) -> Result<PathBuf> {
    let dirs = directories::BaseDirs::new().context("Local profile unavailable for MCP")?;
    #[cfg(windows)]
    let base = dirs.data_local_dir().join("Rekala Studio MCP");
    #[cfg(not(windows))]
    let base = if crate::runtime::in_flatpak() {
        // Flatpak creates --persist folders itself and can give them mode
        // 0755. Create our own 0700 directory under the per-app XDG root.
        dirs.data_dir().join(".rekala-studio-mcp")
    } else {
        dirs.home_dir().join(".rekala-studio-mcp")
    };
    prepare(&base, project)
}

/// Review media must never be written next to a shared project. Use the
/// same account, project identity and directory checks as the live link.
pub fn review_dir(project: &Path) -> Result<PathBuf> {
    let mailbox = directory(&project.canonicalize()?)?;
    review_folder(&mailbox)
}

fn review_folder(mailbox: &Path) -> Result<PathBuf> {
    let dir = mailbox.join("reviews");
    private_dir(&dir)?;
    Ok(dir)
}

fn prepare(base: &Path, project: &Path) -> Result<PathBuf> {
    ensure!(project.is_dir(), "Select the project folder");
    let user = base
        .parent()
        .context("Invalid local MCP folder")?
        .canonicalize()?;
    #[cfg(windows)]
    ensure!(
        matches!(user.components().next(), Some(std::path::Component::Prefix(prefix))
            if matches!(prefix.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))),
        "MCP requires local application data"
    );
    let base = user.join(base.file_name().context("Invalid local MCP folder")?);
    ensure!(
        !base.starts_with(project) && !project.starts_with(&base),
        "Keep your project separate from the private MCP folder"
    );
    private_dir(&base)?;
    let folder = base.join(key(project)?);
    private_dir(&folder)?;
    Ok(folder)
}

fn private_dir(path: &Path) -> Result<()> {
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
        return Err(e).context("Cannot create the private MCP folder");
    }
    check(path)?;
    let md = fs::symlink_metadata(path)?;
    ensure!(md.is_dir(), "MCP requires a local folder");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            md.mode() & 0o077 == 0,
            "The MCP folder must be private to this account"
        );
    }
    Ok(())
}

// Rust canonicalize keeps Windows device prefixes. Python resolve removes them.
// Hash only the ordinary absolute UTF-8 path in both processes.
fn key(project: &Path) -> Result<String> {
    let path = project.to_str().context("MCP requires a Unicode project path")?;
    #[cfg(windows)]
    let path = windows_path(path);
    Ok(format!("{:x}", Sha256::digest(path.as_bytes())))
}

#[cfg(any(test, windows))]
fn windows_path(path: &str) -> std::borrow::Cow<'_, str> {
    if let Some(share) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}").into();
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_addresses_match_the_adapter() {
        assert_eq!(windows_path(r"\\?\C:\Edits\東京"), r"C:\Edits\東京");
        assert_eq!(
            windows_path(r"\\?\UNC\Host\Share\Project"),
            r"\\Host\Share\Project"
        );
        assert_eq!(windows_path(r"X:\Edits"), r"X:\Edits");
    }

    #[test]
    fn project_and_mailbox_are_disjoint() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let base = root.join("private");
        let a = root.join("A");
        let b = root.join("B");
        fs::create_dir(&a)?;
        fs::create_dir(&b)?;
        let first = prepare(&base, &a)?;
        assert!(first.is_dir() && first.starts_with(&base));
        let private = review_folder(&first)?;
        assert!(private.is_dir() && private.starts_with(&first));
        assert_eq!(review_folder(&first)?, private);
        let second = prepare(&base, &b)?;
        fs::write(second.join("reviews"), b"keep")?;
        assert!(review_folder(&second).is_err());
        assert_eq!(fs::read(second.join("reviews"))?, b"keep");
        assert_eq!(first, prepare(&base, &a)?);
        assert_ne!(first, prepare(&base, &b)?);
        assert!(prepare(&base, &root).is_err());
        assert!(prepare(&base, &first).is_err());
        assert_eq!(fs::read_dir(a)?.count(), 0);
        Ok(())
    }
}
