// SPDX-License-Identifier: MPL-2.0
//! The color dialog edits a draft. Its snapshot is taken once, off the UI thread.
use super::*;
use std::sync::mpsc::{self, Receiver, TryRecvError};
const PRESETS: [u32; 40] = [
    0xffffff, 0xe3e7ec, 0xc2c9d2, 0x93a0b6, 0x697687, 0x495364, 0x2b3545, 0x1b2232, 0x0a0d14, 0x000000,
    0xffe7e9, 0xffebce, 0xfff6c2, 0xd8ffd0, 0xc7fff0, 0xcafaff, 0xd6e7ff, 0xddd7ff, 0xf6d9ff, 0xffd7eb,
    0xff5270, 0xff984a, 0xffdb49, 0x90e768, 0x25dd9a, 0x32e2e9, 0x499cff, 0x846aff, 0xe16dff, 0xff60bc,
    0x9f1838, 0xb55520, 0x986c00, 0x377829, 0x187455, 0x067081, 0x1d54bb, 0x5133ac, 0x8c2f9d, 0xad216c,
];
type Rgb = [u8; 3];
fn hex([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
fn parse(text: &str) -> Option<Rgb> {
    let word = text.trim();
    let digits = word.strip_prefix('#').unwrap_or(word);
    if digits.len() != 6 || !digits.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}
fn ink([r, g, b]: Rgb) -> Color {
    Color::from_rgb(r, g, b)
}
fn rgb_hsv(h: f32, s: f32, v: f32) -> Rgb {
    egui::ecolor::rgb_from_hsv((h, s, v)).map(|c| (255. * c).round() as u8)
}
fn grad(p: &Painter, b: Rect, colors: [Color; 4]) {
    let mut quad = egui::Mesh::default();
    for (at, color) in [b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom()]
        .into_iter()
        .zip(colors)
    {
        quad.colored_vertex(at, color);
    }
    quad.add_triangle(0, 1, 2);
    quad.add_triangle(0, 2, 3);
    p.add(quad);
}
enum Sample {
    Waiting,
    Loading(Receiver<Result<image::RgbaImage>>),
    Ready(image::RgbaImage, egui::TextureHandle),
    Unavailable(String),
}
impl Sample {
    fn fetch(&mut self, app: &App, ctx: &egui::Context) {
        if let Self::Loading(task) = self {
            *self = match task.try_recv() {
                Ok(Ok(image)) => {
                    let tex = kit::load(ctx, "Frame sampler", &image);
                    Self::Ready(image, tex)
                }
                Ok(Err(e)) => Self::Unavailable(e.to_string()),
                Err(TryRecvError::Disconnected) => Self::Unavailable("No frame available".into()),
                Err(TryRecvError::Empty) => return,
            };
        }
        if !matches!(self, Self::Waiting) {
            return;
        }
        let view = if app.e.focus.workspace == Workspace::World {
            app.shot.as_ref()
        } else {
            Some(&app.preview)
        };
        let Some(view) = view else {
            *self = Self::Unavailable("Turn on the camera preview to sample the shot.".into());
            return;
        };
        if !view.valid(&app.e) {
            return;
        }
        let Some(f) = view.frame() else { return };
        let gpu = view.gpu();
        let tex = f.texture.clone();
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::sync_channel(1);
        *self = match std::thread::Builder::new()
            .name("Color sampler".into())
            .spawn(move || {
                let _ = tx.send(gpu.pixels(&tex));
                ctx.request_repaint();
            }) {
            Ok(_) => Self::Loading(rx),
            Err(e) => Self::Unavailable(e.to_string()),
        };
    }
    fn show(&self, ui: &Ui, r: Rect, kit: &Kit) -> Option<Rgb> {
        let c = kit.colors;
        let p = ui.painter();
        let w = r.width() - 48.;
        vline(p, r.shrink2(vec2(0., 16.)), r.left(), c.weak);
        label(p, area(r, 24., 17., w, 26.), "Sample from frame", 17., c.ink);
        let plate = area(r, 24., 59., w, 376.);
        fill(p, plate, c.base);
        let Self::Ready(img, tex) = self else {
            let msg = if let Sample::Unavailable(err) = self {
                &err[..]
            } else {
                "Waiting for current frame"
            };
            center(p, plate, &ellipsis(p, msg, 13., w - 12.), 13., c.secondary);
            return None;
        };
        let picture_rect = fit_inside(plate, tex.aspect_ratio());
        picture(p, picture_rect, tex.id());
        label(
            p,
            area(r, 24., 451., w, 26.),
            "Click a color in the picture.",
            14.,
            c.ink,
        );
        label(
            p,
            area(r, 24., 477., w, 26.),
            "Includes visible layers and effects.",
            13.,
            c.secondary,
        );
        let response =
            click(ui, picture_rect, "sample rendered frame").on_hover_cursor(CursorIcon::Crosshair);
        let pt = response.hover_pos().or_else(|| response.interact_pointer_pos())?;
        let uv = (pt - picture_rect.min) / picture_rect.size();
        let x = (uv.x.clamp(0., 1.) * img.width() as f32)
            .floor()
            .min(img.width().saturating_sub(1) as f32) as u32;
        let y = (uv.y.clamp(0., 1.) * img.height() as f32)
            .floor()
            .min(img.height().saturating_sub(1) as f32) as u32;
        let [rr, gg, bb, _] = img.get_pixel_checked(x, y)?.0;
        let glass = area(
            plate,
            if pt.x < plate.center().x { w - 93. } else { 8. },
            8.,
            85.,
            85.,
        );
        let px = vec2(1. / img.width() as f32, 1. / img.height() as f32);
        let at = pos2((x as f32 + 0.5) * px.x, (y as f32 + 0.5) * px.y);
        fill(p, glass.expand(2.), c.weak);
        p.image(
            tex.id(),
            glass,
            Rect::from_center_size(at, px * 17.),
            Color::WHITE,
        );
        p.circle_stroke(glass.center(), 7., Stroke::new(3., Color::BLACK));
        p.circle_stroke(glass.center(), 7., Stroke::new(1.5, Color::WHITE));
        fill(p, area(glass, 0., 85., 85., 23.), c.panel);
        center(p, area(glass, 0., 85., 85., 23.), &hex([rr, gg, bb]), 12., c.ink);
        response.clicked().then_some([rr, gg, bb])
    }
}
enum Destination {
    Track {
        layer: String,
        keys: [String; 3],
    },
    Material {
        asset: String,
        input: String,
        alpha: Option<f64>,
    },
}
pub(in crate::desktop) struct PaletteEdit {
    destination: Destination,
    title: String,
    initial: Rgb,
    field: String,
    h: f32,
    s: f32,
    v: f32,
    first: bool,
    sample: Sample,
    epoch: u64,
    tick: i32,
    scene: String,
    details: bool,
}
impl PaletteEdit {
    pub(in crate::desktop) fn new(e: &Editor, l: &Layer, keys: [&str; 3], title: &str) -> Self {
        let initial = keys.map(|k| (l.f(k, e.focus.time, 0.).clamp(0., 1.) * 255.).round() as u8);
        let heading = match title {
            "Appearance" | "Fill" => "Layer color".to_owned(),
            "Outline" => "Backing color".to_owned(),
            _ => format!("{title} color"),
        };
        Self::init(
            e,
            Destination::Track {
                layer: l.id.clone(),
                keys: keys.map(str::to_owned),
            },
            heading,
            initial,
        )
    }
    pub(in crate::desktop) fn material(
        e: &Editor,
        asset: &str,
        input: &str,
        title: &str,
        initial: Rgb,
        alpha: Option<f64>,
    ) -> Self {
        Self::init(
            e,
            Destination::Material {
                asset: asset.into(),
                input: input.into(),
                alpha,
            },
            title.into(),
            initial,
        )
    }
    fn init(e: &Editor, destination: Destination, title: String, initial: Rgb) -> Self {
        let (h, s, v) = egui::ecolor::hsv_from_rgb(initial.map(|u| f32::from(u) / 255.));
        Self {
            destination,
            title,
            initial,
            field: hex(initial),
            h,
            s,
            v,
            first: true,
            sample: Sample::Waiting,
            epoch: e.epoch,
            tick: e.focus.time,
            scene: e.focus.source.clone(),
            details: e.live && !e.active().is_some_and(|s| s.is_set),
        }
    }
    fn pick(&mut self, col: Rgb, set_field: bool) {
        let (h, s, v) = egui::ecolor::hsv_from_rgb(col.map(|u| f32::from(u) / 255.));
        if s > 0. {
            self.h = h
        }
        self.s = s;
        self.v = v;
        if set_field {
            self.field = hex(col);
        }
    }
    fn current(&self, e: &Editor) -> bool {
        self.epoch == e.epoch && self.tick == e.focus.time && self.scene == e.focus.source
    }
    pub(super) fn apply(&self, e: &mut Editor) -> Result<()> {
        ensure!(
            self.current(e),
            "The target frame changed. Close this picker and choose the color again."
        );
        let chosen = parse(&self.field).context("Enter a six-digit color, such as #73E3DF")?;
        if chosen == self.initial {
            return Ok(());
        }
        e.edit("Change color", |p, f, _| {
            match &self.destination {
                Destination::Track { layer, keys } => {
                    for (k, v) in keys.iter().zip(chosen) {
                        edit_value(p, f, layer, k, f64::from(v) / 255., false, false)?;
                    }
                }
                Destination::Material { asset, input, alpha } => {
                    let mut rgb = chosen.map(|v| f64::from(v) / 255.).to_vec();
                    rgb.extend(*alpha);
                    p.edit_material(asset, &serde_json::json!({"values":{(input):rgb}}))?;
                }
            }
            Ok(())
        })
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, app: &App, close: &mut bool, was_open: bool) -> bool {
        let kit = &app.kit;
        let c = kit.colors;
        let p = ui.painter().clone();
        let p = &p;
        let screen = ui.ctx().content_rect().width();
        let extra = if self.details && screen >= 886. {
            (screen - 544.).min(432.)
        } else {
            0.
        };
        let r = ui.allocate_exact_size(vec2(492. + extra, 538.), Sense::hover()).0;
        fill(p, r, c.panel);
        label(p, area(r, 24., 17., 326., 26.), &self.title, 19., c.ink);
        let old = area(r, 368., 15., 50., 28.);
        if click(ui, old, "restore color")
            .on_hover_text("Restore original color")
            .clicked()
        {
            self.pick(self.initial, true);
        }
        if extra > 0. && self.current(&app.e) {
            self.sample.fetch(app, ui.ctx());
            if let Some(col) = self.sample.show(ui, area(r, 492., 0., extra, 538.), kit) {
                self.pick(col, true);
            }
        }
        let square = area(r, 24., 59., 402., 198.);
        let strip = area(r, 442., 59., 26., 198.);
        for (bounds, hue) in [(square, false), (strip, true)] {
            let hit = region(ui, bounds, ("adjust HSV", hue), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::Crosshair);
            if (hit.clicked() || hit.dragged() || hit.is_pointer_button_down_on())
                && let Some(pt) = hit.interact_pointer_pos()
            {
                let pos = (pt - bounds.min) / bounds.size();
                if hue {
                    self.h = pos.y.clamp(0., 1.);
                } else {
                    self.s = pos.x.clamp(0., 1.);
                    self.v = 1. - pos.y.clamp(0., 1.);
                }
                self.field = hex(rgb_hsv(self.h, self.s, self.v));
            }
        }
        for (j, col) in PRESETS.iter().enumerate() {
            let rect = area(
                r,
                24. + (j % 10) as f32 * 45.,
                278. + (j / 10) as f32 * 27.,
                39.,
                22.,
            );
            let [_, rr, gg, bb] = col.to_be_bytes();
            let pick = [rr, gg, bb];
            let hit = click(ui, rect, ("color", j))
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(hex(pick));
            if hit.hovered() {
                fill(p, rect.expand(2.), c.teal)
            }
            fill(p, rect, ink(pick));
            if hit.clicked() {
                self.pick(pick, true);
            }
        }
        label(p, area(r, 24., 405., 102., 26.), "Hex color", 14., c.secondary);
        let before = self.field.clone();
        kit.input(
            ui,
            area(r, 126., 401., 342., 34.),
            &mut self.field,
            TextField::new("color hex").focus(std::mem::take(&mut self.first)),
        );
        let valid = parse(&self.field);
        if before != self.field
            && let Some(value) = valid
        {
            self.pick(value, false)
        }
        let pure = ink(rgb_hsv(self.h, 1., 1.));
        grad(p, square, [Color::WHITE, pure, pure, Color::WHITE]);
        grad(
            p,
            square,
            [Color::TRANSPARENT, Color::TRANSPARENT, Color::BLACK, Color::BLACK],
        );
        for i in 0..6 {
            let a = ink(rgb_hsv(i as f32 / 6., 1., 1.));
            let b = ink(rgb_hsv((i + 1) as f32 / 6., 1., 1.));
            grad(p, area(strip, 0., i as f32 * 33., 26., 33.), [a, a, b, b]);
        }
        let cursor = square.min + vec2(self.s * square.width(), (1. - self.v) * square.height());
        p.circle_stroke(cursor, 6., Stroke::new(4., c.base));
        p.circle_stroke(cursor, 6., Stroke::new(2., Color::WHITE));
        let y = strip.height() * self.h;
        fill(p, area(strip, -3., y - 2., 32., 5.), Color::BLACK);
        fill(p, area(strip, -2., y, 30., 2.), Color::WHITE);
        fill(p, old, ink(self.initial));
        fill(
            p,
            old.translate(vec2(50., 0.)),
            ink(rgb_hsv(self.h, self.s, self.v)),
        );
        let current = self.current(&app.e);
        let problem = if !current {
            "The frame changed. Reopen the color picker."
        } else if valid.is_none() {
            "Enter a six-digit color, such as #73E3DF."
        } else {
            ""
        };
        label(p, area(r, 24., 440., 444., 28.), problem, 13., c.amber);
        if kit
            .button(ui, area(r, 197., 482., 96., 34.), Button::new("cancel", "Cancel"))
            .clicked()
        {
            *close = true;
        }
        let ok = problem.is_empty();
        let apply = kit
            .button(
                ui,
                area(r, 300., 482., 168., 34.),
                Button::new("apply", "Apply color").primary().enabled(ok),
            )
            .clicked();
        ok && !*close && (apply || was_open && ui.input(|i| i.key_pressed(Key::Enter)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_round_trip() {
        for value in PRESETS {
            let [_, r, g, b] = value.to_be_bytes();
            let bytes = [r, g, b];
            assert_eq!(parse(&hex(bytes)), Some(bytes));
            let (h, s, v) = egui::ecolor::hsv_from_rgb(bytes.map(|x| f32::from(x) / 255.));
            assert_eq!(rgb_hsv(h, s, v), bytes);
        }
        assert_eq!(parse(" fg15b6 "), None);
        assert_eq!(parse("+12345"), None);
        assert_eq!(parse("ff2e5F"), Some([255, 46, 95]));
    }
}
