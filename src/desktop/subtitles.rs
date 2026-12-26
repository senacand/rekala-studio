// SPDX-License-Identifier: MPL-2.0
//! The caption list edits real text layers. Display the placement's clock
//! while keeping every edit in the local time of the open source.
use super::*;
use rekala_studio::{
    captions::{self, Cue, Edit, Timing},
    scope::Scope,
};
#[derive(Clone, PartialEq)]
pub(super) enum Task {
    Insert,
    Import(Arc<[Cue]>, Timing),
    Styles,
    Locate(String, i32, bool),
    Select(Vec<String>),
    Mark(Vec<String>, bool),
    Replace(Vec<String>),
    Shift(Vec<String>),
}
pub(super) struct EditSheet {
    ids: Vec<String>,
    shift: bool,
    input: String,
    replacement: String,
}
impl EditSheet {
    pub fn title(&self) -> &'static str {
        if self.shift {
            "Shift timing"
        } else {
            "Replace words"
        }
    }
    pub fn apply(&self, e: &mut Editor) -> Result<()> {
        let change = if self.shift {
            Edit::Shift(
                self.input
                    .trim()
                    .parse::<i32>()
                    .context("Enter a whole number of ticks")?,
            )
        } else {
            Edit::Replace {
                find: &self.input,
                with: &self.replacement,
            }
        };
        e.edit_captions(&self.ids, change)
    }
    pub fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool, focus: bool) -> bool {
        let f = sheet::Form::new(
            ui,
            kit,
            vec2(532., if self.shift { 252. } else { 300. }),
            self.title(),
            if self.shift { Icon::Clips } else { Icon::Edit },
            close,
        );
        let c = f.c;
        let help = if self.shift {
            "Negative values move earlier. One second is 60 ticks."
        } else {
            "Find words in the selected text layers. Capitalization must match."
        };
        f.text(0., 64., 484., help, 13., c.secondary);
        f.tag(111., if self.shift { "Ticks" } else { "Find" });
        let edit = text_box(
            ui,
            f.at(115., 106., 369., 32.),
            "caption find",
            &mut self.input,
            "",
        );
        if focus {
            edit.request_focus();
        }
        if !self.shift {
            f.tag(158., "Replace with");
            text_box(
                ui,
                f.at(115., 153., 369., 32.),
                "caption replace",
                &mut self.replacement,
                "",
            );
        }
        let enabled = if self.shift {
            self.input.trim().parse::<i32>().is_ok_and(|n| n != 0)
        } else {
            !self.input.is_empty()
        };
        let note = if self.ids.len() == 1 {
            "1 selected layer".into()
        } else {
            format!("{} selected layers", self.ids.len())
        };
        f.finish(
            ui,
            &note,
            c.secondary,
            if self.shift { "Apply" } else { "Replace" },
            enabled,
            close,
        ) || enabled && ui.input(|i| i.key_pressed(Key::Enter))
    }
}
impl App {
    pub(super) fn add_captions(&mut self, path: &Path) -> Result<()> {
        let q = Scope::current(&self.e)?;
        ensure!(!self.e.scene()?.is_set, "Import captions into a Scene");
        let cues: Arc<[Cue]> = captions::from_file(path)?.into();
        let now = self.e.focus.time;
        let mut items = Vec::new();
        let mut choice = |name: &str, icon: Icon, timing: Timing, hint: &str| {
            let count = cues.iter().filter(|cue| timing.place(&q, cue).is_some()).count();
            items.push(
                Entry::new(icon, name, Action::Subtitle(Task::Import(cues.clone(), timing)))
                    .info("Timing", format!("{hint}  ·  {count} of {} captions", cues.len())),
            );
        };
        choice(
            "From project start",
            Icon::Clips,
            Timing::Project,
            "Match project timestamps",
        );
        if !q.layers.is_empty() {
            choice(
                "From scene start",
                Icon::Layers,
                Timing::Scene,
                "Match source timestamps",
            );
        }
        choice(
            "From playhead",
            Icon::Pin,
            Timing::Playhead(now),
            &format!("Start at {}", timecode(now.saturating_add(q.origin))),
        );
        if q.layers.is_empty() && cues.iter().any(|c| c.last > q.last) {
            choice(
                "Extend scene to fit",
                Icon::Clips,
                Timing::Extend,
                "Keep the full file",
            );
        }
        self.e.focus.playing = false;
        self.show_menu(
            &format!("Import {} captions", cues.len()),
            self.panels.menu_anchor(),
            items,
        );
        Ok(())
    }

    pub(super) fn caption_action(&mut self, task: Task) -> Result<()> {
        match task {
            Task::Import(cues, timing) => {
                let ids = self.e.import_cues(&cues, timing, true)?;
                self.panels.library = true;
                self.browser.tab = Tab::Text;
                self.browser.captions = true;
                self.browser.query.clear();
                self.e.note = format!("Imported {} of {} captions", ids.len(), cues.len());
            }
            Task::Insert => {
                let id = self.e.insert_caption()?;
                self.fields.object = id;
                self.fields.tab = InspectorPage::Text;
                self.browser.query.clear();
                self.dispatch(Action::ChangeText)?;
            }
            Task::Styles => {
                self.browser.tab = Tab::Text;
                self.browser.captions = false;
                self.browser.query.clear();
            }
            Task::Locate(id, start, edit) => {
                self.e.seek(start);
                self.e.focus.select(vec![id.clone()]);
                self.e.focus.channel = "text".into();
                self.fields.tab = InspectorPage::Text;
                self.fields.object = id.clone();
                self.browser.selected = id;
                if edit {
                    self.dispatch(Action::ChangeText)?;
                }
            }
            Task::Select(ids) => self.e.focus.select(ids),
            Task::Mark(ids, on) => self.e.edit_captions(&ids, Edit::Mark(on))?,
            Task::Replace(ids) => self.dialogs.push(Dialog::SubtitleEdit(EditSheet {
                ids,
                shift: false,
                input: self.browser.query.clone(),
                replacement: String::new(),
            })),
            Task::Shift(ids) => self.dialogs.push(Dialog::SubtitleEdit(EditSheet {
                ids,
                shift: true,
                input: "0".into(),
                replacement: String::new(),
            })),
        }
        Ok(())
    }
    fn caption_actions(&mut self, at: Pos2, one: Option<(&Layer, i32)>) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let ids: Vec<String> = if let Some((row, _)) = one {
            vec![row.id.clone()]
        } else {
            self.e
                .focus
                .selected
                .iter()
                .filter(|id| sc.layer(id).is_some_and(|l| l.kind == "text"))
                .cloned()
                .collect()
        };
        let mut entries = vec![];
        let add = |icon, name: &str, task| Entry::new(icon, name, Action::Subtitle(task));
        if let Some((row, start)) = one {
            entries.push(add(
                Icon::Edit,
                "Edit words…",
                Task::Locate(row.id.clone(), start, true),
            ));
        } else {
            entries.push(Entry::new(
                Icon::Import,
                "Import subtitles…",
                Action::ImportCaptions,
            ));
            let q = self.browser.query.to_lowercase();
            let scope = Scope::current(&self.e).ok();
            let mut listed = sc
                .layers
                .iter()
                .filter(|l| {
                    l.kind == "text"
                        && b(&l.meta, "caption")
                        && (q.is_empty() || l.caption().to_lowercase().contains(&q))
                        && scope
                            .as_ref()
                            .is_none_or(|s| l.start <= s.local(s.last) && l.end() > s.local(s.first))
                })
                .collect::<Vec<_>>();
            listed.sort_by_key(|l| l.start);
            if !listed.is_empty() {
                entries.push(add(
                    Icon::Layers,
                    "Select listed captions",
                    Task::Select(listed.iter().map(|l| l.id.clone()).collect()),
                ));
            }
        }
        if !ids.is_empty() {
            let remove = ids
                .iter()
                .all(|id| sc.layer(id).is_some_and(|l| b(&l.meta, "caption")));
            entries.push(
                add(
                    Icon::Type,
                    if remove {
                        "Remove from captions"
                    } else {
                        "Mark as captions"
                    },
                    Task::Mark(ids.clone(), !remove),
                )
                .info("Selection", "Keep the text, timing and animation"),
            );
            entries.push(
                add(Icon::Edit, "Find and replace…", Task::Replace(ids.clone()))
                    .info("Selection", "Match exact capitalization"),
            );
            entries.push(
                add(Icon::Clips, "Shift timing…", Task::Shift(ids))
                    .info("Selection", "Move the layers and their keyframes together"),
            );
            entries.push(add(Icon::Sparkles, "Browse styles", Task::Styles));
        }
        self.show_menu("Captions", at, entries);
    }
    pub(super) fn caption_header(&mut self, ui: &mut Ui, r: Rect) {
        let w = r.width();
        let slot = (w - 22.) * 0.5;
        let can = self.e.active().is_some_and(|sc| !sc.is_set);

        let mut act = None;
        for (rect, key, icon, text, tip, action) in [
            (
                area(r, 8., 46., slot, 28.),
                "styles",
                Icon::Back,
                "Styles",
                "Browse text styles",
                Action::Subtitle(Task::Styles),
            ),
            (
                area(r, 14. + slot, 46., slot, 28.),
                "insert",
                Icon::Plus,
                "Caption",
                "Add a caption at the playhead",
                Action::Subtitle(Task::Insert),
            ),
            (
                area(r, 8., 114., slot - 17., 26.),
                "import",
                Icon::Import,
                "Import",
                "Add SRT, VTT or LRC",
                Action::ImportCaptions,
            ),
            (
                area(r, slot - 4., 114., slot - 17., 26.),
                "export",
                Icon::Export,
                "Export",
                "Save a subtitle file",
                Action::SaveCaptions,
            ),
        ] {
            if self
                .kit
                .button(
                    ui,
                    rect,
                    Button::new(("captions", key), text)
                        .icon(icon)
                        .hint(tip)
                        .enabled(can || matches!(action, Action::Subtitle(Task::Styles)))
                        .compact(),
                )
                .clicked()
            {
                act = Some(action);
            }
        }
        let more = area(r, w - 39., 114., 31., 26.);
        if self
            .kit
            .button(
                ui,
                more,
                Button::icon_only(
                    "caption-menu",
                    Icon::More,
                    "Mark captions, shift timing or replace words",
                )
                .enabled(can),
            )
            .clicked()
            && can
        {
            self.caption_actions(more.left_bottom(), None);
        }
        if let Some(a) = act {
            self.action(a);
        }
    }
    pub(super) fn caption_list(&mut self, ui: &mut Ui, q: &str) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let Ok(scope) = Scope::current(&self.e) else {
            return;
        };
        let c = self.kit.colors;
        let mut rows = sc
            .layers
            .iter()
            .filter(|l| {
                l.kind == "text"
                    && b(&l.meta, "caption")
                    && (q.is_empty() || l.caption().to_lowercase().contains(q))
                    && l.start <= scope.local(scope.last)
                    && l.end() > scope.local(scope.first)
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|l| l.start);
        if rows.is_empty() {
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(5.);
                ui.colored_label(
                    c.ink,
                    if q.is_empty() {
                        "No captions yet"
                    } else {
                        "No matching captions"
                    },
                );
            });
            ui.add_space(10.);
            let hint = if !q.is_empty() {
                "Try a shorter phrase."
            } else {
                "Import subtitles, add a caption or select text layers and choose Mark as captions in the … menu."
            };
            ui.add(egui::Label::new(egui::RichText::new(hint).size(13.).color(c.secondary)).wrap());
            return;
        }
        let width = (ui.available_width() - 7.).max(48.);
        for (index, l) in rows.iter().enumerate() {
            let (full, res) = ui.allocate_exact_size(vec2(width, 49.), Sense::click());
            if !ui.is_rect_visible(full) {
                continue;
            }
            let row = area(full, 0., 0., width, 47.);
            let p = ui.painter();
            let selected = self.e.focus.selected.contains(&l.id);
            let first = l.start.max(scope.local(scope.first));
            let end = l.end().min(scope.local(scope.last) + 1);
            let playing =
                l.visible(self.e.focus.time) && self.e.focus.time >= first && self.e.focus.time < end;
            let stamp = format!(
                "{} – {}",
                timecode(scope.origin + first),
                timecode(scope.origin + end)
            );
            let words = l
                .caption()
                .replace("\r\n", "\n")
                .replace(['|', '\n', '\r'], " ↵ ");
            let ink = width - 39.;
            if selected || res.hovered() {
                fill(p, row, if selected { c.active } else { c.hover });
            }
            if playing {
                fill(p, area(row, 0., 0., 3., 47.), c.amber);
            }
            label(
                p,
                area(row, 8., 0., ink, 22.),
                &stamp,
                12.,
                if playing { c.amber } else { c.secondary },
            );
            label(
                p,
                area(row, 8., 20., ink, 23.),
                &ellipsis(p, &words, 13., ink),
                13.,
                if selected { c.teal } else { c.ink },
            );
            if res.hovered() || selected {
                let edit = area(row, width - 29., 10., 26., 26.);
                if self
                    .kit
                    .button(
                        ui,
                        edit,
                        Button::icon_only(("caption", &l.id), Icon::Edit, "Edit caption"),
                    )
                    .clicked()
                {
                    self.action(Action::Subtitle(Task::Locate(l.id.clone(), first, true)));
                    return;
                }
            }
            if res.secondary_clicked() {
                let target = if selected && self.e.focus.selected.len() > 1 {
                    None
                } else {
                    Some((l.as_ref(), first))
                };
                self.caption_actions(res.interact_pointer_pos().unwrap_or(row.center()), target);
                return;
            }
            if res.clicked() {
                let m = ui.input(|i| i.modifiers);
                if m.command || m.shift {
                    let mut ids = if m.command {
                        self.e.focus.selected.clone()
                    } else {
                        Vec::new()
                    };
                    if m.shift {
                        let anchor = rows
                            .iter()
                            .position(|r| {
                                r.id == self.browser.selected
                                    || self.browser.selected.is_empty() && self.e.focus.primary() == r.id
                            })
                            .unwrap_or(index);
                        for item in &rows[anchor.min(index)..=anchor.max(index)] {
                            if !ids.contains(&item.id) {
                                ids.push(item.id.clone());
                            }
                        }
                    } else {
                        self.browser.selected = l.id.clone();
                        if ids.contains(&l.id) {
                            ids.retain(|x| x != &l.id)
                        } else {
                            ids.push(l.id.clone())
                        }
                    }
                    self.e.focus.select(ids);
                } else {
                    self.action(Action::Subtitle(Task::Locate(
                        l.id.clone(),
                        first,
                        res.double_clicked(),
                    )));
                }
            }
            res.on_hover_text(format!("{words}\nClick to locate. Double-click to edit."));
        }
    }
}
