// SPDX-License-Identifier: MPL-2.0
//! Editor session and file lifecycle. See history for every mutation boundary.
//! Operations on project data live on Project, Source and Layer. Focus stores
//! the interactive selection and is carried through undo and redo.
mod camera;
mod commands;
mod focus;
mod history;
mod layers;
mod navigation;
mod properties;
mod selection;
#[cfg(test)]
mod tests;
use crate::{
    model::*,
    project_io::{project_file, project_new},
};
use anyhow::{Context, Result, ensure};
pub use focus::{Focus, MonitorQuality, Visit, Workspace};
use history::History;
pub use properties::edit_value;
pub use selection::Clipboard;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
pub struct Proposal {
    pub revision: u64,
    pub project: Arc<Project>,
    pub focus: Focus,
    pub report: Value,
    pub label: String,
}
pub struct Editor {
    pub lib: Arc<Catalog>,
    pub file: Option<PathBuf>,
    pub root: PathBuf,
    pub project: Arc<Project>,
    pub revision: u64,
    pub focus: Focus,
    pub clipboard: Clipboard,
    pub proposal: Option<(String, Proposal)>,
    pub epoch: u64,
    pub note: String,
    pub theme_light: bool,
    pub volume: f32,
    pub restore_volume: f32,
    pub last_guide: String,
    pub meters: Value,
    pub quality: MonitorQuality,
    pub guides: String,
    pub live: bool,
    pub auto_review: bool,
    pub mcp_visible: bool,
    pub video_import: crate::media::VideoImport,

    ranges: BTreeMap<String, [i32; 2]>,
    positions: BTreeMap<String, i32>,
    saved: Arc<Project>,
    stamp: Option<String>,

    history: History,
}
impl Editor {
    pub fn set_volume(&mut self, value: f32) {
        if self.volume > 0. {
            self.restore_volume = self.volume
        }
        self.volume = value.clamp(0., 1.);
        if self.volume > 0. {
            self.restore_volume = self.volume
        }
    }
    pub fn empty(lib: Arc<Catalog>) -> Self {
        let p = Arc::new(Project::blank("Untitled"));
        Self {
            lib,
            file: None,
            root: PathBuf::new(),
            project: p.clone(),
            revision: 0,
            focus: Focus::default(),
            clipboard: Clipboard::default(),
            proposal: None,
            epoch: 0,
            note: String::new(),
            theme_light: false,
            volume: 0.25,
            restore_volume: 0.25,
            last_guide: "Safe margins".into(),
            meters: Value::Null,
            quality: MonitorQuality::Auto,
            guides: String::new(),
            live: true,
            auto_review: false,
            mcp_visible: true,
            video_import: Default::default(),

            ranges: BTreeMap::new(),
            positions: BTreeMap::new(),
            saved: p,
            stamp: None,

            history: History::default(),
        }
    }
    pub(crate) fn saved_digest(&self) -> Option<&str> {
        self.stamp.as_deref()
    }
    pub fn is_open(&self) -> bool {
        self.file.is_some()
    }
    pub fn dirty(&self) -> bool {
        !Arc::ptr_eq(&self.saved, &self.project) && !self.project.same_snapshot(&self.saved)
    }
    pub fn active(&self) -> Option<&Source> {
        self.project.source(&self.focus.source)
    }
    pub fn scene(&self) -> Result<&Source> {
        self.active().context("Open a Scene or Set")
    }
    pub fn current(&self) -> Option<&Layer> {
        self.active()?.layer(self.focus.primary())
    }

    pub fn close(&mut self) {
        self.project.grants.clear();
        self.project = Arc::new(Project::blank("Untitled"));
        self.saved = self.project.clone();
        self.stamp = None;
        self.file = None;
        self.revision = 0;
        self.ranges.clear();
        self.positions.clear();
        self.root.clear();
        self.focus = Focus::default();

        self.history = History::default();
        self.clipboard = Default::default();
        self.proposal = None;
        self.epoch = self.epoch.wrapping_add(1);
    }
    pub fn open(&mut self, path: &Path) -> Result<()> {
        self.open_guarded(path, || Ok(()))
    }
    /// Validate and read everything before releasing the previous session's recovery record.
    pub fn open_guarded(&mut self, path: &Path, release: impl FnOnce() -> Result<()>) -> Result<()> {
        let file = project_file(path)?;
        let (project, revision) = Project::open(&file)?;
        let stamp = crate::media::digest(&file)?;
        let root = file.parent().context("No project folder")?.to_path_buf();
        release()?;
        self.close();
        self.file = Some(file);
        self.stamp = Some(stamp);
        self.root = root;
        self.project = Arc::new(project);
        self.saved = self.project.clone();
        self.revision = revision;
        self.focus.repair(&self.project);
        if self
            .active()
            .is_some_and(|s| s.layers.iter().any(|l| l.world()) && !s.layers.iter().any(|l| l.canvas()))
        {
            self.focus.workspace = Workspace::World
        }
        Ok(())
    }
    pub fn create(&mut self, parent: &Path, title: &str) -> Result<()> {
        let (file, _) = project_new(parent, title, &self.lib)?;
        self.open(&file)
    }
    pub fn save(&mut self) -> Result<()> {
        self.finish_gesture()?;
        let file = self.file.as_ref().context("Create a project first")?;
        if let Some(prev) = &self.stamp {
            ensure!(
                file.is_file() && *prev == crate::media::digest(file)?,
                "The project changed on disk. Save a copy before reloading."
            );
        }
        self.project.save(file, self.revision)?;
        self.history.end_typing();
        self.saved = self.project.clone();
        self.stamp = Some(crate::media::digest(file)?);
        self.note = format!("Saved · {}", crate::project_io::display_path(&self.root));
        Ok(())
    }

    pub fn details(&self) -> Value {
        json!({"title":self.project.title,"projectId":self.project.id,"revision":self.revision,"dirty":self.dirty(),"scene":self.focus.source,
            "frame":self.focus.time,"frames":self.active().map_or(0,|s|s.ticks),"fps":60,"outputRate":self.project.rate,
            "width":self.project.width,"height":self.project.height,"selection":self.focus.selected,"canUndo":self.can_undo(),"canRedo":self.can_redo()})
    }
}
