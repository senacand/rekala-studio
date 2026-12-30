// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::sheet::{self, Form, ratio};

fn folder_label(p: &Painter, dir: &Path) -> String {
    let txt = pretty_path(dir);
    if measure(p, &txt, 12.) <= 466. {
        return txt;
    }
    let prefix = dir
        .components()
        .next()
        .map(|x| x.as_os_str().to_string_lossy())
        .unwrap_or_default();
    let mut end = String::new();
    for part in dir.iter().rev() {
        let next = if end.is_empty() {
            part.to_string_lossy().into_owned()
        } else {
            format!("{}{}{}", part.to_string_lossy(), std::path::MAIN_SEPARATOR, end)
        };
        let label = format!("{}…{}{}", prefix, std::path::MAIN_SEPARATOR, next);
        if measure(p, &label, 12.) > 466. {
            break;
        }
        end = next;
    }
    if end.is_empty() {
        return ellipsis(p, &txt, 12., 466.);
    }
    format!("{}…{}{}", prefix, std::path::MAIN_SEPARATOR, end)
}
impl Options {
    fn destination(&mut self, e: &Editor, scene: &Source) {
        let ext = if self.image { "png" } else { "mp4" };
        let mut picker = rfd::FileDialog::new()
            .set_file_name(self.file.file_name().unwrap_or_default().to_string_lossy())
            .add_filter(if self.image { "PNG image" } else { "MP4 video" }, &[ext]);
        if let Some(folder) = self
            .file
            .parent()
            .and_then(|path| path.ancestors().find(|p| p.is_dir()))
        {
            picker = picker.set_directory(folder);
        }
        if let Some(path) = picker.save_file() {
            self.file = path.with_extension(ext);
            self.named = self
                .file
                .file_name()
                .is_none_or(|v| v.to_string_lossy() != file_name(&e.project, scene, self.image));
        }
    }
    fn sound_panel(&mut self, ui: &Ui, f: &Form<'_>, length: i32) {
        let c = f.c;
        let available = self.routes > 0;
        f.rule(431.);
        f.tag(451., "Audio");
        if !available {
            f.text(125., 449., 300., "Silent video", 13., c.secondary);
        } else {
            if f.kit
                .button(
                    ui,
                    f.at(125., 449., 115., 30.),
                    Button::new("stereo", "Stereo mix").choice(self.audio && !self.stems),
                )
                .clicked()
            {
                self.audio = true;
                self.stems = false;
            }
            if f.kit
                .button(
                    ui,
                    f.at(244., 449., 148., 30.),
                    Button::new("stems", "Mix + WAV stems").choice(self.audio && self.stems),
                )
                .clicked()
            {
                self.audio = true;
                self.stems = true
            }
            let mute = f.at(566., 449., 28., 30.);
            if f.kit
                .button(
                    ui,
                    mute,
                    Button::icon_only(
                        "output-sound",
                        if self.audio { Icon::Volume } else { Icon::Muted },
                        "Mute export audio",
                    )
                    .toggle(!self.audio),
                )
                .clicked()
            {
                self.audio = !self.audio
            }
            if self.solo {
                right(&f.p, f.at(395., 449., 160., 30.), "Solo active", 13., c.amber);
            }
        }
        let hint = if !available {
            "No audio clips in this range.".to_owned()
        } else if !self.audio {
            "Audio is excluded from this export.".into()
        } else if self.stems {
            let mb = f64::from(length) * 800. * 8. * (self.routes + 1) as f64 / 1_000_000.;
            let size = if mb >= 1000. {
                format!("{:.1} GB", mb / 1000.)
            } else {
                format!("{} MB", mb.ceil())
            };
            format!(
                "Stereo mix + {} aligned WAV {}   ·   48 kHz   ·   ≈ {size}",
                self.routes,
                if self.routes == 1 { "stem" } else { "stems" }
            )
        } else if self.solo {
            "Only soloed clips will be included.".into()
        } else {
            "AAC   ·   320 kbps   ·   Includes volume keys, fades and transitions".into()
        };
        f.text(
            125.,
            481.,
            466.,
            &hint,
            12.,
            if self.solo { c.amber } else { c.secondary },
        );
    }
    fn resolution(&mut self, ui: &mut Ui, kit: &Kit, rect: Rect, original: [u32; 2], [w, h]: [u32; 2]) {
        let hit = kit.dropdown(
            ui,
            rect,
            Dropdown::new("resolution", &format!("{w} × {h}")).field(Icon::Fit),
        );
        if let Some(edge) = kit.select_details(
            ui,
            &hit,
            232.,
            self.edge,
            sheet::resolutions(original, original, "Match scene")
                .map(|(id, [w, h], name)| (id, name, format!("{w} × {h}"))),
        ) {
            self.edge = edge;
        }
    }
    pub(in crate::desktop) fn panel(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        e: &Editor,
        adapter: &str,
        close: &mut bool,
        commit: &mut bool,
    ) -> Result<()> {
        if let Some(list) = &mut self.select {
            let mut back = std::mem::take(close);
            let decision = list.panel(ui, kit, &mut back);
            if back || decision.is_some() {
                self.select = None;
                ui.ctx().request_repaint();
            }
            if !back && let Some(field) = decision {
                self.change(e, field)?;
            }
            return Ok(());
        }
        let c = kit.colors;
        let f = Form::new(
            ui,
            kit,
            vec2(642., self.height()),
            if self.image {
                "Export frame"
            } else {
                "Export video"
            },
            Icon::Export,
            close,
        );
        let p = &f.p;
        let Some(scene) = e.project.source(&self.scope.source) else {
            f.text(
                0.,
                76.,
                590.,
                "The Scene is no longer available. Close this dialog and select a Scene.",
                14.,
                c.red,
            );
            return Ok(());
        };
        let size = self.size(e)?;
        let placed = !self.scope.layers.is_empty();
        let caption = format!(
            "{}    /    {}{}",
            scene.name,
            ratio(size),
            if placed { "    •    In context" } else { "" }
        );
        f.tag(79., "Scene");
        if f.kit
            .dropdown(
                ui,
                f.at(125., 76., 469., 34.),
                Dropdown::new("source", &caption).field(Icon::Layers),
            )
            .clicked()
        {
            self.scenes(e)
        }
        let audio_hint = if self.image {
            "PNG image".into()
        } else if placed {
            format!(
                "Trimmed placement with audio from {}",
                e.project
                    .source(&self.scope.clock)
                    .map_or("parent", |p| p.name.as_str())
            )
        } else if !e.focus.parents.is_empty() {
            "Scene audio   •   Choose In edit for parent audio".into()
        } else {
            "Scene audio, including nested clips".into()
        };
        f.text(125., 112., 469., &audio_hint, 12., c.secondary);
        f.tag(144., "Save to");
        let target = f.at(125., 141., 469., 34.);
        let filename = self.file.file_name().unwrap_or_default().to_string_lossy();
        if kit
            .button(
                ui,
                target,
                Button::new("filename", &ellipsis(p, &filename, 13., 413.))
                    .icon(Icon::Open)
                    .hint(&pretty_path(&self.file)),
            )
            .clicked()
        {
            self.destination(e, scene);
        }
        let dir = self.file.parent().unwrap_or(&e.root);
        f.text(125., 175., 469., &folder_label(p, dir), 12., c.secondary);
        region(ui, f.at(125., 175., 469., 24.), "target folder", Sense::hover())
            .on_hover_text(pretty_path(dir));
        if self.image {
            f.tag(214., "Resolution");
            self.resolution(
                ui,
                kit,
                f.at(125., 211., 203., 33.),
                scene.dimensions(&e.project),
                size,
            );
            *commit = f.footer(
                ui,
                &format!("Frame    /    {}", timecode(self.limits(e)[0])),
                c.secondary,
                "Export PNG",
                close,
            );
            return Ok(());
        }
        f.tag(212., "Range");
        if f.kit
            .button(
                ui,
                f.at(125., 210., 116., 30.),
                Button::new("full", if placed { "Placement" } else { "Full scene" }).choice(!self.range),
            )
            .clicked()
        {
            self.range = false
        }
        let marks = f.at(245., 210., 87., 30.);
        let available = self.marked.is_some();
        if f.kit
            .button(
                ui,
                marks,
                Button::new("marks", "In / Out")
                    .choice(available && self.range)
                    .enabled(available)
                    .hint(if available {
                        ""
                    } else {
                        "Mark a range on this timeline first."
                    }),
            )
            .clicked()
        {
            self.range = true;
        }
        let [first, last] = self.limits(e);
        right(
            p,
            f.at(338., 210., 256., 30.),
            &format!("{} – {}", timecode(first), timecode(last)),
            13.,
            c.secondary,
        );
        f.rule(260.);
        f.text(0., 276., 594., "VIDEO    /    MP4   ·   H.264", 11., c.secondary);
        f.tag(312., "Resolution");
        self.resolution(
            ui,
            kit,
            f.at(125., 309., 203., 33.),
            scene.dimensions(&e.project),
            size,
        );
        f.text(349., 312., 96., "Frame rate", 14., c.ink);
        let rate = kit.dropdown(
            ui,
            f.at(446., 309., 148., 33.),
            Dropdown::new("fps", &format!("{} fps", display_rate(self.rate))).field(Icon::Clock),
        );
        if let Some(code) = kit.select_details(ui, &rate, 209., self.rate, sheet::rates(Some(e.project.rate)))
        {
            self.rate = code;
        }
        f.tag(358., "Encoding");
        let cpu = self.encoder == "CPU";
        if f.kit
            .button(
                ui,
                f.at(125., 356., 115., 30.),
                Button::new("auto", "Automatic").choice(self.encoder == "Auto"),
            )
            .clicked()
        {
            self.encoder = "Auto".into()
        }
        if f.kit
            .button(
                ui,
                f.at(244., 356., 84., 30.),
                Button::new("cpu", "CPU").choice(cpu),
            )
            .clicked()
        {
            self.encoder = "CPU".into()
        }
        let device = match self.encoder.as_str() {
            "CPU" => "Software   /   x264",
            "Auto" => adapter.split('·').next().unwrap_or(adapter).trim(),
            other => other,
        };
        let device_rect = f.at(349., 356., 243., 30.);
        let advanced = click(ui, device_rect, "encoding settings")
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Choose the encoder or video quality");
        label(
            p,
            device_rect,
            &ellipsis(p, device, 12., 224.),
            12.,
            if advanced.hovered() { c.teal } else { c.secondary },
        );
        if advanced.hovered() {
            kit.icon(
                p,
                device_rect.right_center() - vec2(9., 0.),
                Icon::Down,
                14.,
                c.teal,
            );
        }
        if advanced.clicked() {
            self.advanced();
        }
        f.text(
            125.,
            390.,
            469.,
            match self.encoder.as_str() {
                "Auto" => "Checks GPU support for this export. Retries on CPU if needed.",
                "CPU" => "The GPU draws the scene. The CPU converts and encodes each frame.",
                _ => "Uses the selected hardware encoder. Switch to Automatic for CPU fallback.",
            },
            12.,
            c.secondary,
        );
        let len = last - first + 1;
        let info = self.sound(e);
        self.sound_panel(ui, &f, len);
        let count = Rate::from_code(self.rate)?.count(len);
        let (note, tone) = if let Err(err) = &info {
            (err.to_string(), c.red)
        } else {
            (format!("{count} frames    /    {}", timecode(len)), c.secondary)
        };
        *commit = f.footer(ui, &note, tone, "Export MP4", close) && info.is_ok();
        Ok(())
    }
}
