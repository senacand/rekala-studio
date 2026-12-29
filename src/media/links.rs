// SPDX-License-Identifier: MPL-2.0
//! File locations and media versions. Only videos may link outside a project.
//! No path from a document is ever interpreted as an external location.
use super::{extension, formats, locations};
use crate::model::{Project, relative, resolve, s};
use anyhow::{Context, Result, ensure};
use parking_lot::RwLock;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{File, Metadata},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoImport {
    #[default]
    Link,
    Copy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaState {
    Ready,
    Offline,
    Changed,
}
impl MediaState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Offline => "Offline",
            Self::Changed => "File changed",
        }
    }
}

pub fn external(asset: &Value) -> bool {
    s(asset, "kind") == "video" && asset.get("videoLink").is_some()
}

pub fn file_label(asset: &Value) -> &str {
    if external(asset) {
        s(&asset["videoLink"], "name")
    } else {
        s(asset, "path")
    }
}

pub(crate) fn validate(asset: &Value) -> Result<()> {
    let Some(link) = asset.get("videoLink") else {
        relative(s(asset, "path"))?;
        return Ok(());
    };
    let key = s(link, "key");
    let name = s(link, "name");
    ensure!(
        external(asset)
            && asset.get("path").is_none()
            && key.len() == 32
            && key.bytes().all(|v| v.is_ascii_hexdigit())
            && name.len() <= 1024
            && !name.chars().any(char::is_control)
            && relative(name)?.components().count() == 1
            && formats::VIDEO.contains(&extension(Path::new(name)).as_str())
            && s(asset, "hash").is_empty()
            && !s(asset, "videoStamp").is_empty()
            && s(asset, "videoSample").len() == 64
            && s(asset, "videoSample").bytes().all(|v| v.is_ascii_hexdigit()),
        "Invalid video link. Relink the original video."
    );
    Ok(())
}

/// Sample at most 192 KiB. This is a change detector, never a security
/// decision, a deduplication key or a substitute for package checksums.
fn sample(path: &Path) -> Result<String> {
    const CHUNK: u64 = 65536;
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let mut hash = Sha256::new();
    hash.update(len.to_le_bytes());
    if len <= CHUNK * 3 {
        std::io::copy(&mut f.take(len), &mut hash)?;
    } else {
        for offset in [0, (len - CHUNK) / 2, len - CHUNK] {
            f.seek(SeekFrom::Start(offset))?;
            ensure!(
                std::io::copy(&mut (&mut f).take(CHUNK), &mut hash)? == CHUNK,
                "Video changed while reading"
            );
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stamp(SystemTime, u64, Revision);
#[cfg(unix)]
type Revision = (u64, u64, i64, i64);
#[cfg(not(unix))]
type Revision = Option<SystemTime>;
impl Stamp {
    fn read(md: &Metadata) -> Result<Self> {
        // Never persist machine-specific identities. They only invalidate
        // cached probes when a file is replaced with its old timestamp.
        #[cfg(unix)]
        let revision = {
            use std::os::unix::fs::MetadataExt;
            (md.dev(), md.ino(), md.ctime(), md.ctime_nsec())
        };
        #[cfg(not(unix))]
        let revision = md.created().ok();
        Ok(Self(md.modified()?, md.len(), revision))
    }
    fn key(self) -> String {
        let nanos = self.0.duration_since(SystemTime::UNIX_EPOCH).map_or_else(
            |e| format!("-{}", e.duration().as_nanos()),
            |d| d.as_nanos().to_string(),
        );
        format!("{}:{nanos}", self.1)
    }
}

pub(crate) fn fingerprint(asset: &mut Value, path: &Path) -> Result<()> {
    let stamp = Stamp::read(&path.metadata()?)?;
    asset["videoSample"] = json!(sample(path)?);
    asset["videoStamp"] = json!(stamp.key());
    ensure!(
        Stamp::read(&path.metadata()?)? == stamp,
        "Video changed during import"
    );
    Ok(())
}

#[derive(Debug, Default)]
struct Cache {
    locations: HashMap<(PathBuf, String, String, String), PathBuf>,
    samples: HashMap<PathBuf, (Stamp, String)>,
    copies: HashMap<PathBuf, (Stamp, String)>,
}

/// This cache is local to an open project and shared across render snapshots.
/// Updating it must not dirty the document or invalidate Undo.
#[derive(Clone, Debug, Default)]
pub(crate) struct MediaFiles(Arc<RwLock<Cache>>);
impl PartialEq for MediaFiles {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl MediaFiles {
    fn locate(&self, root: &Path, id: &str, asset: &Value) -> Result<PathBuf> {
        let key = (
            root.to_owned(),
            id.into(),
            s(asset, "id").into(),
            s(&asset["videoLink"], "key").into(),
        );
        if let Some(found) = self.0.read().locations.get(&key) {
            return Ok(found.clone());
        }
        validate(asset)?;
        let record = locations::record(root, id, asset, false)?;
        let path = locations::restore(&record)?;
        self.0.write().locations.insert(key, path.clone());
        Ok(path)
    }
    fn copy_matches(&self, file: &Path, stamp: Stamp, hash: &str) -> Option<bool> {
        let state = self.0.read();
        let (version, verified) = state.copies.get(file)?;
        (*version == stamp).then_some(verified == hash)
    }

    fn matches(&self, file: &Path, asset: &Value, stamp: Stamp) -> Result<bool> {
        let hash = s(asset, "hash");
        if s(asset, "kind") != "video" {
            // Managed files are verified by the background file watcher.
            return Ok(hash.len() != 64 || self.copy_matches(file, stamp, hash).unwrap_or(true));
        }
        let expected = s(asset, "videoSample");
        let moved_copy = hash.len() == 64 && !stamp_matches(asset, stamp);
        if expected.is_empty() || moved_copy {
            // Old copies have no sample. After moving a project the contents
            // may still match even if timestamps changed. Check the digest off
            // the editor thread and require verification before export.
            if let Some(same) = self.copy_matches(file, stamp, hash) {
                return Ok(same);
            }
            if expected.is_empty() {
                return Ok(true);
            }
        }
        let stamp_ok = moved_copy || stamp_matches(asset, stamp);
        if let Some((known, signature)) = self.0.read().samples.get(file)
            && *known == stamp
        {
            return Ok(*signature == expected && stamp_ok);
        }
        let signature = sample(file)?;
        let ok = signature == expected && stamp_ok;
        self.0.write().samples.insert(file.to_owned(), (stamp, signature));
        Ok(ok)
    }
}

pub(crate) fn current_stamp(asset: &Value, path: &Path) -> Result<bool> {
    Ok(Stamp::read(&path.metadata()?)?.key() == s(asset, "videoStamp"))
}

pub(crate) fn still_current(asset: &Value, path: &Path) -> Result<bool> {
    let stamp = Stamp::read(&path.metadata()?)?;
    Ok(stamp_matches(asset, stamp) && sample(path)? == s(asset, "videoSample"))
}

fn stamp_matches(asset: &Value, stamp: Stamp) -> bool {
    s(asset, "videoStamp").is_empty() || s(asset, "videoStamp") == stamp.key()
}

impl Project {
    /// Clear a prior sample on a deliberate relink, even when an editor
    /// overwrote a file in place and restored its old modification time.
    pub(super) fn forget_sample(&self, path: &Path) {
        self.media_files.0.write().samples.remove(path);
    }

    /// Last location for local recovery and overwrite protection. May no
    /// longer exist. Do not serialize or return it over the tool connection.
    pub fn expected_file(&self, root: &Path, asset: &Value) -> Result<PathBuf> {
        if external(asset) {
            self.media_files.locate(root, &self.id, asset)
        } else {
            Ok(root.canonicalize()?.join(relative(s(asset, "path"))?))
        }
    }
    /// Retrieve the current location for a user-initiated Reveal or Review.
    /// Playback and export must use asset_file, which also checks the version.
    pub fn asset_location(&self, root: &Path, asset: &Value) -> Result<PathBuf> {
        if !external(asset) {
            return resolve(root, s(asset, "path"));
        }
        let path = self
            .media_files
            .locate(root, &self.id, asset)
            .context("Video is offline. Choose Relink in Assets.")?;
        ensure!(
            path.is_file()
                && path.canonicalize()? == path
                && path.file_name().and_then(|v| v.to_str()) == Some(file_label(asset)),
            "Video is offline. Choose Relink in Assets."
        );
        Ok(path)
    }

    pub fn asset_file(&self, root: &Path, asset: &Value) -> Result<PathBuf> {
        let file = self.asset_location(root, asset)?;
        if super::recoverable(asset) {
            ensure!(
                self.media_files
                    .matches(&file, asset, Stamp::read(&file.metadata()?)?)?,
                "{} changed. Review the replacement in Assets.",
                file_label(asset)
            );
        }
        Ok(file)
    }

    /// Media with no disk dependency (for example an in-project material)
    /// does not appear in the missing files list.
    pub fn media_state(&self, root: &Path, asset: &Value) -> MediaState {
        if !super::recoverable(asset) {
            return MediaState::Ready;
        }
        let Ok(file) = self.asset_location(root, asset) else {
            return MediaState::Offline;
        };
        if crate::extensions::scripted(asset) && !s(asset, "hash").is_empty() {
            // Approval is independent of the cached media status. Re-read code
            // even when the size and modification time appear unchanged.
            return if file.metadata().is_ok_and(|m| m.len() <= 2 * 1024 * 1024)
                && super::digest(&file).is_ok_and(|h| h == s(asset, "hash"))
            {
                MediaState::Ready
            } else {
                MediaState::Changed
            };
        }
        let result = file
            .metadata()
            .map_err(anyhow::Error::from)
            .and_then(|md| self.media_files.matches(&file, asset, Stamp::read(&md)?));
        match result {
            Ok(true) => MediaState::Ready,
            Ok(false) => MediaState::Changed,
            Err(_) => MediaState::Offline,
        }
    }

    /// Called on media and export workers only. Verify each older copy once
    /// per file version. External videos never enter the full-checksum path.
    pub fn verify_managed(&self, root: &Path, asset: &Value) -> Result<()> {
        if !super::recoverable(asset) || s(asset, "hash").len() != 64 || crate::extensions::scripted(asset) {
            return Ok(());
        }
        let file = self.asset_location(root, asset)?;
        let stamp = Stamp::read(&file.metadata()?)?;
        if !s(asset, "videoSample").is_empty() && stamp_matches(asset, stamp) {
            return Ok(());
        }
        if self
            .media_files
            .copy_matches(&file, stamp, s(asset, "hash"))
            .is_some()
        {
            return Ok(());
        }
        let hash = super::digest(&file)?;
        ensure!(
            Stamp::read(&file.metadata()?)? == stamp,
            "Media changed during verification"
        );
        self.media_files.0.write().copies.insert(file, (stamp, hash));
        Ok(())
    }
}

/// A file picker can link an external source. Relative sources never need a
/// local record, including existing Assets/Video copies.
pub(super) fn point_to(asset: &mut Value, root: &Path, file: &Path) -> Result<Option<PathBuf>> {
    ensure!(s(asset, "kind") == "video", "Only video can be linked");
    let file = file.canonicalize()?;
    fingerprint(asset, &file)?;
    if let Ok(local) = file.strip_prefix(root.canonicalize()?) {
        let path = local
            .to_str()
            .context("Choose a video with a Unicode path")?
            .replace('\\', "/");
        ensure!(resolve(root, &path)? == file, "Invalid project video path");
        asset["path"] = json!(path);
        return Ok(None);
    }
    let name = file
        .file_name()
        .and_then(|x| x.to_str())
        .context("Invalid video file name")?;
    asset["videoLink"] = json!({"key":uuid::Uuid::new_v4().simple().to_string(), "name":name});
    validate(asset)?;
    Ok(Some(file))
}
