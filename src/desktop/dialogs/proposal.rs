// SPDX-License-Identifier: MPL-2.0
//! Inspect the document diff and the same comparison an MCP client sees.
use super::*;
use mv_studio_2::mcp::Comparison;
use serde_json::Value;

pub(in crate::desktop) struct Review {
    pub token: String,
    wide: bool,
    texture: Option<egui::TextureHandle>,
    task: Option<Comparison>,
    error: String,
    heading: String,
    details: String,
    changes: Vec<(String, String)>,
    count: usize,
}
fn title(row: &Value) -> String {
    let kind = s(row, "field");
    let verb = match kind {
        "add" => "Added",
        "edit" => "Edited",
        "remove" => "Removed",
        "create" => {
            if b(row, "isSet") {
                "New Set"
            } else {
                "New scene"
            }
        }
        "source" => "Scene",
        "asset" | "import" => "Imported",
        "format" => "Project format",
        "transitions" => "Transitions",
        "create scene" => "Added scene",
        "create set" => "Added Set",
        _ => "Updated",
    };
    format!("{verb}  {}", s(row, "name"))
}
fn detail(row: &Value) -> String {
    let props = arr(row, "properties")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    if !props.is_empty() {
        return props.join(", ");
    }
    if let Some(after) = row.get("after") {
        let show = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_owned);
        return format!("{}   {} → {}", s(row, "field"), show(&row["before"]), show(after));
    }
    for key in ["detail", "kind", "label", "group", "source"] {
        if !s(row, key).is_empty() {
            return s(row, key).into();
        }
    }
    String::new()
}
impl Review {
    pub(in crate::desktop) fn open(app: &App) -> Result<Self> {
        let e = &app.e;
        let (id, draft) = e
            .proposal
            .as_ref()
            .filter(|(_, p)| p.revision == e.revision)
            .context("No pending proposal")?;
        let mut error = String::new();
        let task = match Comparison::start(e, id, app.preview.gpu()) {
            Ok(t) => Some(t),
            Err(err) => {
                error = err.to_string();
                None
            }
        };
        let sc = draft.project.source(s(&draft.report, "source"));
        let label = sc.map_or("Project", |o| if o.is_set { "Set" } else { "Scene" });
        let source = sc.map_or("", |o| o.name.as_str());
        let mut details = format!("{label}   ·   {source}");
        if let Some(t) = &task {
            let mode = if t.paired { "Before and after" } else { "Proposed" };
            details.push_str(&format!("   ·   {mode}   ·   {} frames", t.frames));
        }
        let count = int(&draft.report, "changeCount", 0).max(0) as usize;
        let mut changes = arr(&draft.report, "diff")
            .iter()
            .map(|v| (title(v), detail(v)))
            .collect::<Vec<_>>();
        if count > changes.len() {
            changes.push((
                format!("{} more changes", count - changes.len()),
                "Open the proposal document to see every value.".into(),
            ));
        }
        Ok(Self {
            token: id.clone(),
            heading: draft.label.clone(),
            details,
            changes,
            count,
            wide: false,
            texture: None,
            task,
            error,
        })
    }
    pub(super) fn height(screen: f32) -> f32 {
        (screen - 32.).clamp(415., 750.)
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let Some(task) = &mut self.task else { return };
        if let Some(result) = task.poll() {
            self.task = None;
            match result {
                Ok(grid) => {
                    let data = egui::ColorImage::from_rgb(
                        [grid.width() as usize, grid.height() as usize],
                        grid.as_raw(),
                    );
                    self.texture =
                        Some(ctx.load_texture("Draft comparison", data, egui::TextureOptions::LINEAR));
                }
                Err(e) => self.error = format!("{e:#}"),
            }
        } else {
            ctx.request_repaint_after(Duration::from_millis(35));
        }
    }
    #[cfg(debug_assertions)]
    pub(in crate::desktop) fn status(&self) -> Result<bool> {
        ensure!(self.error.is_empty(), "{}", self.error);
        Ok(self.texture.is_some())
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, app: &mut App, close: &mut bool) -> Result<bool> {
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        let valid = app
            .e
            .proposal
            .as_ref()
            .is_some_and(|(id, p)| id == &self.token && p.revision == app.e.revision);
        let extent = ctx.content_rect().size();
        let w = (extent.x - 26.).clamp(656., 1116.);
        let h = Self::height(extent.y);
        let f = sheet::Form::new(
            ui,
            &app.kit,
            vec2(w, h),
            "Review proposed changes",
            Icon::Mcp,
            close,
        );
        let c = f.c;
        let right_edge = w - 48.;
        f.text(0., 72., right_edge - 146., &self.heading, 16., c.ink);
        f.text(0., 92., right_edge - 146., &self.details, 12., c.secondary);
        if app
            .kit
            .button(
                ui,
                f.at(right_edge - 132., 75., 132., 31.),
                Button::new(
                    "details",
                    if self.wide {
                        "Show changes"
                    } else {
                        "Larger preview"
                    },
                )
                .enabled(self.texture.is_some()),
            )
            .clicked()
        {
            self.wide = !self.wide;
        }
        let side = if self.wide {
            0.
        } else {
            (w * 0.335).clamp(232., 336.)
        };
        let viewport = f.at(
            0.,
            121.,
            right_edge - if self.wide { 0. } else { side + 20. },
            h - 197.,
        );
        fill(&f.p, viewport, rgb(0x0a0c0f));
        if let Some(img) = &self.texture {
            picture(&f.p, fit_inside(viewport, img.aspect_ratio()), img.id());
        } else {
            let message = if self.error.is_empty() {
                "Preparing preview…"
            } else {
                self.error.as_str()
            };
            let g = f.p.layout(
                message.to_string(),
                font(14.),
                Color::WHITE,
                viewport.width() - 40.,
            );
            f.p.with_clip_rect(viewport)
                .galley(viewport.center() - g.size() * 0.5, g, Color::WHITE);
        }
        if !self.wide {
            let x = right_edge - side;
            let heading = if self.count == 1 {
                "1 change".to_string()
            } else {
                format!("{} changes", self.count)
            };
            f.text(x, 121., side, &heading, 14., c.ink);
            let list = f.at(x, 154., side, viewport.height() - 33.);
            let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(list));
            panel.set_clip_rect(list);
            panel.spacing_mut().item_spacing.y = 0.;
            mv_studio_ui::scroll_body("review diff").show_rows(
                &mut panel,
                50.,
                self.changes.len(),
                |ui, range| {
                    for i in range {
                        let (name, desc) = &self.changes[i];
                        let (r, row) = ui.allocate_exact_size(
                            vec2((ui.available_width() - 8.).max(10.), 50.),
                            Sense::hover(),
                        );
                        let p = ui.painter();
                        hline(p, r, r.top(), c.line);
                        for (dy, text, size, ink) in [(1., name, 13., c.ink), (21., desc, 12., c.secondary)] {
                            label(
                                p,
                                area(r, 0., dy, r.width(), 24.),
                                &ellipsis(p, text, size, r.width()),
                                size,
                                ink,
                            );
                        }
                        row.on_hover_text(format!("{name}\n{desc}"));
                    }
                },
            );
        }
        let note = if valid {
            "Apply as one edit. Close to leave it pending."
        } else {
            "The proposal has changed. Reopen it to review."
        };
        f.text(
            0.,
            h - 50.,
            right_edge - 260.,
            note,
            13.,
            if valid { c.secondary } else { c.red },
        );
        if app
            .kit
            .button(
                ui,
                f.at(right_edge - 246., h - 54., 94., 34.),
                Button::new("discard", "Discard")
                    .hint("Discard this proposal")
                    .enabled(valid),
            )
            .clicked()
        {
            app.e.finish_proposal(&self.token, false)?;
            *close = true;
        }
        let can = valid && !app.job.status().running && !app.e.in_gesture();
        let hit = app.kit.button(
            ui,
            f.at(right_edge - 144., h - 54., 144., 34.),
            Button::new("apply", "Apply changes")
                .icon(Icon::Check)
                .primary()
                .enabled(can),
        );
        Ok(can && hit.clicked())
    }
}
