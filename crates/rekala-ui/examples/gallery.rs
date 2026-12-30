// SPDX-License-Identifier: MPL-2.0
//! Live reference for UI authors. Run with cargo run -p rekala-ui --example gallery.
use anyhow::{Result, ensure};
use egui::{Context, Id, Rect, Ui, vec2};
use rekala_ui::{metrics as m, *};

#[path = "gallery/capture.rs"]
mod capture;
#[path = "gallery/settings.rs"]
mod settings;
use settings::{Decision, Playback};

enum Popup {
    Shape(List<usize>),
    Settings(Playback),
}

const LIBRARY: [(Icon, &str); 6] = [
    (Icon::Assets, "Assets"),
    (Icon::Clips, "Scenes"),
    (Icon::World, "Sets"),
    (Icon::Type, "Text"),
    (Icon::Sparkles, "Effects"),
    (Icon::Script, "Scripts"),
];
const SHAPES: [(Icon, &str, &str); 4] = [
    (Icon::Landscape, "Landscape", "16:9"),
    (Icon::Portrait, "Shorts", "9:16"),
    (Icon::Square, "Square", "1:1"),
    (Icon::Portrait, "Portrait", "4:5"),
];

const BLENDS: [&str; 5] = ["Normal", "Multiply", "Screen", "Overlay", "Soft light"];
const FIELD_PANEL_HEIGHT: f32 = 249.;

struct Gallery {
    kit: Kit,
    capture: Option<capture::Screenshot>,
    tab: usize,
    playing: bool,
    playing_allowed: bool,
    repeat: bool,
    title: String,
    duration: i32,
    opacity: u8,
    blend: usize,
    shape: usize,
    popup: Option<Popup>,
    palette: bool,
    filter: String,
    feedback: String,
}

impl Gallery {
    fn new(ctx: &Context, options: capture::Options) -> Result<Self> {
        let mut app = Self {
            kit: Kit::new(ctx, options.light)?,
            capture: options.capture,
            tab: 0,
            playing: false,
            playing_allowed: true,
            repeat: true,
            title: "Opening shot".to_owned(),
            shape: 0,
            duration: 120,
            opacity: 72,
            blend: 0,
            popup: None,
            palette: false,
            filter: String::new(),
            feedback: String::new(),
        };
        if options.picker {
            app.choose_shape();
        } else if options.settings {
            app.settings();
        }
        Ok(app)
    }

    fn header(&mut self, ui: &Ui, r: Rect) {
        let c = self.kit.colors;
        let p = ui.painter();
        fill(p, r, c.bar);
        hline(p, r, r.bottom() - 1., c.line);
        let mut row = ToolRow::new(r.shrink2(vec2(24., 14.)));
        self.kit.toolbar_logo(p, row.take(119., 0.));
        row.divider(ui, c.line, 20.);
        let theme = row.tail(194., 8.);
        if self
            .kit
            .button(
                ui,
                row.tail(112., 8.),
                Button::new("draft", "Settings").icon(Icon::Sliders),
            )
            .clicked()
        {
            self.settings();
        }
        label(p, row.take(300., 0.), "Component gallery", 16., c.ink);
        for ((light, icon, title), part) in segments(
            theme,
            &[(false, Icon::Moon, "Dark"), (true, Icon::Sun, "Light")],
            2.,
            |_| 1.,
        ) {
            let selected = self.kit.is_light() == light;
            if self
                .kit
                .button(
                    ui,
                    part,
                    Button::new(("theme", light), title).icon(icon).choice(selected),
                )
                .clicked()
                && !selected
            {
                self.kit.theme(ui.ctx(), light);
            }
        }
    }

    fn controls(&mut self, ui: &Ui, r: Rect) {
        let c = self.kit.colors;
        let content = section(ui, r, c, "Buttons and tabs");
        let mut row = ToolRow::new(area(content, 0., 1., content.width(), 32.));
        let (caption, icon) = if self.playing {
            ("Pause", Icon::Pause)
        } else {
            ("Play", Icon::Play)
        };
        let play = Button::new("transport", caption)
            .icon(icon)
            .primary()
            .enabled(self.playing_allowed);
        if self.kit.button(ui, row.take(100., m::GROUP_GAP), play).clicked() {
            self.playing = !self.playing;
        }
        let repeat = Button::new("loop", "Loop").icon(Icon::Loop).toggle(self.repeat);
        if self.kit.button(ui, row.take(96., m::GROUP_GAP), repeat).clicked() {
            self.repeat = !self.repeat;
        }
        if self
            .kit
            .button(
                ui,
                row.take(80., m::GAP),
                Button::new("reset", "Reset").icon(Icon::Reset).flat(),
            )
            .clicked()
        {
            self.repeat = true;
            self.playing = false;
            self.playing_allowed = true;
            self.opacity = 72;
            self.blend = 0;
            self.tab = 0;
        }
        row.divider(ui, c.line, 12.);
        let copy = Button::icon_only("copy-title", Icon::Copy, "Copy title").enabled(!self.title.is_empty());
        if self.kit.button(ui, row.take(32., m::GROUP_GAP), copy).clicked() {
            let value = self.title.clone();
            self.copy(ui.ctx(), &value);
        }
        self.kit.button(
            ui,
            row.take(104., 0.),
            Button::new("disabled", "Locked")
                .icon(Icon::Locked)
                .enabled(false),
        );
        if row.remaining() >= 128. {
            let status = Button::new("preview-info", "Preview ready")
                .icon(Icon::Shot)
                .status(true)
                .hint("Show preview details");
            if self.kit.button(ui, row.tail(120., 0.), status).clicked() {
                let (_, format, ratio) = SHAPES[self.shape];
                self.feedback = format!("{format} · {ratio} · {} frames", self.duration);
            }
        }
        let enable = area(content, 0., 45., content.width(), 26.);
        if self
            .kit
            .checkbox(
                ui,
                enable,
                "can-play",
                "Enable playback",
                &mut self.playing_allowed,
            )
            .changed()
        {
            self.playing &= self.playing_allowed;
        }
        let nav = area(content, 0., 112., content.width(), 39.);
        let density = Navigation::for_width(nav.width());
        hline(ui.painter(), r, nav.bottom(), c.line);
        for (index, ((glyph, text), cell)) in segments(nav, &LIBRARY, 1., |_| 1.).enumerate() {
            let action = Button::new(("page", glyph), text)
                .icon(glyph)
                .tab(self.tab == index);
            if self.kit.navigation_tab(ui, cell, density, action).clicked() {
                self.tab = index;
            }
        }
        let info = match density {
            Navigation::Row => "Inline tabs",
            Navigation::Stacked { .. } => "Stacked tabs",
        };
        label(
            ui.painter(),
            area(content, 0., 161., content.width(), 23.),
            &format!("{info}  ·  {:.0} pt available", nav.width()),
            m::COMPACT,
            c.secondary,
        );
    }

    fn fields(&mut self, ui: &mut Ui, r: Rect) {
        let c = self.kit.colors;
        let content = section(ui, r, c, "Inspector fields");
        let field = |index: f32, label_text: &str| {
            let (head, cell) = field_columns(area(content, 0., index * 38., content.width(), 32.), 0.30);
            label(ui.painter(), head, label_text, m::BODY, c.secondary);
            cell
        };
        let input = field(0., "Title");
        let shape = field(1., "Format");
        let time = field(2., "Duration");
        let blend = field(4., "Blend mode");
        self.kit
            .input(ui, input, &mut self.title, TextField::new("title"));
        let (icon, title, ratio) = SHAPES[self.shape];
        if self
            .kit
            .dropdown(
                ui,
                shape,
                Dropdown::new("format", &format!("{title}  ·  {ratio}")).field(icon),
            )
            .clicked()
        {
            self.choose_shape();
        }
        self.kit.number(
            ui,
            time,
            &mut self.duration,
            NumberField::new("duration", 1..=3600).suffix(" f"),
        );
        self.kit.adjustment_at(
            ui,
            area(content, 0., 114., content.width(), 32.),
            "Opacity",
            &mut self.opacity,
            NumberField::new("opacity", 0..=100).suffix("%"),
        );
        if let Some(value) = self.kit.select_at(
            ui,
            blend,
            Dropdown::new("blend", BLENDS[self.blend]).hint("Blend mode"),
            self.blend,
            BLENDS.into_iter().enumerate(),
        ) {
            self.blend = value;
        }
    }

    fn choose_shape(&mut self) {
        let choices = SHAPES
            .iter()
            .enumerate()
            .map(|(i, &(icon, title, ratio))| Choice::new(title, ratio, icon, i == self.shape, i))
            .collect();
        self.popup = Some(Popup::Shape(
            List::new("Frame shape", choices).search_hint("Find a format"),
        ));
    }

    fn settings(&mut self) {
        self.popup = Some(Popup::Settings(Playback {
            enabled: self.playing_allowed,
            repeat: self.repeat,
            duration: self.duration,
        }));
    }
    fn modal(&mut self, ctx: &Context) {
        let Some(popup) = &mut self.popup else {
            return;
        };
        let menu = match popup {
            Popup::Shape(picker) => picker,
            Popup::Settings(draft) => {
                match draft.show(ctx, &self.kit) {
                    Decision::KeepEditing => {}
                    Decision::Discard => self.popup = None,
                    Decision::Apply => {
                        self.playing_allowed = draft.enabled;
                        self.playing &= draft.enabled;
                        self.repeat = draft.repeat;
                        self.duration = draft.duration;
                        self.popup = None;
                    }
                }
                return;
            }
        };
        let mut back = false;
        let reply = self
            .kit
            .modal(Id::unique("shape picker"), 0., ModalStyle::Dialog)
            .show(ctx, |ui| menu.panel(ui, &self.kit, &mut back));
        if let Some(index) = reply.inner {
            self.shape = index;
        }
        if reply.inner.is_some() || back || reply.should_close() {
            self.popup = None;
        }
    }
    fn colors(&mut self, ui: &Ui, r: Rect) {
        let c = self.kit.colors;
        let content = section(ui, r, c, "Color roles");
        let switch = area(r, r.width() - 221., 11., 202., 27.);
        let groups = [(false, "Controls"), (true, "Feedback")];
        let current = self.palette;
        for ((feedback, title), cell) in segments(switch, &groups, 2., |_| 1.) {
            let tab = Button::new(("palette", feedback), title).tab(current == feedback);
            if self.kit.button(ui, cell, tab).clicked() {
                self.palette = feedback;
            }
        }
        let colors = if self.palette {
            [
                ("Green", c.green),
                ("Amber", c.amber),
                ("Red", c.red),
                ("Blue", c.blue),
                ("Violet", c.violet),
                ("Focus", c.focus),
                ("Playhead", c.playhead),
                ("Wave", c.audio_wave),
            ]
        } else {
            [
                ("Base", c.base),
                ("Control", c.control),
                ("Hover", c.hover),
                ("Ink", c.ink),
                ("Active", c.active),
                ("Teal", c.teal),
                ("Accent", c.accent),
                ("Pressed", c.hot),
            ]
        };
        let p = ui.painter();
        let row = area(content, 0., 0., content.width(), content.height());
        for ((name, color), part) in segments(row, &colors, 12., |_| 1.) {
            let chip = area(part, 0., 1., part.width(), 38.);
            let hex = format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b());
            let hit = click(ui, part, ("swatch", name));
            hit.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Copy {name} {hex}"))
            });
            fill(p, chip, color);
            border(p, chip, if hit.hovered() { c.teal } else { c.line });
            if hit.has_focus() {
                focus_ring(p, chip, c, 2.);
            }
            label(p, area(part, 0., 46., part.width(), 19.), name, m::BODY, c.ink);
            label(
                p,
                area(part, 0., 66., part.width(), 17.),
                &hex,
                m::COMPACT,
                c.secondary,
            );
            if hit.on_hover_text("Copy hex value").clicked() {
                self.copy(ui.ctx(), &hex);
            }
        }
    }

    fn icons(&mut self, ui: &mut Ui) {
        let query = self.filter.trim().to_ascii_lowercase();
        let icons: Vec<_> = Icon::ALL
            .iter()
            .copied()
            .filter(|name| name.name().to_ascii_lowercase().contains(&query))
            .collect();
        let capacity = ((ui.available_width() - 40.) / 42.).floor().max(1.) as usize;
        let rows = icons.len().div_ceil(capacity).max(1);
        let columns = if rows > 2 {
            icons.len().div_ceil(rows)
        } else {
            capacity
        };
        let r = full_row(ui, 71. + rows as f32 * 39.);
        let c = self.kit.colors;
        let content = section(ui, r, c, &format!("Icons  ·  {}", icons.len()));
        let search = area(r, r.width() - 278., 11., 258., 30.);
        let filter = TextField::search("filter", "Find an icon", SearchLayout::Panel);
        if self
            .kit
            .input(ui, search, &mut self.filter, filter)
            .editor
            .changed()
        {
            ui.ctx().request_repaint();
        }
        let cell = content.width() / columns as f32;
        if icons.is_empty() {
            center(ui.painter(), content, "No matching icons", m::BODY, c.secondary);
        }
        for (i, &icon) in icons.iter().enumerate() {
            let name = icon.name();
            let col = (i % columns) as f32;
            let row = (i / columns) as f32;
            let r = area(content, col * cell + 2., row * 39., cell - 4., 36.);
            if !ui.is_rect_visible(r) {
                continue;
            }
            let desc = Button::icon_only(("copy-icon", name), icon, name);
            if self.kit.button(ui, r, desc).clicked() {
                self.copy(ui.ctx(), &format!("Icon::{name}"));
            }
        }
    }
    fn copy(&mut self, ctx: &Context, value: &str) {
        ctx.copy_text(value.to_owned());
        self.feedback = format!("Copied {value}");
    }
    fn body(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let c = self.kit.colors;
        fill(ui.painter(), r, c.base);
        self.header(ui, area(r, 0., 0., r.width(), 60.));
        let body = area(r, 20., 60., r.width() - 22., r.height() - 99.);
        ScrollPanel::new("gallery", body)
            .gutter(body.width() - 18.)
            .gap(16.)
            .show(ui, |ui| {
                ui.add_space(16.);
                if ui.available_width() >= 760. {
                    let span = full_row(ui, FIELD_PANEL_HEIGHT);
                    let width = (span.width() * 0.35).clamp(306., 400.);
                    let mut row = ToolRow::new(span);
                    let fields = row.tail(width, 16.);
                    self.controls(ui, row.take(row.remaining(), 0.));
                    self.fields(ui, fields);
                } else {
                    let buttons = full_row(ui, FIELD_PANEL_HEIGHT);
                    self.controls(ui, buttons);
                    let fields = full_row(ui, FIELD_PANEL_HEIGHT);
                    self.fields(ui, fields);
                }
                let colors = full_row(ui, 153.);
                self.colors(ui, colors);
                self.icons(ui);
                ui.add_space(8.);
            });
        let status = area(r, 0., r.height() - 39., r.width(), 39.);
        fill(ui.painter(), status, c.bar);
        hline(ui.painter(), status, status.top(), c.line);
        let guide = if self.feedback.is_empty() {
            "Copy a color value or an Icon name for Rust."
        } else {
            &self.feedback
        };
        label(
            ui.painter(),
            status.shrink2(vec2(22., 0.)),
            &ellipsis(ui.painter(), guide, m::COMPACT, status.width() - 230.),
            m::COMPACT,
            c.secondary,
        );
        right(
            ui.painter(),
            status.shrink2(vec2(22., 0.)),
            "rekala-ui",
            m::COMPACT,
            c.teal,
        );
    }
}
fn section(ui: &Ui, r: Rect, c: Palette, title: &str) -> Rect {
    let p = ui.painter();
    fill(p, r, c.panel);
    border(p, r, c.line);
    label(p, area(r, 20., 10., r.width() - 40., 30.), title, 15., c.ink);
    area(r, 20., 52., r.width() - 40., r.height() - 66.)
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.body(ui));
        self.modal(ui.ctx());
        if let Some(result) = self.capture.as_mut().and_then(|shot| shot.poll(ui.ctx())) {
            self.capture = None;
            if let Err(err) = result {
                eprintln!("Snapshot failed: {err}");
            }
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
fn main() -> Result<()> {
    let opts = capture::Options::parse()?;
    let file = opts.capture.as_ref().map(|s| s.path.clone());
    let viewport = egui::ViewportBuilder::default()
        .with_visible(file.is_none())
        .with_min_inner_size([650., 480.])
        .with_inner_size(if opts.narrow { [820., 921.] } else { [1052., 846.] });
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        dithering: false,
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Rekala Studio · Components",
        options,
        Box::new(move |cc| Ok(Box::new(Gallery::new(&cc.egui_ctx, opts)?))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Some(path) = file {
        ensure!(image::open(&path).is_ok(), "Failed to capture {}", path.display());
    }
    Ok(())
}
