// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::audio;

impl Fields {
    pub(in crate::desktop) fn show_project(&mut self, source: &str, primary: &str) {
        self.asset = None;
        self.reveal = None;
        self.scroll = None;
        self.project = Some((source.into(), primary.into()));
    }
}

impl App {
    pub(in crate::desktop) fn music_guide_menu(&mut self) {
        let mut rows = vec![];
        if let Some(main) = self.e.project.source("main") {
            let mut pinned = false;
            let mut placed = std::collections::BTreeSet::new();
            for l in main
                .layers
                .iter()
                .filter(|l| l.kind == "audio" && !l.asset.is_empty())
            {
                placed.insert(l.asset.as_str());
                let on = b(audio::settings(l), "guide");
                if on {
                    pinned = true;
                    rows.insert(
                        0,
                        Entry::new(Icon::Music, "Show in Main", Action::ShowGuide(l.id.clone()))
                            .info("Guide", &l.name),
                    );
                    rows.insert(
                        1,
                        Entry::new(
                            Icon::Unlink,
                            "Unpin waveform",
                            Action::PinGuide(l.id.clone(), false),
                        )
                        .info("Guide", "Keep the sound in the mix"),
                    );
                }
                rows.push(
                    Entry::new(
                        if on { Icon::Check } else { Icon::Pin },
                        &l.name,
                        Action::PinGuide(l.id.clone(), true),
                    )
                    .info("Pin", format!("{}  ·  {}", timecode(l.start), timecode(l.length))),
                );
            }
            for file in self
                .e
                .project
                .assets
                .iter()
                .filter(|a| s(a, "kind") == "audio" && !placed.contains(s(a, "id")))
            {
                for fit in [false, true] {
                    rows.push(
                        Entry::new(
                            Icon::Music,
                            s(file, "name"),
                            Action::ChooseGuide(s(file, "id").into(), fit),
                        )
                        .info(
                            if pinned { "Replace guide" } else { "Add" },
                            if fit {
                                "Fit Main to this audio"
                            } else {
                                "Keep Main’s duration"
                            },
                        ),
                    );
                }
            }
        }
        rows.push(
            Entry::new(Icon::Import, "Import audio…", Action::Import)
                .info("Library", "Add a file to this project"),
        );
        self.show_menu("Choose a music guide", Pos2::ZERO, rows);
        if let Some(m) = &mut self.menu {
            m.presentation = Presentation::Picker;
        }
    }
    pub(super) fn project_panel(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter();
        let c = self.kit.colors;
        let title = area(r, 16., 0., r.width() - 32., 42.);
        label(p, title, "Project", 16., c.ink);
        if !self.e.focus.primary().is_empty()
            && self
                .kit
                .button(
                    ui,
                    area(r, r.width() - 98., 6., 87., 28.),
                    Button::new("back-project", "Selection")
                        .icon(Icon::Back)
                        .hint("Back to selection")
                        .flat()
                        .compact(),
                )
                .clicked()
        {
            self.fields.project = None
        }
        let w = r.width() - 32.;
        let doc = self.e.project.clone();
        let section = area(r, 0., 42., r.width(), r.height() - 42.);
        ScrollPanel::new("project inspector", section).show(ui, |ui| {
            let frame = ui.allocate_exact_size(vec2(w + 16., 365.), Sense::hover()).0;
            let at = |x: f32, y: f32, width: f32, height: f32| area(frame, x + 16., y - 94., width, height);
            let p = ui.painter();
            label(
                p,
                at(0., 104., w, 27.),
                &ellipsis(p, &doc.title, 16., w),
                16.,
                c.ink,
            );
            let format = at(0., 141., w, 67.);
            let hit = click(ui, format, "project format")
                .on_hover_text("Project settings · Aspect ratio, resolution and frame rate");
            fill(p, format, if hit.hovered() { c.raised } else { c.bar });
            let size = [doc.width, doc.height];
            let scale = 38. / doc.width.max(doc.height).max(1) as f32;
            let [width, height] = size.map(|v| (v as f32 * scale).round().max(6.));
            let outline =
                Rect::from_center_size(pos2(format.left() + 30., format.center().y), vec2(width, height));
            fill(p, outline, c.teal);
            fill(p, outline.shrink(1.5), c.active);
            let aspect = super::super::sheet::ratio(size);
            let name = dialogs::format::name(size);
            label(
                p,
                at(60., 148., w - 90., 26.),
                &ellipsis(p, &format!("{aspect} {name}"), 14., w - 90.),
                14.,
                c.ink,
            );
            label(
                p,
                at(60., 170., w - 88., 26.),
                &format!(
                    "{} × {}   /   {} fps",
                    doc.width,
                    doc.height,
                    display_rate(doc.rate)
                ),
                12.,
                c.secondary,
            );
            self.kit.icon(
                p,
                pos2(format.right() - 15., format.center().y),
                Icon::Edit,
                16.,
                if hit.hovered() { c.teal } else { c.secondary },
            );
            if hit.clicked() {
                self.action(Action::Settings);
            }
            let guide = doc.source("main").and_then(|main| {
                main.layers
                    .iter()
                    .find(|l| l.kind == "audio" && b(audio::settings(l), "guide"))
            });
            let audio = at(0., 250., w, 33.);
            label(p, at(0., 219., w, 26.), "Music guide", 13., c.secondary);
            let hit = click(ui, audio, "project music guide")
                .on_hover_text("Pin the waveform of a music clip for editing in nested scenes");
            if hit.hovered() {
                fill(p, audio, c.raised)
            }
            let text = guide.map_or("Choose a music clip", |l| l.name.as_str());
            let duration = guide.map(|l| timecode(l.length)).unwrap_or_default();
            let info = if guide.is_none() {
                0.
            } else {
                measure(p, &duration, 12.) + 12.
            };
            self.kit.icon(
                p,
                at(0., 250., 26., 32.).center(),
                Icon::Music,
                17.,
                if guide.is_some() { c.teal } else { c.secondary },
            );
            label(
                p,
                at(29., 253., w - info - 55., 26.),
                &ellipsis(p, text, 13., w - info - 55.),
                13.,
                c.ink,
            );
            label(
                p,
                at(w - info - 23., 253., info, 26.),
                &duration,
                12.,
                c.secondary,
            );
            self.kit.icon(
                p,
                pos2(audio.right() - 12., audio.center().y),
                Icon::Down,
                15.,
                c.secondary,
            );
            if hit.clicked() {
                self.action(Action::MusicGuide)
            }
            fill(p, at(0., 294., w, 1.), c.line);
            label(p, at(0., 303., w, 26.), "Project folder", 13., c.secondary);
            let path = pretty_path(&self.e.root);
            let folder = self.e.root.file_name().and_then(|n| n.to_str()).unwrap_or(&path);
            if self
                .kit
                .button(
                    ui,
                    at(-4., 331., w - 30., 31.),
                    Button::new("project-folder", &ellipsis(p, folder, 13., w - 66.))
                        .icon(Icon::Open)
                        .hint(&path)
                        .flat(),
                )
                .clicked()
            {
                self.action(Action::OpenFolder);
            }
            if self
                .kit
                .button(
                    ui,
                    at(w - 31., 331., 31., 31.),
                    Button::icon_only("copy-folder", Icon::Copy, "Copy project folder path"),
                )
                .clicked()
            {
                ui.ctx().copy_text(path.clone());
                self.notify("Copied the project path", false);
            }
            let text = at(0., 368., w, 24.);
            label(p, text, &ellipsis(p, &path, 12., w), 12., c.secondary);
            region(ui, text, "project path", Sense::hover()).on_hover_text(&path);
            let note = p.layout(
                if self.e.project.assets.iter().any(|a| media::links::external(a)) {
                    "Choose File → Collect linked videos before you move or back up the project folder."
                } else {
                    "To move or back up this project, copy the entire folder."
                }
                .into(),
                font(13.),
                c.secondary,
                w,
            );
            p.galley(at(0., 404., w, 68.).min, note, c.secondary);
        });
    }
}
