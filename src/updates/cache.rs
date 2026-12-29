// SPDX-License-Identifier: MPL-2.0
//! Local, per-account update state. The signed file doubles as a high-water
//! mark for later checks. Its timestamp only schedules the next request.
use super::{
    CURRENT, Check, Prepared, Progress,
    feed::{self, Verified},
    installed, transfer,
};
use crate::profile;
use anyhow::{Context, Result, ensure};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(super) const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

pub(super) struct Cache {
    feed: PathBuf,
    setup: PathBuf,
    partial: PathBuf,
    _lock: File,
}

impl Cache {
    pub fn local() -> Result<Self> {
        let dirs = directories::BaseDirs::new().context("No local application data folder")?;
        let base = dirs.data_local_dir().canonicalize()?;
        ensure!(
            matches!(base.components().next(), Some(std::path::Component::Prefix(prefix))
            if matches!(prefix.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))),
            "Updates require a local application data folder"
        );
        let parent = base.join("Rekala Studio");
        profile::private_dir(&parent)?;
        Self::open(&parent.join("Updates"))
    }

    fn open(dir: &Path) -> Result<Self> {
        profile::private_dir(dir)?;
        let lock = dir.join("update.lock");
        let feed = dir.join("stable.json");
        let setup = dir.join("Rekala-Studio-Update.exe");
        let partial = dir.join("download.part");
        for path in [&feed, &setup, &lock, &partial] {
            profile::check(path)?;
        }
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .share_mode(0)
            .open(lock)
            .context("Another copy is checking for updates. Try again shortly.")?;
        // A worker may have stopped with the editor. Only the owner of the
        // exclusive lock can clean up this specific staging file.
        if partial.is_file() {
            fs::remove_file(&partial)?;
        }
        Ok(Self {
            feed,
            setup,
            partial,
            _lock: lock,
        })
    }

    fn saved(&self) -> Result<(Verified, Duration)> {
        let file = File::open(&self.feed)?;
        let age = file.metadata()?.modified()?.elapsed().unwrap_or(INTERVAL);
        let mut bytes = Vec::new();
        file.take(feed::LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        Ok((Verified::read(&bytes)?, INTERVAL.saturating_sub(age)))
    }

    pub fn check(&self, force: bool, progress: &Progress) -> Result<Check> {
        let saved = self.saved().ok();
        let (latest, refresh, warning) = if !force
            && let Some((cached, age)) = &saved
            && !age.is_zero()
        {
            (cached.clone(), *age, None)
        } else {
            let fetched = transfer::manifest().and_then(|data| {
                progress.check()?;
                let latest = Verified::read(&data)?;
                if let Some((cached, _)) = &saved {
                    cached.accepts(&latest)?;
                }
                crate::project_io::atomic_write(&self.feed, &data)
                    .context("Could not save update information")?;
                Ok(latest)
            });
            match (fetched, saved) {
                (Ok(verified), _) => (verified, INTERVAL, None),
                (Err(err), Some((cached, _))) => (cached, Duration::ZERO, Some(err.to_string())),
                (Err(err), None) => return Err(err),
            }
        };
        progress.check()?;
        let available = latest.newer_than(CURRENT)?;
        let installed = installed();
        let ready = installed
            && available
            && self.setup.is_file()
            && Prepared::verify(&self.setup, &latest, progress).is_ok();
        if installed && !available && self.setup.is_file() {
            // Setup may still hold the file on the first launch after an update.
            let _ = fs::remove_file(&self.setup);
        }
        Ok(Check {
            latest: available.then_some(latest),
            ready,
            refresh,
            warning,
        })
    }

    /// Check the accepted manifest again after taking the process lock.
    fn current(&self, expected: &Verified) -> Result<()> {
        ensure!(installed(), "Only the installed copy can run this update");
        ensure!(
            expected.newer_than(CURRENT)? && self.saved().is_ok_and(|(r, _)| r == *expected),
            "The available update changed. Check again."
        );
        Ok(())
    }

    pub fn download(&self, release: &Verified, progress: &Progress) -> Result<()> {
        self.current(release)?;
        if self.setup.is_file() && Prepared::verify(&self.setup, release, progress).is_ok() {
            return Ok(());
        }
        progress.check()?;
        self.stage(|out| transfer::download(release.installer(), out, progress))
    }

    fn stage(&self, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&self.partial)
            .context("Could not create a temporary download")?;
        let result = (|| {
            write(&mut out)?;
            out.flush()?;
            out.sync_all()?;
            drop(out);
            fs::rename(&self.partial, &self.setup).context("Could not save the verified update")
        })();
        if result.is_err() {
            let _ = fs::remove_file(&self.partial);
        }
        result
    }

    pub fn prepare(&self, release: &Verified, progress: &Progress) -> Result<Prepared> {
        self.current(release)?;
        Prepared::verify(&self.setup, release, progress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_the_previous_file_on_interruption_and_serializes_writers() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let cache = Cache::open(tmp.path())?;
        assert!(Cache::open(tmp.path()).is_err());
        cache.stage(|out| Ok(out.write_all(b"verified")?))?;
        assert!(
            cache
                .stage(|out| {
                    out.write_all(b"unfinished")?;
                    anyhow::bail!("test interruption");
                })
                .is_err()
        );
        assert_eq!(fs::read(&cache.setup)?, b"verified");
        assert!(!cache.partial.exists());
        fs::write(&cache.partial, b"leftover")?;
        drop(cache);
        let reopened = Cache::open(tmp.path())?;
        assert!(!reopened.partial.exists());
        Ok(())
    }
}
