// SPDX-License-Identifier: MPL-2.0
//! Inspect media on the worker. A batch updates stable library IDs in a single
//! editor edit. A replacement waits for an explicit decision about that file.
use super::{Prepared, VideoImport, links};
use crate::{audio, clips, model::*};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Only a local file selection may grant new access outside the project.
#[derive(Clone, Copy)]
pub(crate) enum Origin {
    Picker,
    #[cfg(feature = "mcp")]
    Project,
    #[cfg(feature = "mcp")]
    Registered,
}
impl Origin {
    pub(crate) fn check(self, _root: &Path, path: &Path) -> Result<()> {
        if !matches!(self, Self::Picker) {
            ensure!(
                path.canonicalize()? == path,
                "The selected path changed. Choose the file again."
            );
        }
        #[cfg(feature = "mcp")]
        if matches!(self, Self::Project) {
            ensure!(path.starts_with(_root.canonicalize()?), "Select a project file");
        }
        Ok(())
    }
}

pub(crate) enum Request {
    Import(Vec<PathBuf>, VideoImport),
    Relink { id: String, path: PathBuf },
    FindMissing(PathBuf),
    Collect(Option<String>),
}

pub(crate) enum Change {
    Add(Prepared),
    Update { previous: Arc<Value>, next: Prepared },
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDetails {
    pub file: String,
    pub width: i32,
    pub height: i32,
    pub frames: i32,
    pub streams: usize,
    pub fps: f64,
}
impl FileDetails {
    fn of(asset: &Value) -> Self {
        let label = links::file_label(asset);
        Self {
            file: label.rsplit(['/', '\\']).next().unwrap_or(label).into(),
            width: int(asset, "width", 0),
            height: int(asset, "height", 0),
            frames: int(asset, "frames", 0),
            streams: clips::streams(asset),
            fps: n(asset, "sourceFps", 0.),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Replacement {
    pub asset: String,
    pub kind: String,
    #[serde(skip)]
    pub preview_path: PathBuf,
    pub old: FileDetails,
    pub new: FileDetails,
    pub uses: usize,
    pub missing_streams: usize,
}
impl Replacement {
    fn compare(doc: &Project, old: &Value, new: &Value, path: &Path) -> Self {
        let id = s(old, "id");
        let count = clips::streams(new);
        let missing_streams = doc
            .sources
            .iter()
            .flat_map(|sc| &sc.layers)
            .filter(|l| l.asset == id && audio::has_audio(doc, l) && audio::stream(l) >= count)
            .count();
        Self {
            asset: id.into(),
            kind: s(old, "kind").to_owned(),
            preview_path: path.to_owned(),
            old: FileDetails::of(old),
            new: FileDetails {
                file: path
                    .file_name()
                    .and_then(|v| v.to_str())
                    .unwrap_or("Selected file")
                    .into(),
                ..FileDetails::of(new)
            },
            uses: doc.uses(id),
            missing_streams,
        }
    }
}

pub(crate) struct Batch {
    pub title: &'static str,
    pub items: Vec<Change>,
    pub review: Option<Box<Replacement>>,
    pub unmatched: usize,
}

impl Batch {
    fn new(title: &'static str) -> Self {
        Self {
            title,
            items: vec![],
            review: None,
            unmatched: 0,
        }
    }
    pub fn apply(self, doc: &mut Project, root: &Path) -> Result<Vec<String>> {
        self.items
            .into_iter()
            .map(|item| match item {
                Change::Add(media) => media.register(doc, root),
                Change::Update { previous, mut next } => {
                    let id = s(&previous, "id");
                    let current = doc.asset(id).context("Asset removed during transfer")?;
                    for field in ["kind", "path", "videoLink", "videoSample", "videoStamp", "hash"] {
                        ensure!(
                            previous[field] == current[field],
                            "This file changed during the transfer. Try again."
                        );
                    }
                    if let Some(review) = &self.review {
                        let now = Replacement::compare(doc, current, &next.data, &review.preview_path);
                        ensure!(
                            review.uses == now.uses && review.missing_streams == now.missing_streams,
                            "The clips using this asset changed. Review the replacement again."
                        );
                    }
                    if s(current, "kind") != "video" {
                        ensure!(
                            next.original.is_none(),
                            "Only videos can use an external location"
                        );
                        doc.replace_library_file(id, next.data)?;
                        return Ok(id.into());
                    }
                    // A user may have renamed or filed it while the worker ran.
                    for field in ["id", "name", "folder"] {
                        if let Some(v) = current.get(field) {
                            next.data[field] = v.clone();
                        }
                    }
                    let path = match &next.original {
                        Some(path) => path.clone(),
                        None => resolve(root, s(&next.data, "path"))?,
                    };
                    ensure!(
                        path.is_file()
                            && path.canonicalize()? == path
                            && links::current_stamp(&next.data, &path)?,
                        "The selected video changed during review. Choose it again."
                    );
                    // Rechecking an unchanged source should not mint another
                    // private locator or turn a saved project into an edit.
                    if self.review.is_none() && doc.asset_file(root, current).is_ok_and(|file| file == path) {
                        return Ok(id.into());
                    }
                    next.bind(doc, root)?;
                    doc.forget_sample(&path);
                    let slot = doc
                        .assets
                        .iter_mut()
                        .find(|a| s(a, "id") == id)
                        .context("Missing video")?;
                    *slot = Arc::new(next.data);
                    Ok(id.into())
                }
            })
            .collect()
    }
}

fn asset(doc: &Project, id: &str) -> Result<Arc<Value>> {
    doc.assets
        .iter()
        .find(|a| s(a, "id") == id && recoverable(a))
        .cloned()
        .context("Select a file-backed asset")
}

pub fn recoverable(asset: &Value) -> bool {
    matches!(
        s(asset, "kind"),
        "video" | "audio" | "image" | "model" | "font" | "script" | "lut" | "look"
    )
}

use super::recovery;

impl Request {
    pub fn run(
        self,
        doc: &Project,
        root: &Path,
        origin: Origin,
        review: &dyn Fn(&Replacement) -> Result<()>,
        report: &dyn Fn(usize) -> Result<()>,
    ) -> Result<Batch> {
        let part =
            |i: usize, total: usize| move |done: usize| report(((i * 100 + done) / total.max(1)).min(99));
        match self {
            Self::Import(paths, mode) => {
                let mut batch = Batch::new("Import media");
                for (i, path) in paths.iter().enumerate() {
                    origin.check(root, path)?;
                    let file = super::prepare(path, root, mode, &part(i, paths.len()))
                        .with_context(|| format!("Import {}", path.display()))?;
                    origin.check(root, path)?;
                    if !matches!(origin, Origin::Picker) {
                        ensure!(file.original.is_none(), "Use a video in this project");
                    }
                    batch.items.push(Change::Add(file));
                }
                batch
                    .items
                    .sort_by_key(|item| matches!(item, Change::Add(f) if s(&f.data,"kind")=="material"));
                Ok(batch)
            }
            Self::Relink { id, path } => {
                let previous = asset(doc, &id)?;
                let mut batch = Batch::new("Relink files");
                let mut ask = |new: &Value| {
                    let info = Replacement::compare(doc, &previous, new, &path);
                    review(&info)?;
                    batch.review = Some(Box::new(info));
                    batch.title = "Replace file";
                    Ok(())
                };
                let next = recovery::candidate(root, &previous, &path, origin, report, &mut ask)?;
                batch.items.push(Change::Update { previous, next });
                Ok(batch)
            }
            Self::FindMissing(folder) => {
                origin.check(root, &folder)?;
                let folder = folder.canonicalize()?;
                ensure!(folder.is_dir(), "Choose the folder containing the moved files");
                let mut batch = Batch::new("Relink files");
                for (i, previous) in doc.assets.iter().enumerate() {
                    let progress = part(i, doc.assets.len());
                    progress(0)?;
                    if !recoverable(previous) || doc.asset_location(root, previous).is_ok() {
                        continue;
                    }
                    let file = FileDetails::of(previous).file;
                    let path = folder.join(relative(&file)?);
                    if path.canonicalize().is_ok_and(|canonical| canonical == path)
                        && let Ok(next) =
                            recovery::candidate(root, previous, &path, origin, &progress, &mut |_| {
                                anyhow::bail!("Different file")
                            })
                    {
                        batch.items.push(Change::Update {
                            previous: previous.clone(),
                            next,
                        });
                    } else {
                        batch.unmatched += 1;
                    }
                    progress(100)?;
                }
                ensure!(
                    !batch.items.is_empty(),
                    "No matching files found. Choose a file on each row to review a replacement."
                );
                Ok(batch)
            }
            Self::Collect(id) => {
                let assets = doc
                    .assets
                    .iter()
                    .filter(|v| links::external(v) && id.as_ref().is_none_or(|id| s(v, "id") == id))
                    .collect::<Vec<_>>();
                ensure!(!assets.is_empty(), "No external videos to collect");
                // Resolve every source first. Never switch a project to a partial collection.
                let files = assets
                    .iter()
                    .map(|a| {
                        doc.asset_file(root, a)
                            .with_context(|| format!("Relink {} before collecting", links::file_label(a)))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut batch = Batch::new("Collect videos");
                for (i, (previous, path)) in assets.iter().zip(&files).enumerate() {
                    let next = super::prepare(path, root, VideoImport::Copy, &part(i, files.len()))?;
                    ensure!(
                        next.data["videoSample"] == previous["videoSample"]
                            && links::still_current(previous, path)?,
                        "A video changed during collection. Review it before collecting."
                    );
                    batch.items.push(Change::Update {
                        previous: Arc::clone(previous),
                        next,
                    });
                }
                Ok(batch)
            }
        }
    }
}
