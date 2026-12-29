// SPDX-License-Identifier: MPL-2.0
//! Recovery stays open under individual review prompts. A row is identified
//! by the stable library ID, never its name, selection or scroll position.
use super::*;
use media::MediaState;
use rekala_studio::library::Imports;

const ROW_HEIGHT: f32 = 60.;
const ROW_GAP: f32 = 2.;
const LIST_TOP: f32 = 151.;
const FOOTER: f32 = 69.;

struct Item {
    id: String,
    name: String,
    path: String,
    kind: String,
    state: MediaState,
    search: String,
    python: bool,
}

#[derive(Default)]
pub(in crate::desktop) struct Sheet {
    version: Option<(u64, u64)>,
    query: String,
    items: Vec<Item>,
    error: String,
    ticket: String,
}

enum Intent {
    Folder,
    Pick(String),
    Review(String),
    Cancel,
}

impl App {
    pub(super) fn draw_media_issues(&mut self, sheet: &mut Sheet, ui: &mut Ui, close: &mut bool) {
        let key = (self.e.revision, self.watcher.version);
        if sheet.version != Some(key) {
            sheet.items = self
                .e
                .project
                .assets
                .iter()
                .filter_map(|asset| {
                    let id = s(asset, "id");
                    let (state, path) = self.watcher.issue(id)?;
                    let name = s(asset, "name");
                    let python = rekala_studio::extensions::scripted(asset);
                    let kind = if python { "Python" } else { s(asset, "kind") };
                    Some(Item {
                        id: id.to_owned(),
                        name: name.to_owned(),
                        kind: kind.to_owned(),
                        path: path.clone(),
                        state: *state,
                        search: format!("{name} {path} {kind} {}", state.label()).to_lowercase(),
                        python,
                    })
                })
                .collect();
            sheet.version = Some(key);
        }
        let session = &self.connection.session;
        let Some(intent) = sheet.panel(ui, &self.kit, &session.imports, session.packages.active(), close)
        else {
            return;
        };
        if *close {
            return;
        }
        sheet.error.clear();
        let result = match intent {
            Intent::Folder => self.find_missing_media(),
            Intent::Pick(id) => self.asset_action(&id, AssetAction::Relink),
            Intent::Review(id) => self.asset_action(&id, AssetAction::Reload),
            Intent::Cancel => self.connection.session.imports.cancel(&sheet.ticket),
        };
        if let Err(err) = result {
            sheet.error = err.to_string();
        } else {
            sheet.ticket = self.connection.session.imports.ticket.clone();
            self.watcher.rescan();
        }
    }
}

impl Sheet {
    pub(super) fn height(h: f32) -> f32 {
        // Fit five full rows before scrolling on a standard desktop.
        let full = LIST_TOP + 5. * (ROW_HEIGHT + ROW_GAP) - ROW_GAP + FOOTER;
        (h - 64.).clamp(336., full)
    }
    fn panel(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        transfer: &Imports,
        locked: bool,
        close: &mut bool,
    ) -> Option<Intent> {
        let viewport = ui.ctx().content_rect();
        let h = Self::height(viewport.height());
        let width = (viewport.width() - 40.).clamp(540., 740.);
        let w = width - 48.;
        let f = sheet::Form::new(ui, kit, vec2(width, h), "Media issues", Icon::Link, close);
        let c = f.c;
        let missing = self
            .items
            .iter()
            .filter(|i| i.state == MediaState::Offline)
            .count();
        let changed = self.items.len() - missing;
        let title = if self.items.is_empty() {
            "All files are available".into()
        } else {
            format!("{missing} missing   ·   {changed} changed")
        };
        f.text(0., 68., w, &title, 15., c.ink);
        let mut controls = ToolRow::new(f.at(0., 105., w, 32.));
        let folder = controls.tail(174., 10.);
        let input = controls.take(controls.remaining(), 0.);
        kit.input(
            ui,
            input,
            &mut self.query,
            TextField::search("recover-file", "Search by name or path", SearchLayout::Form),
        );
        let idle = !transfer.active() && !locked;
        let mut intent = None;
        if kit
            .button(
                ui,
                folder,
                Button::new("locate-folder", "Find in folder…")
                    .icon(Icon::Open)
                    .enabled(idle && missing > 0)
                    .hint("Relink matching files from one folder. Different files stay on this list."),
            )
            .clicked()
        {
            intent = Some(Intent::Folder);
        }

        let list = f.at(0., LIST_TOP, w, h - LIST_TOP - FOOTER);
        let q = self.query.trim().to_lowercase();
        let results = self
            .items
            .iter()
            .filter(|item| item.search.contains(&q))
            .collect::<Vec<_>>();
        if results.is_empty() {
            let text = if self.items.is_empty() {
                "No media needs attention."
            } else {
                "No files match your search."
            };
            center(&f.p, list, text, 14., c.secondary);
        } else {
            rekala_ui::ScrollPanel::new(("missing-files", &q), list)
                .outside_gutter(5.)
                .gap(ROW_GAP)
                .show_rows(ui, ROW_HEIGHT, results.len(), |ui, range| {
                    for item in results.get(range).unwrap_or_default() {
                        if let Some(event) = item.row(ui, kit, idle) {
                            intent = Some(event);
                        }
                    }
                });
        }

        f.rule(h - 60.);
        let mut bottom = ToolRow::new(f.at(0., h - 46., w, 32.));
        let done = bottom.tail(129., 10.);
        if kit
            .button(
                ui,
                done,
                Button::new(
                    "later",
                    if self.items.is_empty() {
                        "Done"
                    } else {
                        "Keep editing"
                    },
                )
                .primary(),
            )
            .clicked()
        {
            *close = true;
        }
        let own = !self.ticket.is_empty() && self.ticket == transfer.ticket;
        let (note, col) = if transfer.active() {
            if own
                && kit
                    .button(ui, bottom.tail(80., 10.), Button::new("stop", "Cancel"))
                    .clicked()
            {
                intent = Some(Intent::Cancel);
            }
            (
                format!("{}   {}%", transfer.operation, transfer.percent()),
                c.teal,
            )
        } else if !self.error.is_empty() {
            (self.error.clone(), c.amber)
        } else if own && !transfer.failure.is_empty() {
            (transfer.failure.clone(), c.amber)
        } else if self.items.is_empty() {
            ("Save the project to keep any changes.".into(), c.secondary)
        } else if own && transfer.unmatched > 0 {
            (
                format!(
                    "{} matched. Choose the remaining files individually.",
                    transfer.ids.len()
                ),
                c.amber,
            )
        } else {
            (
                "Find in folder reconnects matching files only.".into(),
                c.secondary,
            )
        };
        let area = bottom.take(bottom.remaining(), 0.);
        label(&f.p, area, &ellipsis(&f.p, &note, 13., area.width()), 13., col);
        region(ui, area, "recovery-status", Sense::hover()).on_hover_text(note);
        intent
    }
}

impl Item {
    fn row(&self, ui: &mut Ui, kit: &Kit, enabled: bool) -> Option<Intent> {
        let r = ui
            .allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover())
            .0;
        let c = kit.colors;
        let p = ui.painter();
        fill(p, r, c.bar);
        let mut run = ToolRow::new(r.shrink2(vec2(10., (ROW_HEIGHT - 32.) * 0.5)));
        let choose = run.tail(103., 6.);
        if kit
            .button(
                ui,
                choose,
                Button::new(("locate", &self.id), "Locate…")
                    .icon(Icon::Link)
                    .enabled(enabled)
                    .hint("Choose the original or review a replacement"),
            )
            .clicked()
        {
            return Some(Intent::Pick(self.id.clone()));
        }
        if self.state == MediaState::Changed {
            let review = run.tail(86., 6.);
            let (name, tip) = if self.python {
                (
                    "Reload",
                    "Read the new controls. Approval in Scripts is still required.",
                )
            } else {
                ("Review…", "Compare the changed file with the project")
            };
            if kit
                .button(
                    ui,
                    review,
                    Button::new(("review", &self.id), name).enabled(enabled).hint(tip),
                )
                .clicked()
            {
                return Some(Intent::Review(self.id.clone()));
            }
        }
        let status = run.take(75., 10.);
        let changed = self.state == MediaState::Changed;
        label(
            p,
            status,
            if changed { "Changed" } else { "Missing" },
            13.,
            c.amber,
        );
        let info = run.take((run.remaining() - 6.).max(0.), 0.);
        let text = format!("{}   ·   {}", self.name, self.kind);
        let line = |y| rect(info.left(), r.top() + y, info.width(), 23.);
        label(p, line(6.), &ellipsis(p, &text, 14., info.width()), 14., c.ink);
        let path = path_ellipsis(p, &self.path, 12., info.width());
        label(p, line(30.), &path, 12., c.secondary);
        region(
            ui,
            info.expand2(vec2(0., 10.)),
            ("file", &self.id),
            Sense::hover(),
        )
        .on_hover_text(format!("{text}\n{}", self.path));
        None
    }
}
