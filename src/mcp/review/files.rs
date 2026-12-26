// SPDX-License-Identifier: MPL-2.0
//! Local handoff files for clients that cannot consume inline media.
//! Review records own these files, including while a worker is finishing.
use anyhow::Result;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) struct ReviewFile {
    path: PathBuf,
    bytes: u64,
    digest: [u8; 32],
}

impl ReviewFile {
    pub(super) fn write(project: &Path, suffix: &'static str, data: &[u8]) -> Result<Self> {
        Self::create_in(&crate::link::review_dir(project)?, suffix, data)
    }

    fn create_in(dir: &Path, suffix: &'static str, data: &[u8]) -> Result<Self> {
        // A failed encoder or a full disk must not leave a partial handoff.
        let mut tmp = tempfile::Builder::new()
            .prefix("mvstudio-")
            .suffix(suffix)
            .tempfile_in(dir)?;
        tmp.write_all(data)?;
        tmp.flush()?;
        let (_, path) = tmp.keep()?;
        Ok(Self {
            path,
            bytes: data.len() as u64,
            digest: Sha256::digest(data).into(),
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ReviewFile {
    fn drop(&mut self) {
        // Do not remove a user's replacement or follow a redirected folder.
        // The private directory was constructed from a canonical profile path.
        let path = &self.path;
        if path.canonicalize().is_ok_and(|p| p == *path)
            && path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == self.bytes)
            && let Ok(data) = fs::read(path)
            && Sha256::digest(data)[..] == self.digest
        {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_only_the_original_review() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().canonicalize()?;
        let first = ReviewFile::create_in(&dir, ".jpg", b"Jpeg")?;
        let second = ReviewFile::create_in(&dir, ".wav", b"Wave")?;
        let a = first.path().to_owned();
        let b = second.path().to_owned();
        assert_eq!(fs::read(&a)?, b"Jpeg");
        assert_eq!(fs::read(&b)?, b"Wave");
        fs::write(&b, b"Edit")?;
        drop((first, second));
        assert!(!a.exists());
        assert_eq!(fs::read(&b)?, b"Edit");
        Ok(())
    }
}
