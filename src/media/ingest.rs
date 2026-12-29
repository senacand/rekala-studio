// SPDX-License-Identifier: MPL-2.0
//! Keep the source open from inspection through publication. The common
//! case (an unused name) hashes the exact buffers written to a private file.
//! Reimports compare bytes in place, without creating a second large file.
use super::*;
use std::io::{ErrorKind, Seek};

const CHUNK: usize = 1024 * 1024;

pub(crate) struct Input {
    path: PathBuf,
    reader: File,
    before: fs::Metadata,
    #[cfg(target_os = "linux")]
    watch: Option<rustix::fd::OwnedFd>,
}

impl Input {
    pub fn open(path: &Path) -> Result<Self> {
        ensure!(path.is_file(), "Choose an existing media file");
        let mut options = File::options();
        options.read(true);
        // Allow the probe and other readers. Windows defers the final
        // write timestamp until the last writer closes, so deny writers
        // and replacement while the file is being inspected and copied.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_SHARE_READ: u32 = 1;
            options.share_mode(FILE_SHARE_READ);
        }
        let reader = options.open(path).with_context(|| {
            format!(
                "Cannot read {}. Wait for any writes to finish and try again",
                path.display()
            )
        })?;
        #[cfg(target_os = "linux")]
        let watch = watch_input(path).ok();
        let before = reader.metadata()?;
        Ok(Self {
            path: path.to_owned(),
            reader,
            before,
            #[cfg(target_os = "linux")]
            watch,
        })
    }

    /// Stream from the same handle held by the import guard.
    pub(crate) fn reader(&mut self) -> &mut File {
        &mut self.reader
    }
    pub fn verify(&self) -> Result<()> {
        #[cfg(target_os = "linux")]
        if let Some(watch) = &self.watch {
            // No matching events is the only success case. A write, move,
            // queue overflow or lost watch invalidates this import.
            let mut buf = [0_u8; 512];
            ensure!(
                matches!(
                    rustix::io::read(watch, &mut buf[..]),
                    Err(rustix::io::Errno::AGAIN)
                ),
                "Media changed during import"
            );
        }
        for now in [self.reader.metadata()?, self.path.metadata()?] {
            ensure!(
                now.is_file()
                    && self.before.len() == now.len()
                    && self.before.modified()? == now.modified()?
                    && same_version(&self.before, &now),
                "Media changed during import"
            );
        }
        Ok(())
    }

    pub(super) fn checksum(&mut self, report: &dyn Fn(usize) -> Result<()>) -> Result<String> {
        self.reader.rewind()?;
        let len = self.before.len();
        let value = transfer(
            &mut self.reader,
            len,
            &mut |bytes| report((bytes.saturating_mul(100) / len.max(1)) as usize),
            |_| Ok(true),
        )?
        .context("Incomplete file read")?;
        self.verify()?;
        self.reader.rewind()?;
        Ok(value)
    }

    fn verify_content(&mut self, expected: &str, report: &dyn Fn(usize) -> Result<()>) -> Result<()> {
        self.verify()?;
        // Linux can refuse new watches if the account's watch quota is
        // exhausted. Only in that case pay for another cancellable read.
        #[cfg(target_os = "linux")]
        if self.watch.is_none() {
            self.reader.rewind()?;
            let check = transfer(&mut self.reader, self.before.len(), &mut |_| report(99), |_| {
                Ok(true)
            })?;
            ensure!(check.as_deref() == Some(expected), "Media changed during import");
            self.verify()?;
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (expected, report);
        Ok(())
    }

    pub fn store(
        mut self,
        bucket: &Path,
        stem: &str,
        report: &dyn Fn(usize) -> Result<()>,
    ) -> Result<(String, String)> {
        let ext = extension(&self.path);
        let mut percent = 10;
        let mut progress = |bytes: u64| {
            let done = bytes.saturating_mul(88) / self.before.len().max(1);
            percent = percent.max(10 + done.min(88) as usize);
            report(percent)
        };
        for number in 0..1000 {
            progress(0)?;
            let name = if number == 0 {
                format!("{stem}.{ext}")
            } else {
                format!("{stem} {number}.{ext}")
            };
            let dest = bucket.join(&name);
            let existing = match fs::symlink_metadata(&dest) {
                Ok(meta) if !meta.is_file() || meta.len() != self.before.len() => continue,
                Ok(_) => true,
                Err(e) if e.kind() == ErrorKind::NotFound => false,
                Err(e) => return Err(e.into()),
            };
            if existing {
                let same = self.path.canonicalize()? == dest.canonicalize()?;
                let mut existing = if same { None } else { Some(Self::open(&dest)?) };
                let mut compare = vec![0u8; if same { 0 } else { CHUNK }];
                let digest = transfer(&mut self.reader, self.before.len(), &mut progress, |chunk| {
                    let Some(other) = &mut existing else {
                        return Ok(true);
                    };
                    let bytes = compare
                        .get_mut(..chunk.len())
                        .context("Invalid comparison buffer")?;
                    other.reader.read_exact(bytes)?;
                    Ok(chunk == bytes)
                })?;
                let Some(digest) = digest else {
                    self.reader.rewind()?;
                    continue;
                };
                report(99)?;
                self.verify_content(&digest, report)?;
                if let Some(mut other) = existing {
                    other.verify_content(&digest, report)?;
                }
                return Ok((name, digest));
            }
            let mut staged = tempfile::NamedTempFile::new_in(bucket)?;
            let digest = transfer(&mut self.reader, self.before.len(), &mut progress, |chunk| {
                staged.write_all(chunk)?;
                Ok(true)
            })?
            .context("Incomplete media copy")?;
            staged.flush()?;
            report(99)?;
            self.verify_content(&digest, report)?;
            ensure!(
                staged.as_file().metadata()?.len() == self.before.len(),
                "Incomplete media copy"
            );
            // PersistError owns the temporary file. Drop it immediately even
            // when the caller keeps the error around for later display.
            staged.persist_noclobber(&dest).map_err(|failure| failure.error)?;
            return Ok((name, digest));
        }
        bail!("Choose a different file name")
    }
}

// Capture changes from before the media probe until the last chunk is
// verified. inotify is local, per file, and closes when the handle drops.
#[cfg(target_os = "linux")]
fn watch_input(path: &Path) -> rustix::io::Result<rustix::fd::OwnedFd> {
    use rustix::fs::inotify::{self, CreateFlags, WatchFlags as W};
    let fd = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
    inotify::add_watch(
        &fd,
        path,
        W::MODIFY | W::CLOSE_WRITE | W::ATTRIB | W::DELETE_SELF | W::MOVE_SELF,
    )?;
    Ok(fd)
}

// An open handle keeps addressing the original file even when a writer
// replaces its path. ctime catches same-size writes with restored mtime.
#[cfg(unix)]
fn same_version(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.dev() == b.dev() && a.ino() == b.ino() && a.ctime() == b.ctime() && a.ctime_nsec() == b.ctime_nsec()
}
#[cfg(not(unix))]
fn same_version(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    a.created().ok() == b.created().ok()
}

/// None means an existing file differs. Cancellation and I/O errors always
/// leave the staged file unpublished.
fn transfer(
    reader: &mut impl Read,
    expected: u64,
    report: &mut impl FnMut(u64) -> Result<()>,
    mut accept: impl FnMut(&[u8]) -> Result<bool>,
) -> Result<Option<String>> {
    let mut bytes = vec![0u8; CHUNK];
    let mut count = 0u64;
    let mut sha = Sha256::new();
    loop {
        let used = reader.read(&mut bytes)?;
        if used == 0 {
            break;
        }
        count = count.saturating_add(used as u64);
        ensure!(count <= expected, "Media changed during import");
        let chunk = bytes.get(..used).context("Invalid media read size")?;
        if !accept(chunk)? {
            return Ok(None);
        }
        sha.update(chunk);
        report(count)?;
    }
    ensure!(count == expected, "Media changed during import");
    Ok(Some(format!("{:x}", sha.finalize())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn one_read_progress_and_same_size_collisions() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let input = dir.path().join("sample.mp4");
        let bucket = dir.path().join("video");
        fs::create_dir(&bucket)?;
        let content = vec![19; CHUNK * 3 + 7];
        fs::write(&input, &content)?;
        let last = Cell::new(0);
        let reports = Cell::new(0);
        let copy = |path: &Path| {
            Input::open(path)?.store(&bucket, "sample", &|value| {
                ensure!(value >= last.get(), "Progress went backwards");
                last.set(value);
                reports.set(reports.get() + 1);
                Ok(())
            })
        };
        let first = copy(&input)?;
        assert_eq!(first.0, "sample.mp4");
        assert_eq!(first.1, digest(&input)?);
        assert_eq!(reports.get(), 6);
        assert_eq!(last.get(), 99);
        last.set(0);
        assert_eq!(copy(&input)?, first);
        last.set(0);
        assert_eq!(copy(&bucket.join(&first.0))?, first);
        assert_eq!(fs::read_dir(&bucket)?.count(), 1);
        fs::write(&input, vec![42; content.len()])?;
        last.set(0);
        let other = copy(&input)?;
        assert_eq!(other.0, "sample 1.mp4");
        assert_ne!(first.1, other.1);
        assert_eq!(fs::read(bucket.join(&first.0))?, content);
        assert_eq!(other.1, digest(&bucket.join(&other.0))?);
        Ok(())
    }

    #[test]
    fn cancellation_removes_staged_bytes_even_at_the_commit_boundary() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let input = dir.path().join("source.mp4");
        fs::write(&input, vec![16; 2 * CHUNK])?;
        for stop in [10, 50, 99] {
            let result = Input::open(&input)?.store(dir.path(), "out", &|value| {
                ensure!(value < stop, "Cancelled");
                Ok(())
            });
            assert!(result.is_err());
            assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn when_watches_are_unavailable_verify_the_bytes_and_still_allow_cancellation() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("sample.mp4");
        fs::write(&path, vec![2; CHUNK + 1])?;
        let mut input = Input::open(&path)?;
        input.watch = None;
        let hash = digest(&path)?;
        input.verify_content(&hash, &|_| Ok(()))?;
        assert!(input.verify_content("wrong", &|_| Ok(())).is_err());
        assert!(
            input
                .verify_content(&hash, &|_| anyhow::bail!("Cancelled"))
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn changed_length_or_writer_never_publishes_mixed_content() -> Result<()> {
        for size in [1, 3] {
            assert!(transfer(&mut &[0, 1][..], size, &mut |_| Ok(()), |_| Ok(true)).is_err());
        }
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("input.mp4");
        fs::write(&path, vec![3; CHUNK + 1])?;
        let changed = Cell::new(false);
        let result = Input::open(&path)?.store(dir.path(), "copy", &|value| {
            if value == 99 {
                changed.set(fs::write(&path, vec![4; CHUNK + 1]).is_ok());
            }
            Ok(())
        });
        if changed.get() {
            assert!(result.is_err());
            assert!(!dir.path().join("copy.mp4").exists());
        } else {
            let (name, hash) = result?;
            assert_eq!(hash, digest(&dir.path().join(name))?);
        }
        Ok(())
    }

    #[test]
    fn publication_never_replaces_a_racing_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("input.mp4");
        let dest = dir.path().join("clip.mp4");
        fs::write(&path, b"to import")?;
        let result = Input::open(&path)?.store(dir.path(), "clip", &|percent| {
            if percent == 99 {
                fs::write(&dest, b"keep me")?;
            }
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&dest)?, b"keep me");
        assert_eq!(fs::read_dir(dir.path())?.count(), 2);
        Ok(())
    }
}
