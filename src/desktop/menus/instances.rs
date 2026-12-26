// SPDX-License-Identifier: MPL-2.0
//! Resolve the submenu only when opening the context menu. Ordinary Inspector
//! painting and timeline interaction should never walk the whole project.
use super::*;
use rekala_studio::scope::{InstanceTarget, Scope};

impl App {
    pub(in crate::desktop) fn append_uses(&self, rows: &mut Vec<Entry>, l: &Layer, property: Option<&str>) {
        if self.e.focus.selected.len() != 1 || rekala_studio::scope::template_count(&self.e.project, l) < 2 {
            return;
        }
        match self.uses_menu(l, property) {
            Ok(Some(entry)) => rows.push(entry),
            Ok(None) => {}
            Err(e) => {
                let mut row =
                    Entry::new(Icon::Search, "Find uses…", Action::SelectionActions).help(&e.to_string());
                row.enabled = false;
                rows.push(row);
            }
        }
    }
    fn uses_menu(&self, l: &Layer, property: Option<&str>) -> Result<Option<Entry>> {
        let scope = Scope::current(&self.e)?;
        let now = scope.origin.saturating_add(self.e.focus.time);
        let results = scope.instances(&self.e.project, now, l, property.unwrap_or_default())?;
        if results.len() < 2 {
            return Ok(None);
        }
        let title = format!("Find {} uses", results.len());
        let mut options = Vec::with_capacity(results.len());
        for result in results {
            let layer = result.layer;
            let scene = &result.source.name;
            let target = result.target;
            let selected = target.path == scope.path && layer.id == l.id;
            let icon = if selected {
                Icon::Check
            } else if result.source.is_set {
                Icon::World
            } else {
                Icon::Clips
            };
            let cue = timecode(target.frame);
            let name = format!("{cue}   {}  ·  {scene}", layer.name);
            let context = if property.is_none() {
                let kind = if result.source.is_set { "Set" } else { "Scene" };
                format!("{kind} · {scene}")
            } else if result.matching {
                let count = result.control.track.keys.len();
                let label = &result.control.label;
                match count {
                    0 => format!("{label} · Static"),
                    1 => format!("{label} · 1 key"),
                    n => format!("{label} · {n} keys"),
                }
            } else {
                "Property unavailable · Select layer".into()
            };
            let hint = format!(
                "{context}   ·   {} – {}",
                timecode(result.first),
                timecode(result.last)
            );
            let keywords = format!(
                "{hint} {} {} {} {}",
                target.path,
                layer.id,
                layer.caption(),
                result.control.track.id
            );
            let mut row =
                Entry::new(icon, &name, Action::OpenUse(Box::new(target), result.matching)).help(&hint);
            row.keywords = keywords.to_lowercase();
            options.push(row);
        }
        Ok(Some(
            Entry::new(Icon::Search, &title, Action::More(title.clone(), options))
                .help("Go to another layer that uses the same source"),
        ))
    }
    pub(in crate::desktop) fn open_use(&mut self, target: &InstanceTarget, property: bool) -> Result<()> {
        let change = self.e.focus.location() != target.path;
        target.open(&mut self.e)?;
        if change {
            self.tracks.reset();
            self.canvas.home();
        } else {
            self.tracks.stop_search();
        }
        self.tracks.filter_by(TrackFilter::All);
        self.tracks.reveal(self.e.focus.time, self.e.scene()?.ticks);
        self.fields.project = None;
        self.fields.asset = None;
        self.fields.tab = InspectorPage::General;
        self.fields.reveal = None;
        self.canvas.forget_hit();
        self.e.focus.workspace = self.e.focus.workspace.editing();
        self.panels.inspector = true;
        if property {
            if let Some(layer) = self.e.current() {
                self.tracks.reveal_property(layer, &target.key);
                self.fields.reveal = Some((target.layer.clone(), target.key.clone()));
            }
        } else {
            self.e.focus.channel.clear();
        }
        Ok(())
    }
}
