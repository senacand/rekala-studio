// SPDX-License-Identifier: MPL-2.0
//! Only the installed per-user application may launch setup. The updater has
//! no path, argument or command supplied by a project, feed, or MCP client.
use super::{CURRENT, Progress, feed::Verified, transfer};
use anyhow::{Context, Result, ensure};
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

const UNINSTALL: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{A587F94A-1580-458C-9B14-FC7E29BA8B8D}_is1";

/// A portable or unregistered copy can check for updates and open release
/// links. Never decide that it is installed just from its executable name.
pub fn installed() -> bool {
    let Ok(key) = windows_registry::CURRENT_USER.open(UNINSTALL) else {
        return false;
    };
    let (Ok(dir), Ok(version), Ok(exe)) = (
        key.get_string("InstallLocation"),
        key.get_string("DisplayVersion"),
        std::env::current_exe(),
    ) else {
        return false;
    };
    version == CURRENT && registered(&exe, Path::new(&dir))
}

fn registered(exe: &Path, dir: &Path) -> bool {
    if !dir.is_absolute() {
        return false;
    }
    matches!((exe.canonicalize(), dir.join("Rekala Studio.exe").canonicalize()),
        (Ok(running), Ok(registered)) if running == registered)
}

/// Keeps the verified image protected from writing and replacement until
/// CreateProcess has opened it. The UI checks for unsaved edits and active
/// jobs a second time before consuming this one-use capability.
pub struct Prepared {
    image: PathBuf,
    _locked: File,
}

impl Prepared {
    pub(super) fn verify(path: &Path, release: &Verified, progress: &Progress) -> Result<Self> {
        ensure!(release.newer_than(CURRENT)?, "This update is no longer needed");
        Self::checked_file(path, release.installer(), progress)
    }

    fn checked_file(path: &Path, expected: &super::feed::File, progress: &Progress) -> Result<Self> {
        crate::profile::check(path)?;
        let file = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(path)
            .context("The installer could not be opened. Download it again.")?;
        let metadata = file.metadata()?;
        ensure!(
            metadata.is_file() && metadata.len() == expected.size,
            "The installer size has changed"
        );
        transfer::copy_verified(expected, &file, std::io::sink(), progress)?;
        Ok(Self {
            image: path.to_owned(),
            _locked: file,
        })
    }

    pub fn launch(self) -> Result<()> {
        ensure!(
            installed(),
            "The installed copy has changed. Reopen Rekala Studio."
        );
        let folder = self.image.parent().context("Missing update folder")?;
        std::process::Command::new(&self.image)
            .current_dir(folder)
            .args([
                "/SP-",
                "/SILENT",
                "/NORESTART",
                concat!("/REKALAUPDATE=", env!("CARGO_PKG_VERSION")),
            ])
            .spawn()
            .context("Windows could not open the installer. Try again or download it from the website.")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    #[test]
    fn detects_portable_copies_and_holds_the_checked_image() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let exe = dir.path().join("Rekala Studio.exe");
        let data = b"test";
        std::fs::write(&exe, data)?;
        assert!(registered(&exe, dir.path()));
        let child = dir.path().join("portable");
        std::fs::create_dir(&child)?;
        let copy = child.join("Rekala Studio.exe");
        std::fs::copy(&exe, &copy)?;
        assert!(!registered(&copy, dir.path()));
        let file = super::super::feed::File {
            url: String::new(),
            size: 4,
            sha256: format!("{:x}", Sha256::digest(data)),
        };
        let state = Progress::default();
        let guard = Prepared::checked_file(&exe, &file, &state)?;
        assert!(std::fs::write(&exe, b"fake").is_err());
        assert!(std::fs::remove_file(&exe).is_err());
        drop(guard);
        std::fs::write(&exe, b"fake")?;
        assert!(Prepared::checked_file(&exe, &file, &state).is_err());
        Ok(())
    }
}
