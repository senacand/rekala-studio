// SPDX-License-Identifier: MPL-2.0
//! Projects are folders. File selection is reserved for ambiguous folders.
use super::*;
use mv_studio_2::project_io::project_target;
use std::time::SystemTime;

pub(in crate::desktop) struct Create {
    pub name: String,
    pub parent: PathBuf,
    first: bool,
    // Avoid rescanning a directory at animation speed. The commit always
    // validates again, even if the folder was empty a moment ago.
    preview: Option<(Instant, Result<(PathBuf, bool)>)>,
}
struct Choice {
    path: PathBuf,
    name: String,
    search: String,
    modified: Option<SystemTime>,
}
pub(in crate::desktop) struct Picker {
    rows: Vec<Choice>,
    query: String,
    index: usize,
    first: bool,
}
fn shorten(p: &Painter, raw: &str, width: f32) -> String {
    if measure(p, raw, 13.) <= width {
        return raw.to_owned();
    }
    let last = raw.rsplit(['\\', '/']).next().unwrap_or(raw);
    let end = ellipsis(p, last, 13., width * 0.5);
    let prefix = raw.strip_suffix(last).unwrap_or_default();
    let head = ellipsis(p, prefix, 13., width - measure(p, &end, 13.) - 12.);
    format!("{head}{}{end}", std::path::MAIN_SEPARATOR)
}
impl Create {
    pub(in crate::desktop) fn new(parent: PathBuf) -> Self {
        Self {
            name: "New Project".into(),
            parent,
            first: true,
            preview: None,
        }
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool, commit: &mut bool) {
        let c = kit.colors;
        let p = ui.painter().clone();
        let r = ui.allocate_exact_size(vec2(590., 374.), Sense::hover()).0;
        let slot = |y, h| area(r, 24., y, 542., h);
        kit.icon(
            &p,
            area(r, 23., 19., 19., 23.).center(),
            Icon::NewFile,
            17.,
            c.teal,
        );
        label(&p, area(r, 53., 13., 400., 34.), "New project", 19., c.ink);
        if kit
            .button(
                ui,
                area(r, 537., 12., 28., 34.),
                Button::icon_only("close-create", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true
        }
        hline(&p, slot(57., 3.), r.top() + 58., c.line);
        label(&p, slot(72., 21.), "Project name", 13., c.secondary);
        let before = self.name.clone();
        let first = self.first;
        kit.input(
            ui,
            slot(98., 36.),
            &mut self.name,
            TextField::new("project name").focus(std::mem::take(&mut self.first)),
        );
        if self.name != before {
            self.preview = None
        }
        label(&p, slot(147., 21.), "Location", 13., c.secondary);
        let path = area(r, 24., 173., 424., 36.);
        let location = pretty_path(&self.parent);
        fill(&p, path, c.field);
        label(
            &p,
            path.shrink2(vec2(10., 0.)),
            &ellipsis(&p, &location, 14., 404.),
            14.,
            c.ink,
        );
        hline(&p, path, path.bottom() - 1., c.weak);
        let browse = click(ui, path, "project folder")
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(location);
        if (kit
            .button(
                ui,
                area(r, 456., 173., 110., 36.),
                Button::new("browse", "Browse…")
                    .icon(Icon::Open)
                    .hint("Choose a location"),
            )
            .clicked()
            || browse.clicked())
            && let Some(dir) = rfd::FileDialog::new()
                .set_title("Choose a location")
                .set_directory(&self.parent)
                .pick_folder()
        {
            self.parent = dir;
            self.preview = None;
        }
        if self
            .preview
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= Duration::from_secs(2))
        {
            self.preview = Some((
                Instant::now(),
                project_target(&self.parent, self.name.trim()).map(|path| {
                    let exists = path.is_dir();
                    (path, exists)
                }),
            ));
        }
        label(&p, slot(224., 21.), "Project folder", 13., c.secondary);
        let valid = match &self.preview {
            Some((_, Ok((dir, existing)))) => {
                let text = pretty_path(dir);
                label(&p, slot(248., 23.), &shorten(&p, &text, 542.), 13., c.ink);
                region(ui, slot(248., 23.), "preview folder", Sense::hover()).on_hover_text(text);
                if *existing {
                    label(
                        &p,
                        slot(274., 22.),
                        "Uses the existing empty folder.",
                        13.,
                        c.secondary,
                    )
                }
                true
            }
            Some((_, Err(err))) => {
                let msg = err.to_string();
                label(&p, slot(248., 23.), &ellipsis(&p, &msg, 13., 542.), 13., c.red);
                false
            }
            None => false,
        };
        hline(&p, slot(311., 3.), r.top() + 312., c.line);
        if kit
            .button(ui, area(r, 313., 326., 96., 34.), Button::new("cancel", "Cancel"))
            .clicked()
        {
            *close = true
        }
        let ok = kit.button(
            ui,
            area(r, 417., 326., 149., 34.),
            Button::new("create", "Create project")
                .icon(Icon::FolderPlus)
                .primary()
                .enabled(valid),
        );
        *commit = valid && (ok.clicked() || !first && ui.input(|i| i.key_pressed(Key::Enter)));
    }
}
fn age(modified: Option<SystemTime>) -> String {
    let Some(time) = modified.and_then(|t| t.elapsed().ok()) else {
        return String::new();
    };
    let minutes = time.as_secs() / 60;
    let (n, kind) = if minutes == 0 {
        return "Modified just now".into();
    } else if minutes < 60 {
        (minutes, "minute")
    } else if minutes < 1440 {
        (minutes / 60, "hour")
    } else {
        (minutes / 1440, "day")
    };
    format!("Modified {n} {kind}{} ago", if n == 1 { "" } else { "s" })
}
impl Picker {
    pub(in crate::desktop) fn new(files: Vec<PathBuf>) -> Self {
        let mut rows = files
            .into_iter()
            .map(|path| {
                let name = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let modified = path.metadata().and_then(|m| m.modified()).ok();
                Choice {
                    path,
                    search: name.to_lowercase(),
                    name,
                    modified,
                }
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.search.cmp(&b.search)));
        Self {
            rows,
            query: String::new(),
            index: 0,
            first: true,
        }
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool) -> Option<PathBuf> {
        let p = ui.painter().clone();
        let c = kit.colors;
        let h = 289. + (self.rows.len().clamp(3, 8) - 3) as f32 * 42.;
        let r = ui.allocate_exact_size(vec2(574., h), Sense::hover()).0;
        label(&p, area(r, 24., 12., 420., 34.), "Choose a project", 19., c.ink);
        if kit
            .button(
                ui,
                area(r, 522., 11., 29., 35.),
                Button::icon_only("close-open", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true
        }
        let first = self.first;
        let before = self.query.clone();
        kit.input(
            ui,
            area(r, 24., 56., 526., 36.),
            &mut self.query,
            TextField::search("choose project", "Search projects", SearchLayout::Form)
                .focus(std::mem::take(&mut self.first)),
        );
        let lower = self.query.to_lowercase();
        let rows = self
            .rows
            .iter()
            .filter(|f| f.search.contains(&lower))
            .collect::<Vec<_>>();
        let mut follow = before != self.query;
        if follow {
            self.index = 0;
        }
        let mut choose = None;
        if !rows.is_empty() && !first {
            let (up, down, accept) = ui.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::Enter),
                )
            });
            if up {
                self.index = self.index.checked_sub(1).unwrap_or(rows.len() - 1);
            }
            if down {
                self.index = (self.index + 1) % rows.len();
            }
            follow |= up || down;
            if accept {
                choose = rows.get(self.index).map(|row| row.path.clone());
            }
        }
        let body = area(r, 12., 104., 550., h - 145.);
        if rows.is_empty() {
            label(
                &p,
                body.shrink2(vec2(12., 0.)),
                "No matching projects",
                13.,
                c.secondary,
            );
        }
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(body));
        sub.spacing_mut().item_spacing = Vec2::ZERO;
        mv_studio_ui::scroll_body("project choices").show(&mut sub, |ui| {
            for (i, row) in rows.iter().enumerate() {
                let r = ui
                    .allocate_exact_size(vec2(ui.available_width(), 42.), Sense::hover())
                    .0;
                if follow && i == self.index {
                    ui.scroll_to_rect(r, None);
                }
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let p = ui.painter();
                let a = click(ui, r, ("choose project", &row.path)).on_hover_cursor(CursorIcon::PointingHand);
                let selected = i == self.index;
                if selected || a.hovered() {
                    fill(
                        p,
                        r.shrink2(vec2(0., 1.)),
                        if selected { c.active } else { c.hover },
                    )
                }
                kit.icon(
                    p,
                    pos2(r.left() + 20., r.center().y),
                    Icon::Clips,
                    17.,
                    if selected { c.teal } else { c.ink },
                );
                label(
                    p,
                    area(r, 40., 0., 315., 42.),
                    &ellipsis(p, &row.name, 14., 315.),
                    14.,
                    c.ink,
                );
                right(p, r.shrink2(vec2(12., 0.)), &age(row.modified), 12.5, c.secondary);
                if a.on_hover_text(pretty_path(&row.path)).clicked() {
                    choose = Some(row.path.clone());
                }
            }
        });
        label(
            &p,
            area(r, 24., h - 45., 525., 30.),
            "Up / down to choose    Enter to select    Esc to cancel",
            12.,
            c.secondary,
        );
        choose
    }
}
