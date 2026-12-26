// SPDX-License-Identifier: MPL-2.0
//! Build actions for the right-click target. Seeking and selection are
//! independent of menu presentation, including when the hit is obscured.
use super::*;
use crate::desktop::timing::Command as Time;

mod objects;
use super::playhead::{PlayheadEdits, playhead_entries};

#[derive(Clone, PartialEq)]
pub(in crate::desktop) enum Item {
    Family,
    Words(&'static str, bool),
    Motion,
    Style,
    Behind,
    Transitions,
    ChooseBoundary(String, String),
    BrowseTransitions,
    Library,
    Jump(i32),
    Timing,
    Whole,
}
fn nested(icon: Icon, title: &str, entries: Vec<Entry>) -> Entry {
    Entry::new(icon, title, Action::More(title.to_owned(), entries))
}

impl App {
    pub(in crate::desktop) fn pick_menu(&mut self, at: Pos2, hits: &[String]) {
        let mut seen = HashSet::new();
        let mut stack = Vec::new();
        if let Some(sc) = self.e.active() {
            for id in hits {
                let Some(l) = sc.layer(id) else { continue };
                if l.locked || !seen.insert(id) {
                    continue;
                }
                stack.push(Entry::new(
                    if self.e.focus.selected.contains(id) {
                        Icon::Check
                    } else if l.canvas() {
                        Icon::Canvas
                    } else {
                        Icon::World
                    },
                    &l.name,
                    Action::Select(id.clone()),
                ));
            }
        }

        let before = (stack.len() > 1).then(|| {
            nested(Icon::Layers, &format!("Select here  ({})", stack.len()), stack)
                .help("Choose from front to back")
        });
        self.open_object_menu(at, before);
    }
    pub(in crate::desktop) fn viewer_menu(&mut self, at: Pos2) {
        use Action::*;
        let mut rows = Vec::new();
        if !self.e.clipboard.layers.is_empty() {
            rows.push(Entry::new(Icon::Copy, "Paste objects", Paste));
        }
        rows.push(Entry::new(Icon::Plus, "Add object…", AddMenu("all")));
        if self.e.focus.workspace == Workspace::Canvas {
            rows.push(Entry::new(Icon::Fit, "Fit canvas", Home));
        } else {
            rows.push(Entry::new(Icon::Home, "Reset 3D view", Home));
        }
        if let Some(output) = self
            .e
            .active()
            .and_then(|s| s.layers.iter().find(|r| r.kind == "output"))
        {
            rows.push(
                Entry::new(Icon::Layers, "Scene Output", Select(output.id.clone()))
                    .help("Edit effects on the entire Scene"),
            );
        }
        rows.push(Entry::new(
            Icon::Shot,
            if self.e.focus.workspace.previewing() {
                "Return to editing"
            } else {
                "Preview"
            },
            Clean,
        ));
        rows.push(Entry::new(Icon::Sliders, "Preview quality…", Quality));
        rows.push(Entry::new(Icon::Pin, "Pin this frame", Marker(NoteAction::Pin)));
        self.show_menu("Viewer", at, rows);
    }
    pub(in crate::desktop) fn empty_menu(&mut self, at: Pos2) {
        self.timeline_menu(at, None)
    }
    pub(in crate::desktop) fn timeline_menu(&mut self, at: Pos2, tick: Option<i32>) {
        use Action::*;
        let Some(sc) = self.e.active() else { return };
        let timed = tick.is_some();
        let t = tick.unwrap_or(self.e.focus.time).clamp(0, (sc.ticks - 1).max(0));
        let here = |action| if timed { At(t, Box::new(action)) } else { action };
        let mut rows = vec![];
        if !self.e.clipboard.layers.is_empty() {
            rows.push(Entry::new(
                Icon::Copy,
                if timed {
                    "Paste objects here"
                } else {
                    "Paste objects"
                },
                here(Paste),
            ));
        }
        rows.push(Entry::new(Icon::Plus, "Add object…", here(AddMenu("all"))));
        rows.push(Entry::new(
            Icon::Type,
            if timed { "Add text here" } else { "Add text" },
            here(Add(kinds::TEXT)),
        ));
        rows.push(Entry::new(Icon::Import, "Import media…", Import));
        rows.push(Entry::new(Icon::Assets, "Browse assets", Browse(Tab::Assets)));
        if self.e.focus.selected.len() > 1 {
            rows.push(Entry::new(Icon::FolderPlus, "Group selection…", Group));
        }
        if !self.e.clipboard.keys.is_empty() {
            rows.push(Entry::new(
                Icon::Copy,
                if timed {
                    "Paste keys here"
                } else {
                    "Paste keys at playhead"
                },
                here(Paste),
            ));
        }
        if timed {
            rows.push(
                Entry::new(Icon::Clock, "Move playhead here", Object(Item::Jump(t))).help(&timecode(t)),
            );
        }
        if !sc.split_candidates(t).is_empty() {
            rows.push(Entry::new(
                Icon::Split,
                if timed {
                    "Split all layers here"
                } else {
                    "Split all at playhead"
                },
                here(Timing(Time::SplitAll)),
            ));
        }
        rows.push(Entry::new(Icon::FitTime, "Fit timeline", Timing(Time::Fit)));
        rows.push(Entry::new(Icon::Sliders, "Timeline settings…", TimelineSettings));
        self.show_menu("Timeline", at, rows);
    }
    pub(in crate::desktop) fn object_menu(&mut self, at: Pos2) {
        self.open_object_menu(at, None)
    }
    fn open_object_menu(&mut self, at: Pos2, before: Option<Entry>) {
        let Some(l) = self.e.current() else {
            self.empty_menu(at);
            return;
        };
        let title = if self.e.focus.selected.len() > 1 {
            format!("{} layers", self.e.focus.selected.len())
        } else {
            l.name.clone()
        };
        let mut entries = self.object_entries(l);
        if let Some(entry) = before {
            entries.insert(0, entry);
        }
        self.append_uses(&mut entries, l, None);
        self.show_menu(&title, at, entries);
    }
    pub(in crate::desktop) fn context_action(&mut self, action: Item) -> Result<()> {
        if let Item::Jump(t) = action {
            self.e.seek(t);
            return Ok(());
        }
        let project = self.e.project.clone();
        let sc = project
            .source(&self.e.focus.source)
            .context("Open a Scene first")?;
        let row = sc.layer(self.e.focus.primary()).context("Select a layer first")?;
        match action {
            Item::Jump(_) => {}
            Item::Timing => self.dialogs.push(Dialog::LayerTime(
                row.id.clone(),
                row.name.clone(),
                row.start.to_string(),
                row.length.to_string(),
                row.displays_scene()
                    .then(|| (row.offset.round() as i32).to_string()),
            )),
            Item::Whole => self.e.edit("Use whole scene", |p, f, _| {
                p.edit_timing(&f.source, std::slice::from_ref(&row.id), TimingEdit::WholeScene)
            })?,
            Item::Words(code, beats) => {
                let (now, count) = (self.e.focus.time, row.word_count());
                let marks = if beats {
                    sc.beats()
                        .ticks
                        .into_iter()
                        .filter(|&t| t >= now && t < row.end())
                        .take(count)
                        .collect::<Vec<_>>()
                } else {
                    vec![]
                };
                ensure!(!beats || marks.len() == count, "Add a beat marker for each word");
                let [w, h] = sc.dimensions(&project);
                self.e.edit("Word timing", |p, f, lib| {
                    let r = p.source_mut(&f.source)?.layer_mut(&row.id)?;
                    r.timed_motion(
                        lib,
                        code,
                        now,
                        r.end() - now - 1,
                        f64::from(w) / f64::from(h.max(1)),
                        &marks,
                    )?;
                    f.channel = if code == "wordReveal" {
                        "letters"
                    } else {
                        "highlight"
                    }
                    .into();
                    f.keys.clear();
                    Ok(())
                })?;
                self.tracks.reveal_property(row, &self.e.focus.channel);
            }
            Item::Motion => self.show_motion(),
            Item::Style => {
                self.fields.tab = InspectorPage::Style;
                self.panels.show_inspector();
                self.dispatch(Action::Browse(Tab::Text))?;
            }
            Item::Family => self.open_font_list(row),
            Item::Behind => self.placement_list(sc, row),
            Item::Transitions => self.boundary_menu(self.panels.menu_anchor(), None)?,
            Item::ChooseBoundary(from, to) => {
                self.boundary_menu(self.panels.menu_anchor(), Some((from, to)))?
            }
            Item::BrowseTransitions => {
                self.dispatch(Action::Browse(Tab::Effects))?;
                self.browser.browse_transitions();
            }
            Item::Library => self.show_asset(&row.asset)?,
        }
        Ok(())
    }
}
