// SPDX-License-Identifier: MPL-2.0
//! Autosave journals are separate from saved projects and their .bak files.
//! Workers only write unique temporary files. The editor decides whether a
//! completed snapshot still belongs to the open project before publishing it.
use crate::{editor::Editor, media::digest, model::Project};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime},
};
use tempfile::TempPath;

const IDLE: Duration = Duration::from_millis(1450);
const MAX_DELAY: Duration = Duration::from_secs(9);
#[derive(PartialEq, Eq, Debug)]
struct Stamp {
    bytes: u64,
    changed: SystemTime,
}
impl Stamp {
    fn of(path: &Path) -> Result<Self> {
        let file = path.symlink_metadata()?;
        ensure!(
            file.is_file() && !file.is_symlink() && file.len() <= 512 * 1024 * 1024,
            "Unexpected recovery file at {}",
            path.display()
        );
        Ok(Self {
            bytes: file.len(),
            changed: file.modified()?,
        })
    }
}
struct Published {
    stamp: Stamp,
    digest: String,
}
struct Staged {
    path: TempPath,
    digest: String,
}
struct Work {
    revision: u64,
    task: JoinHandle<Result<Staged>>,
}

fn stage(project: Arc<Project>, rev: u64, path: &Path, base: Option<String>) -> Result<Staged> {
    let mut value = project.encode(rev)?;
    if let Some(stamp) = base {
        value["_recoveryBase"] = serde_json::json!(stamp);
    }
    let data = serde_json::to_vec(&value)?;
    ensure!(data.len() <= 512 * 1024 * 1024, "Recovery file exceeds 512 MiB");
    let mut out = tempfile::Builder::new()
        .prefix(".mvrecover-")
        .tempfile_in(path.parent().context("Choose a project folder")?)?;
    out.write_all(&data)?;
    out.as_file().sync_all()?;
    Ok(Staged {
        path: out.into_temp_path(),
        digest: format!("{:x}", Sha256::digest(&data)),
    })
}
pub fn recovery_path(project: &Path) -> PathBuf {
    let mut name = project.as_os_str().to_owned();
    name.push(".recovery");
    name.into()
}

#[derive(Default)]
pub struct Recovery {
    file: Option<PathBuf>,
    pending: Option<Stamp>,
    conflict: Option<String>,
    own: Option<Published>,
    job: Option<Work>,
    stored: Option<u64>,
    observed: Option<u64>,
    changed: Option<Instant>,
    first: Option<Instant>,
    retry: Option<Instant>,
}
impl Recovery {
    pub fn attach(e: &Editor) -> Result<Self> {
        let Some(file) = &e.file else {
            return Ok(Self::default());
        };
        let path = recovery_path(file);
        let pending = if path.try_exists()? {
            Some(Stamp::of(&path)?)
        } else {
            None
        };
        Ok(Self {
            file: Some(path),
            pending,
            ..Self::default()
        })
    }
    pub fn has_previous(&self) -> bool {
        self.pending.is_some()
    }
    pub fn path(&self) -> Option<&Path> {
        self.file.as_deref()
    }
    fn previous(&self) -> Result<&Path> {
        let path = self.path().context("No recovery file")?;
        ensure!(
            self.pending.as_ref() == Some(&Stamp::of(path)?),
            "Recovery changed in another session. Reopen the project to review it."
        );
        Ok(path)
    }
    /// Restore is a normal, undoable edit. Loading a checkpoint never copies
    /// script grants from the saved or previous session.
    pub fn conflict(&self) -> bool {
        self.conflict.is_some()
    }
    pub fn restore(&mut self, e: &mut Editor) -> Result<bool> {
        self.restore_version(e, false)
    }
    pub fn restore_version(&mut self, e: &mut Editor, confirmed: bool) -> Result<bool> {
        let path = self.previous()?;
        ensure!(
            e.file.as_deref().map(recovery_path).as_deref() == Some(path),
            "This recovery belongs to a different file"
        );
        ensure!(
            !e.dirty(),
            "Save the current edits before restoring a previous session"
        );
        let current = e.file.as_deref().context("No saved project to compare")?;
        ensure!(
            Some(digest(current)?.as_str()) == e.saved_digest(),
            "The saved project has changed on disk. Reopen it to compare the versions."
        );
        let stamp = Stamp::of(path)?;
        let hash = digest(path)?;
        let (mut doc, rev) = Project::open(path)?;
        ensure!(doc.id == e.project.id, "This recovery belongs to another project");
        ensure!(
            stamp == Stamp::of(path)?,
            "Recovery changed while it was being read"
        );
        if doc.meta.get("_recoveryBase").and_then(serde_json::Value::as_str) != e.saved_digest()
            && !(confirmed && self.conflict.as_ref() == Some(&hash))
        {
            self.conflict = Some(hash);
            return Ok(false);
        }
        Arc::make_mut(&mut doc.meta)
            .as_object_mut()
            .context("Expected project data")?
            .remove("_recoveryBase");
        let old = e.project.clone();
        e.replace("Restore unsaved edits", Arc::new(doc), e.focus.clone())?;
        old.grants.clear();
        e.revision = e.revision.max(rev);
        self.pending = None;
        self.conflict = None;
        self.own = Some(Published { stamp, digest: hash });
        self.stored = Some(e.revision);
        Ok(true)
    }
    /// Choosing the saved project keeps the old recovery as a separate backup.
    pub fn archive(&mut self) -> Result<PathBuf> {
        let path = self.previous()?;
        let mut target = path.as_os_str().to_owned();
        target.push(format!(".{}.bak", crate::model::uid("previous")));
        let file = PathBuf::from(target);
        ensure!(!file.try_exists()?, "A backup already exists here");
        fs::rename(path, &file).context("Could not preserve the previous session")?;
        self.pending = None;
        self.conflict = None;
        Ok(file)
    }
    pub fn discard(&mut self) -> Result<()> {
        self.job = None;
        self.stored = None;
        self.first = None;
        self.observed = None;
        self.retry = None;
        if let (Some(path), Some(last)) = (&self.file, &self.own)
            && path.try_exists()?
        {
            ensure!(
                Stamp::of(path)? == last.stamp && digest(path)? == last.digest,
                "A different session changed the recovery file. Its edits have been preserved."
            );
            fs::remove_file(path).context(
                "Could not remove the recovery file. Close other programs using it and try again.",
            )?;
        }
        self.own = None;
        Ok(())
    }
    fn publish(&mut self, work: Work) -> Result<()> {
        let staged = work
            .task
            .join()
            .map_err(|_| anyhow::anyhow!("Recovery worker interrupted"))??;
        let path = self.file.as_ref().context("Project was closed")?;
        if let Some(last) = &self.own {
            ensure!(
                Stamp::of(path)? == last.stamp,
                "Autosave paused. The recovery file changed in another session."
            );
            staged.path.persist(path).context("Could not update recovery")?;
        } else {
            staged
                .path
                .persist_noclobber(path)
                .context("Could not create recovery. Check for another editing session.")?;
        }
        self.own = Some(Published {
            stamp: Stamp::of(path)?,
            digest: staged.digest,
        });
        self.stored = Some(work.revision);
        self.first = None;
        self.changed = None;
        Ok(())
    }
    /// Call on the owner thread. A deferred result is only allowed to replace
    /// our own checkpoint, never the user's project or a foreign recovery.
    pub fn poll(&mut self, e: &Editor) -> Result<Option<Duration>> {
        let now = Instant::now();
        if let Some(retry) = self.retry {
            if retry > now {
                return Ok(Some(retry - now));
            }
            self.retry = None;
        }
        let result = self.advance(e, now);
        if result.is_err() {
            self.retry = Some(now + Duration::from_secs(30));
        }
        result
    }
    fn advance(&mut self, e: &Editor, now: Instant) -> Result<Option<Duration>> {
        if self.has_previous() || self.file.is_none() {
            return Ok(None);
        }
        if e.file.as_deref().map(recovery_path) != self.file {
            *self = Self::default();
            return Ok(None);
        }
        if e.in_gesture() {
            return Ok(Some(IDLE));
        }
        if !e.dirty() {
            if self.job.is_some() || self.own.is_some() || self.observed.is_some() {
                self.discard()?;
            }
            return Ok(None);
        }
        if self.observed != Some(e.revision) {
            self.observed = Some(e.revision);
            self.changed = Some(now);
        }
        if let Some(job) = self.job.take() {
            if !job.task.is_finished() {
                self.job = Some(job);
                return Ok(Some(Duration::from_millis(100)));
            }
            self.publish(job)?;
        }
        if self.stored == Some(e.revision) {
            return Ok(None);
        }
        let due = (*self.changed.get_or_insert(now) + IDLE).min(*self.first.get_or_insert(now) + MAX_DELAY);
        if now < due {
            return Ok(Some(due - now));
        }
        self.begin(e)?;
        Ok(Some(Duration::from_millis(100)))
    }
    fn begin(&mut self, e: &Editor) -> Result<()> {
        let project = e.project.clone();
        let revision = e.revision;
        let target = self.file.clone().context("Project missing")?;
        let hash = e.saved_digest().map(str::to_owned);
        self.job = Some(Work {
            revision,
            task: std::thread::Builder::new()
                .name("Recovery".into())
                .spawn(move || stage(project, revision, &target, hash))?,
        });
        Ok(())
    }
    pub fn checkpoint(&mut self, e: &Editor) -> Result<()> {
        ensure!(
            !e.in_gesture()
                && e.dirty()
                && !self.has_previous()
                && e.file.as_deref().map(recovery_path) == self.file,
            "No recovery checkpoint available"
        );
        self.begin(e)?;
        let job = self.job.take().context("No recovery was started")?;
        self.publish(job)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Catalog;
    fn blank(path: &Path) -> Result<Editor> {
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.create(path, "First")?;
        Ok(e)
    }
    #[test]
    fn restore_as_edit_without_changing_saved_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut e = blank(dir.path())?;
        let file = e.file.clone().context("Test project")?;
        let saved = fs::read(&file)?;
        let layer = e.add("text", "Wide\nTitle", "", "", 0)?;
        let mut session = Recovery::attach(&e)?;
        session.checkpoint(&e)?;
        let mut next = Editor::empty(e.lib.clone());
        next.open(&file)?;
        let mut rescue = Recovery::attach(&next)?;
        assert!(rescue.has_previous());
        rescue.restore(&mut next)?;
        assert_eq!(
            next.scene()?.layer(&layer).context("Restored title")?.caption(),
            "Wide\nTitle"
        );
        assert!(next.dirty());
        assert_eq!(fs::read(&file)?, saved);
        next.undo()?;
        rescue.poll(&next)?;
        assert!(!next.dirty());
        assert!(!recovery_path(&file).exists());
        next.redo()?;
        rescue.checkpoint(&next)?;
        next.save()?;
        rescue.poll(&next)?;
        assert!(!recovery_path(&file).exists());
        assert_ne!(fs::read(&file)?, saved);
        Ok(())
    }
    #[test]
    fn undo_cancels_inflight_write() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut e = blank(dir.path())?;
        let mut r = Recovery::attach(&e)?;
        e.add("cube", "", "", "", 0)?;
        r.begin(&e)?;
        e.undo()?;
        r.poll(&e)?;
        assert!(r.job.is_none());
        assert!(!r.path().context("journal")?.exists());
        Ok(())
    }
    #[test]
    fn another_sessions_checkpoint_is_preserved() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut e = blank(dir.path())?;
        let mut r = Recovery::attach(&e)?;
        e.add("cube", "", "", "", 0)?;
        r.checkpoint(&e)?;
        let path = r.path().context("journal")?.to_owned();
        fs::write(&path, b"Foreign session")?;
        assert!(r.checkpoint(&e).is_err());
        assert!(r.discard().is_err());
        let mut next = Recovery::attach(&e)?;
        assert!(next.has_previous());
        assert!(next.restore(&mut e).is_err());
        let archived = next.archive()?;
        assert!(!path.exists());
        assert_eq!(fs::read(archived)?, b"Foreign session");
        Ok(())
    }
    #[test]
    fn restore_requires_confirmation_after_an_external_save() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut crashed = blank(dir.path())?;
        let path = crashed.file.clone().context("Project file")?;
        let mut journal = Recovery::attach(&crashed)?;
        let layer = crashed.add("cube", "Draft", "", "", 0)?;
        journal.checkpoint(&crashed)?;
        let mut other = Editor::empty(crashed.lib.clone());
        other.open(&path)?;
        other.add("sphere", "Second session", "", "", 0)?;
        other.save()?;
        let mut next = Editor::empty(other.lib.clone());
        next.open(&path)?;
        let mut recovered = Recovery::attach(&next)?;
        assert!(!recovered.restore(&mut next)?);
        assert!(recovered.conflict() && !next.dirty());
        assert!(!recovered.restore(&mut next)?);
        assert!(recovered.restore_version(&mut next, true)?);
        assert!(next.dirty() && next.scene()?.layer(&layer).is_some());
        assert!(Project::open(&path)?.0.find(&layer).is_none());
        next.undo()?;
        assert!(!next.dirty());
        Ok(())
    }
    #[test]
    fn previous_session_does_not_overwrite_current_edits() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut e = blank(dir.path())?;
        let mut a = Recovery::attach(&e)?;
        let mut b = Recovery::attach(&e)?;
        e.add("sphere", "", "", "", 0)?;
        a.checkpoint(&e)?;
        assert!(b.checkpoint(&e).is_err());
        a.discard()?;
        Ok(())
    }
}
