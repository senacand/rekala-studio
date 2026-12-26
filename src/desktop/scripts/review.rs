// SPDX-License-Identifier: MPL-2.0
//! Session access is a deliberate local action. The list is frozen while the
//! sheet is open, including while a child shows source in a read-only viewer.
use super::*;

struct Entry {
    id: String,
    path: String,
    hash: String,
    selected: bool,
}
pub(in crate::desktop) struct Access {
    root: PathBuf,
    entries: Vec<Entry>,
    single: bool,
    managing: bool,
    cursor: Option<usize>,
    error: Option<String>,
}
impl Access {
    pub(in crate::desktop) fn new(e: &Editor, filter: &str) -> Self {
        let p = &e.project;
        let mut entries = p
            .assets
            .iter()
            .filter(|a| scripted(a) && (filter.is_empty() || filter == s(a, "id")))
            .map(|a| Entry {
                id: s(a, "id").to_owned(),
                path: s(a, "path").to_owned(),
                hash: s(a, "hash").to_owned(),
                selected: p.grants.allowed(&e.root, a),
            })
            .collect::<Vec<_>>();
        entries.sort_by_cached_key(|entry| entry.path.to_lowercase());
        let managing = entries.iter().any(|file| file.selected);
        // Only existing grants start checked. Viewing a file never authorizes it.
        Self {
            root: e.root.clone(),
            entries,
            single: !filter.is_empty(),
            managing,
            cursor: None,
            error: None,
        }
    }
    pub(in crate::desktop) fn height(&self, screen: f32) -> f32 {
        238. + 54. * (self.entries.len().min(6) as f32).min(((screen - 254.) / 54.).floor().max(1.))
    }
    fn asset<'a>(&self, e: &'a Editor, entry: &Entry) -> Result<&'a Value> {
        ensure!(self.root == e.root, "The project changed. Review scripts again.");
        let asset = e
            .project
            .asset(&entry.id)
            .context("This script is no longer in the project")?;
        ensure!(
            scripted(asset) && s(asset, "path") == entry.path && s(asset, "hash") == entry.hash,
            "This script changed. Review the new version in Scripts."
        );
        Ok(asset)
    }
    fn reviewed_code(&self, e: &Editor, entry: &Entry) -> Result<(PathBuf, String)> {
        use sha2::{Digest, Sha256};
        let code = read_code(&e.root, self.asset(e, entry)?)?;
        // Hash the exact bytes being displayed, without reopening the path.
        // Grants::apply_review checks the disk again on confirmation.
        ensure!(
            format!("{:x}", Sha256::digest(code.1.as_bytes())) == entry.hash,
            "The script changed. Reload it in Scripts before reviewing it."
        );
        Ok(code)
    }
    pub(in crate::desktop) fn apply(&self, e: &Editor) -> Result<()> {
        let files = self
            .entries
            .iter()
            .map(|file| self.asset(e, file).map(|a| (a, file.selected)))
            .collect::<Result<Vec<_>>>()?;
        e.project.grants.apply_review(&e.root, files)
    }
    pub(in crate::desktop) fn fail(&mut self, msg: String) {
        self.error = Some(msg);
    }
    pub(in crate::desktop) fn panel(
        &mut self,
        ui: &mut Ui,
        app: &App,
        close: &mut bool,
        child: &mut Option<Dialog>,
    ) -> bool {
        let kit = &app.kit;
        let c = kit.colors;
        let size = vec2(598., self.height(ui.ctx().content_rect().height()));
        let r = ui.allocate_exact_size(size, Sense::hover()).0;
        let at = |x, y, w, h| area(r, x, y, w, h);
        let p = ui.painter().clone();
        let p = &p;
        let text =
            |x, y, w, line: &str, sz, tone| label(p, at(x, y, w, 26.), &ellipsis(p, line, sz, w), sz, tone);
        kit.icon(p, r.min + vec2(34., 31.), Icon::Warn, 18., c.amber);
        text(
            54.,
            18.,
            444.,
            if self.managing {
                "Review Python scripts"
            } else {
                "Enable Python scripts?"
            },
            19.,
            c.ink,
        );
        if kit
            .button(
                ui,
                at(536., 16., 38., 27.),
                Button::icon_only("close", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true;
        }
        text(
            24.,
            54.,
            550.,
            "Python can change files and use the network with your account permissions.",
            14.,
            c.ink,
        );
        text(
            24.,
            76.,
            550.,
            "Only enable code you trust. Access ends when you close this project.",
            14.,
            c.secondary,
        );
        let total = self.entries.len();
        let count = self.entries.iter().filter(|entry| entry.selected).count();
        let count_text = format!("{}    ·    {count} of {total} selected", app.e.project.title);
        text(24., 116., 438., &count_text, 13., c.secondary);
        if total > 1
            && kit
                .button(
                    ui,
                    at(476., 115., 98., 28.),
                    Button::new(
                        "select-all",
                        if count == total {
                            "Select none"
                        } else {
                            "Select all"
                        },
                    )
                    .compact(),
                )
                .clicked()
        {
            for entry in &mut self.entries {
                entry.selected = count != total;
            }
            self.error = None;
        }
        let (up, down, toggle) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Space),
            )
        });
        if total != 0 && (up || down) {
            self.cursor = Some(self.cursor.map_or(0, |i| {
                if up {
                    i.saturating_sub(1)
                } else {
                    (i + 1).min(total - 1)
                }
            }));
        }
        if toggle && let Some(file) = self.cursor.and_then(|i| self.entries.get_mut(i)) {
            file.selected = !file.selected;
            self.error = None;
        }
        let body = at(24., 151., 550., size.y - 238.);
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(body));
        sub.spacing_mut().item_spacing = Vec2::ZERO;
        let mut view = None;
        mv_studio_ui::scroll_body("permission files").show(&mut sub, |ui| {
            for i in 0..total {
                let Some(entry) = self.entries.get_mut(i) else {
                    continue;
                };
                let row = ui
                    .allocate_exact_size(vec2(ui.available_width(), 54.), Sense::hover())
                    .0;
                if (up || down) && self.cursor == Some(i) {
                    ui.scroll_to_rect(row, None);
                }
                if !ui.is_rect_visible(row.shrink(0.2)) {
                    continue;
                }
                let p = ui.painter();
                let toggle = area(row, 0., 0., row.width() - 112., 52.);
                let resp = click(ui, toggle, ("permission", i))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(&entry.path);
                if resp.clicked() {
                    entry.selected = !entry.selected;
                    self.cursor = Some(i);
                    self.error = None;
                }
                fill(
                    p,
                    area(row, 0., 0., row.width(), 52.),
                    if resp.hovered() { c.hover } else { c.bar },
                );
                let box_r = area(row, 12., 17., 18., 18.);
                fill(p, box_r, if entry.selected { c.teal } else { c.weak });
                if entry.selected {
                    kit.icon(p, box_r.center(), Icon::Check, 16., c.bar);
                } else {
                    fill(p, box_r.shrink(1.), c.bar);
                }
                let name = entry.path.rsplit(['/', '\\']).next().unwrap_or(&entry.path);
                for (y, sz, txt, col) in [
                    (2., 14., name, c.ink),
                    (23., 12., entry.path.as_str(), c.secondary),
                ] {
                    let rect = area(row, 42., y, row.width() - 160., 26.);
                    label(p, rect, &ellipsis(p, txt, sz, rect.width()), sz, col);
                }
                if self.cursor == Some(i) {
                    border(p, toggle.shrink(2.), c.teal);
                }
                if kit
                    .button(
                        ui,
                        area(row, row.width() - 111., 11., 101., 30.),
                        Button::new(("source", &entry.path), "View code")
                            .icon(Icon::Script)
                            .hint("Read the source without running it")
                            .compact(),
                    )
                    .clicked()
                {
                    view = Some(i);
                }
            }
        });
        if let Some(index) = view
            && let Some(entry) = self.entries.get(index)
        {
            match self.reviewed_code(&app.e, entry) {
                Ok(source) => *child = Some(Dialog::code(source)),
                Err(err) => self.fail(err.to_string()),
            }
        }
        if let Some(error) = &self.error {
            text(24., size.y - 84., 550., error, 13., c.red);
            region(
                ui,
                at(24., size.y - 84., 550., 26.),
                "why scripts",
                Sense::hover(),
            )
            .on_hover_text(error);
        } else {
            hline(p, r.shrink2(vec2(24., 0.)), r.bottom() - 73., c.line);
        }
        if kit
            .button(
                ui,
                at(270., size.y - 55., 120., 34.),
                Button::new(
                    "cancel",
                    if self.managing || self.single {
                        "Cancel"
                    } else {
                        "Keep off"
                    },
                )
                .large(),
            )
            .clicked()
        {
            *close = true;
        }
        let accept = if self.managing {
            "Apply selection"
        } else if self.single {
            "Enable script"
        } else {
            "Enable for session"
        };
        let can_enable = self.managing || self.entries.iter().any(|e| e.selected);
        kit.button(
            ui,
            at(400., size.y - 55., 174., 34.),
            Button::new("confirm", accept)
                .primary()
                .enabled(can_enable)
                .large(),
        )
        .clicked_by(PointerButton::Primary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mv_studio_2::media;
    use serde_json::json;

    #[test]
    fn script_review_is_opt_in_and_displays_the_approved_version() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.root = temp.path().canonicalize()?;
        let original = "# α\r\n";
        for name in ["one.py", "two.py"] {
            let path = e.root.join(name);
            std::fs::write(&path, original)?;
            Arc::make_mut(&mut e.project).assets.push(Arc::new(json!({
                "kind":"script", "path":name, "id":name, "hash":media::digest(&path)?
            })));
        }
        let mut sheet = Access::new(&e, "");
        assert_eq!(sheet.entries.len(), 2);
        assert!(sheet.entries.iter().all(|entry| !entry.selected));
        let first = sheet.entries.first().context("Missing review row")?;
        assert_eq!(sheet.reviewed_code(&e, first)?.1, original);
        let single = Access::new(&e, &first.id);
        assert!(!single.entries.first().context("Missing single entry")?.selected);
        std::fs::write(e.root.join("one.py"), "# modified")?;
        assert!(sheet.reviewed_code(&e, first).is_err());
        sheet.entries.first_mut().context("Missing review row")?.selected = true;
        assert!(sheet.apply(&e).is_err());
        std::fs::write(e.root.join("one.py"), original)?;
        sheet.apply(&e)?;
        let edit = Access::new(&e, "");
        assert!(edit.managing);
        assert_eq!(
            edit.entries
                .iter()
                .filter(|v| v.selected)
                .map(|v| v.id.as_str())
                .collect::<Vec<_>>(),
            ["one.py"]
        );
        Ok(())
    }
}
