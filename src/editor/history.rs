// SPDX-License-Identifier: MPL-2.0
//! Transaction boundary for the desktop, CLI and MCP. Continuous gestures
//! sample from pointer-down. A command or a completed gesture commits once.
use super::*;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub(super) const HISTORY_LIMIT: usize = 120;
const TYPING_INTERVAL: Duration = Duration::from_millis(850);

#[derive(Clone)]
struct Snapshot {
    epoch: u64,
    label: String,
    data: Arc<Project>,
    focus: Focus,
}

#[derive(Default)]
pub(super) struct History {
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
    gesture: Option<Snapshot>,
    typing: Option<(String, Instant)>,
}

impl History {
    pub(super) fn end_typing(&mut self) {
        self.typing = None;
    }

    fn record(&mut self, before: Snapshot, field: Option<String>) {
        let join = self
            .typing
            .as_ref()
            .is_some_and(|(prev, time)| Some(prev) == field.as_ref() && time.elapsed() < TYPING_INTERVAL);
        // Merge before enforcing the limit. Pushing and immediately popping at
        // capacity would throw away an unrelated undo step.
        if !join {
            self.undo.push_back(before);
            if self.undo.len() > HISTORY_LIMIT {
                self.undo.pop_front();
            }
        }
        self.redo.clear();
        self.typing = field.map(|id| (id, Instant::now()));
    }
}

/// Full change bookkeeping belongs on commit, never on the pointer-move path.
fn finish_document(prev: &Project, origin: &Focus, doc: &mut Project, focus: &Focus) -> Result<()> {
    if prev.assets.len() > doc.assets.len() || prev.sources.len() > doc.sources.len() {
        doc.prune_collections();
    }
    // When the first edit is footage or sound, its measured duration owns the initial timeline.
    if let Some(old) = prev.source(&origin.source)
        && s(&prev.meta, "starterScene") == old.id
        && old.layers.len() == 1
        && old.ticks == 600
        && let Ok(scene) = doc.source_mut(&old.id)
        && scene
            .layers
            .iter()
            .any(|l| matches!(l.kind.as_str(), "video" | "scene" | "audio"))
    {
        Arc::make_mut(&mut scene.meta)["autoDuration"] = json!(true);
    }
    doc.auto_lengths()?;
    if let Some(old) = prev.source(&focus.source)
        && let Some(new) = doc.source(&focus.source)
        && !std::ptr::eq(old, new)
    {
        doc.source_mut(&focus.source)?.update_links(old)?;
    }
    if let Some(now) = doc.source(&focus.source)
        && prev.source(&focus.source).is_some_and(|old| {
            let cams = |sc: &Source| {
                sc.layers
                    .iter()
                    .filter(|l| l.kind == "camera")
                    .map(|r| (r.id.clone(), r.name.clone()))
                    .collect::<Vec<_>>()
            };
            old.layers.len() != now.layers.len() || cams(old) != cams(now)
        })
    {
        doc.source_mut(&focus.source)?.camera_choices();
    }

    Ok(())
}

impl Editor {
    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
    pub fn undo_label(&self) -> &str {
        self.history.undo.back().map_or("", |s| &s.label)
    }
    pub fn redo_label(&self) -> &str {
        self.history.redo.last().map_or("", |s| &s.label)
    }

    fn snapshot(&self, label: &str) -> Snapshot {
        Snapshot {
            epoch: self.epoch,
            data: self.project.clone(),
            focus: self.focus.clone(),
            label: label.into(),
        }
    }

    fn changed(&mut self) {
        self.proposal = None;
        self.revision = self.revision.saturating_add(1);
        self.epoch = self.epoch.wrapping_add(1);
        self.focus.repair(&self.project);
    }
    fn restore(&mut self, s: Snapshot) {
        self.project = s.data;
        self.focus = s.focus;
        self.focus.playing = false;
    }
    pub fn undo(&mut self) -> Result<()> {
        self.finish_gesture()?;
        let prev = self.history.undo.pop_back().context("Nothing to undo")?;
        self.history.redo.push(self.snapshot(&prev.label));
        self.history.end_typing();
        self.restore(prev);
        self.changed();
        Ok(())
    }
    pub fn redo(&mut self) -> Result<()> {
        self.finish_gesture()?;
        let next = self.history.redo.pop().context("Nothing to redo")?;
        self.history.undo.push_back(self.snapshot(&next.label));
        self.history.end_typing();
        self.restore(next);
        self.changed();
        Ok(())
    }

    /// Adopt an already prepared project (proposal, import or recovery).
    /// Do not reinterpret a reviewed snapshot using current selection defaults.
    pub fn replace(&mut self, label: &str, next: Arc<Project>, focus: Focus) -> Result<()> {
        self.commit(label, next, focus, None)
    }

    fn commit(&mut self, label: &str, next: Arc<Project>, focus: Focus, field: Option<String>) -> Result<()> {
        ensure!(!self.in_gesture(), "Complete the current drag first");
        next.validate()?;
        let changed = !self.project.same_snapshot(&next);
        if focus.source != self.focus.source {
            self.remember_position();
        }

        if changed {
            let before = self.snapshot(label);
            self.focus = focus;
            self.project = next;
            self.history.record(before, field);
            self.changed();
        } else {
            self.focus = focus;
            self.focus.repair(&self.project);
        }
        Ok(())
    }

    /// Only a fully validated candidate can affect the live project or history.
    pub fn edit<T>(
        &mut self,
        label: &str,
        op: impl FnOnce(&mut Project, &mut Focus, &Catalog) -> Result<T>,
    ) -> Result<T> {
        self.edit_inner(label, None, op)
    }

    fn edit_inner<T>(
        &mut self,
        label: &str,
        field: Option<String>,
        op: impl FnOnce(&mut Project, &mut Focus, &Catalog) -> Result<T>,
    ) -> Result<T> {
        ensure!(self.is_open(), "Open a project first");
        ensure!(!self.in_gesture(), "Complete the current drag first");
        let mut focus = self.focus.clone();
        let mut doc = self.project.as_ref().clone();
        let value = op(&mut doc, &mut focus, &self.lib)?;

        finish_document(&self.project, &self.focus, &mut doc, &focus)?;
        self.commit(label, Arc::new(doc), focus, field)?;
        Ok(value)
    }
    /// One typing burst is one history entry. Each change still advances the
    /// revision, keeping live previews, autosave and attached agents current.
    pub fn type_text(&mut self, id: &str, k: &str, text: &str) -> Result<()> {
        let field = format!("{id}.{k}");
        if self
            .scene()?
            .layer(id)
            .and_then(|l| l.prop(k))
            .is_some_and(|p| p.kind == "text" && p.track.text == text)
        {
            return Ok(());
        }

        self.edit_inner("Edit text", Some(field), |p, f, _| {
            p.source_mut(&f.source)?.layer_mut(id)?.set_text(k, text)
        })
    }

    pub fn begin_gesture(&mut self, label: &str) {
        self.focus.playing = false;
        if self.history.gesture.is_none() {
            self.history.gesture = Some(self.snapshot(label));
        }
    }
    pub fn in_gesture(&self) -> bool {
        self.history.gesture.is_some()
    }
    /// True only for edits produced since this pointer-down. The starting
    /// snapshot itself, cancelled drags and previous gestures are excluded.
    pub fn gesture_contains(&self, epoch: u64) -> bool {
        self.history.gesture.as_ref().is_some_and(|start| {
            let samples = self.epoch.wrapping_sub(start.epoch);
            (1..=samples).contains(&epoch.wrapping_sub(start.epoch))
        })
    }
    /// Re-evaluate from the mouse-down snapshot so distance and trimming never accumulate error.
    pub fn gesture(&mut self, op: impl FnOnce(&mut Project, &mut Focus) -> Result<()>) -> Result<()> {
        let start = self.history.gesture.as_ref().context("No active drag")?;
        let mut doc = start.data.as_ref().clone();
        let mut focus = start.focus.clone();
        op(&mut doc, &mut focus)?;
        doc.validate_drag(&start.data)?;
        if !doc.same_snapshot(&self.project) {
            self.project = Arc::new(doc);
            self.epoch = self.epoch.wrapping_add(1);
        }
        self.focus = focus;
        Ok(())
    }

    pub fn finish_gesture(&mut self) -> Result<()> {
        let Some(start) = self.history.gesture.take() else {
            return Ok(());
        };
        if start.data.same_snapshot(&self.project) {
            self.project = start.data;
            return Ok(());
        }
        // Keep the last good pointer sample isolated while preparing the edit.
        // A render worker may still hold a reference to it.
        let doc = Arc::make_mut(&mut self.project);
        if let Err(err) =
            finish_document(&start.data, &start.focus, doc, &self.focus).and_then(|()| doc.validate())
        {
            self.restore(start);
            self.epoch = self.epoch.wrapping_add(1);
            return Err(err);
        }
        if start.data.same_snapshot(&self.project) {
            self.project = start.data;
            self.epoch = self.epoch.wrapping_add(1);
        } else {
            self.history.record(start, None);
            self.changed();
        }
        Ok(())
    }
    pub fn cancel_gesture(&mut self) {
        if let Some(start) = self.history.gesture.take() {
            self.restore(start);
            self.epoch = self.epoch.wrapping_add(1)
        }
    }
}
