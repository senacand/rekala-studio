// SPDX-License-Identifier: MPL-2.0
//! Interactive views of the ordinary color-grade channels. Curves use the
//! same monotone Hermite interpolation as the GPU color pass.
use super::*;

const BANDS: [(&str, f32); 8] = [
    ("Red", 0.),
    ("Orange", 30.),
    ("Yellow", 60.),
    ("Green", 120.),
    ("Cyan", 180.),
    ("Blue", 235.),
    ("Purple", 275.),
    ("Pink", 325.),
];
const WHEELS: [(&str, &str, &str); 3] = [
    ("Shadows", "low", "balance"),
    ("Midtones", "mid", "blend"),
    ("Highlights", "high", "protect"),
];
const CURVES: [&str; 4] = ["Master", "Red", "Green", "Blue"];
const PAGES: [&str; 4] = ["Adjust", "HSL", "Wheels", "Curves"];
#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct Panel {
    page: usize,
    band: usize,
    zone: usize,
    curve: usize,
}
impl Panel {
    pub(super) fn reveal(&mut self, k: &str) {
        if let Some(i) = CURVES
            .iter()
            .position(|name| k.strip_prefix("curve").is_some_and(|s| s.starts_with(name)))
        {
            self.page = 3;
            self.curve = i;
        } else if let Some(i) = WHEELS.iter().position(|(_, prefix, extra)| {
            k == *extra || matches!(k.strip_prefix(prefix), Some("X" | "Y" | "Level"))
        }) {
            self.page = 2;
            self.zone = i;
        } else if let Some(i) = BANDS
            .iter()
            .position(|(band, _)| matches!(k.strip_suffix(band), Some("hue" | "sat" | "lum")))
        {
            self.page = 1;
            self.band = i;
        } else {
            self.page = 0;
        }
    }
    fn contains(self, key: &str) -> bool {
        let mut found = Panel::default();
        found.reveal(key);
        self.page == found.page
            && match found.page {
                1 => self.band == found.band,
                2 => self.zone == found.zone,
                3 => self.curve == found.curve,
                _ => true,
            }
    }
}
fn level(v: [f32; 5], x: f32) -> f32 {
    let slope = |i: usize| -> f32 {
        if i == 0 {
            return v[1] - v[0];
        }
        if i >= 4 {
            return v[4] - v[3];
        }
        let a = v[i] - v[i - 1];
        let b = v[i + 1] - v[i];
        if a * b <= 0. { 0. } else { 2. * a * b / (a + b) }
    };
    let t = x.clamp(0., 1.) * 4.;
    let i = (t as usize).min(3);
    let (l, h) = (slope(i), slope(i + 1));
    let d = v[i + 1] - v[i];
    let t = t - i as f32;
    v[i] + t * (l + t * (3. * d - 2. * l - h + t * (l + h - 2. * d)))
}
fn wheel_color(h: f32, edge: bool) -> Color {
    let t = h.rem_euclid(1.) * 6.;
    let f = t.fract();
    let [r, g, b] = match t as i32 {
        0 => [1., f, 0.],
        1 => [1. - f, 1., 0.],
        2 => [0., 1., f],
        3 => [0., 1. - f, 1.],
        4 => [f, 0., 1.],
        _ => [1., 0., 1. - f],
    };
    let shade = |v: f32| {
        if edge {
            (229.5 * v).round() as u8
        } else {
            (44. + 201. * v).round() as u8
        }
    };
    Color::from_rgb(shade(r), shade(g), shade(b))
}
fn graph_pos(box_: Rect, u: f32, v: f32) -> Pos2 {
    pos2(box_.left() + u * box_.width(), box_.bottom() - v * box_.height())
}
fn cap(d: Vec2) -> Vec2 {
    d / d.length().max(1.)
}
fn pad(p: &Painter, r: Rect, knob: Vec2) {
    let radius = r.width() * 0.5;
    let origin = r.center();
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(origin, Color::from_gray(230));
    for i in 0..=120 {
        let h = i as f32 / 120.;
        mesh.colored_vertex(
            origin + Vec2::angled(-std::f32::consts::TAU * h) * radius,
            wheel_color(h, true),
        );
        if i != 0 {
            mesh.add_triangle(0, i, i + 1)
        }
    }
    p.add(egui::Shape::mesh(mesh));
    let target = origin + cap(knob) * radius;
    for v in [Vec2::X, Vec2::Y] {
        p.line_segment([origin - v * 5., origin + v * 5.], Stroke::new(1., Color::BLACK));
    }
    p.line_segment([origin, target], Stroke::new(1.2, Color::BLACK));
    p.circle(target, 6., Color::TRANSPARENT, Stroke::new(2.6, Color::BLACK));
    p.circle(target, 5., Color::TRANSPARENT, Stroke::new(1.6, Color::WHITE));
}
fn chart(p: &Painter, r: Rect, c: Palette, tone: Color, values: [f32; 5]) {
    fill(p, r, c.base);
    border(p, r, c.line);
    let at = |x, y| graph_pos(r, x, y);
    line(p, at(0., 0.), at(1., 1.), c.weak);
    for i in 1..4 {
        let x = i as f32 / 4.;
        line(p, at(x, 0.), at(x, 1.), c.line);
        line(p, at(0., x), at(1., x), c.line);
    }
    p.add(egui::Shape::line(
        (0..=96)
            .map(|i| {
                let x = i as f32 / 96.;
                at(x, level(values, x))
            })
            .collect(),
        Stroke::new(1.75, tone),
    ));
    for (i, &v) in values.iter().enumerate() {
        graph::diamond(p, at(i as f32 / 4., v), 6.2, tone, c.base);
    }
}

impl App {
    fn grade_gesture(&mut self, l: &Layer, hit: &Response, values: &[(&str, f64)]) {
        if l.locked || !(hit.clicked() || hit.dragged()) {
            return;
        }
        let op = |p: &mut Project, f: &mut Focus| -> Result<()> {
            let target = p.source_mut(&f.source)?.layer_mut(&l.id)?;
            target.editable()?;
            for (k, v) in values {
                target.set(k, f.time, *v)?;
            }
            Ok(())
        };
        let result = if hit.clicked() {
            self.e.edit("Adjust color", |p, f, _| op(p, f))
        } else {
            if hit.drag_started() {
                self.e.begin_gesture("Adjust color");
            }
            if !self.e.in_gesture() {
                return;
            }
            self.e.gesture(op)
        };
        self.finish(result);
    }
    fn wheel_control(&mut self, ui: &mut Ui, l: &Layer, zone: usize, r: Rect) {
        let (_, prefix, _) = WHEELS[zone];
        let side = r.width();
        let (x, y) = (format!("{prefix}X"), format!("{prefix}Y"));
        let t = self.e.focus.time;
        let v = vec2(l.f(&x, t, 0.), -l.f(&y, t, 0.));
        pad(ui.painter(), r, v);
        let hit = region(ui, r.expand(4.), ("wheel", &l.id, zone), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        if let Some(pos) = hit.interact_pointer_pos() {
            let down = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
            if down.distance(r.center()) <= side * 0.5 + 5. {
                let d = cap((pos - r.center()) * (2. / side));
                self.grade_gesture(l, &hit, &[(&x, f64::from(d.x)), (&y, -f64::from(d.y))]);
            }
        }
    }
    fn curve_control(&mut self, ui: &mut Ui, l: &Layer, i: usize, r: Rect) {
        let c = self.kit.colors;
        let tone = [c.ink, c.red, c.green, c.blue][i];
        let keys: [String; 5] = std::array::from_fn(|n| format!("curve{}{n}", CURVES[i]));
        let values = std::array::from_fn(|j| l.f(&keys[j], self.e.focus.time, j as f32 / 4.).clamp(0., 1.));
        chart(ui.painter(), r, c, tone, values);
        let hit = region(
            ui,
            r.expand(6.),
            ("grade chart", &l.id, i),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::ResizeVertical);
        if let Some(pos) = hit.interact_pointer_pos() {
            let down = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
            let index = ((down.x - r.left()) / r.width().max(1.) * 4.)
                .round()
                .clamp(0., 4.) as usize;
            let v = ((r.bottom() - pos.y) / r.height().max(1.)).clamp(0., 1.);
            self.grade_gesture(l, &hit, &[(&keys[index], f64::from(v))]);
        }
    }
    pub(super) fn color_grade(&mut self, ui: &mut Ui, r: Rect, l: &Layer) {
        let mut selection = self.fields.grade;
        let w = r.width() - 1.;
        let tw = (w + 2.) / 4.;
        for (i, page) in PAGES.iter().enumerate() {
            if self
                .kit
                .button(
                    ui,
                    area(r, i as f32 * tw, 0., tw - 2., 27.),
                    Button::new(("grade-page", i), page)
                        .tab(selection.page == i)
                        .compact(),
                )
                .clicked()
            {
                selection.page = i;
            }
        }
        let strip = area(r, 0., 31., w - 30., 26.);
        match selection.page {
            0 => {
                if self
                    .kit
                    .button(
                        ui,
                        strip,
                        Button::new("grade-presets", "Color presets")
                            .icon(Icon::Sliders)
                            .hint("Apply a color preset")
                            .flat()
                            .enabled(!l.locked)
                            .compact(),
                    )
                    .clicked()
                {
                    let entries = self
                        .e
                        .lib
                        .all("grades")
                        .iter()
                        .map(|g| {
                            Entry::new(
                                Icon::Sliders,
                                s(g, "name"),
                                Action::Grade(l.id.clone(), s(g, "id").into()),
                            )
                        })
                        .collect();
                    self.show_menu("Color presets", strip.left_bottom(), entries);
                }
            }
            1 => {
                let cell = strip.width() / 8.;
                for (i, (name, hue)) in BANDS.iter().enumerate() {
                    let swatch = area(strip, i as f32 * cell, 0., cell - 2., 26.);
                    let button = self
                        .kit
                        .choice_tile(ui, swatch, ("grade hue", i), name, i == selection.band)
                        .on_hover_text(*name);
                    if button.clicked() {
                        selection.band = i;
                    }
                    let ink = wheel_color(*hue / 360., false);
                    if i == selection.band {
                        ui.painter().circle_filled(swatch.center(), 4., ink);
                    }
                    ui.painter().circle_stroke(
                        swatch.center(),
                        if button.hovered() { 8. } else { 7. },
                        Stroke::new(2.5, ink),
                    );
                }
            }
            page => {
                let labels: &[&str] = if page == 2 {
                    &["Shadows", "Midtones", "Highlights"]
                } else {
                    &CURVES
                };
                let cell = strip.width() / labels.len() as f32;
                let selected = if page == 2 {
                    &mut selection.zone
                } else {
                    &mut selection.curve
                };
                for (i, title) in labels.iter().enumerate() {
                    let field = area(strip, i as f32 * cell, 0., cell - 2., 25.);
                    let show = ellipsis(ui.painter(), title, 11., field.width() - 2.);
                    if self
                        .kit
                        .button(
                            ui,
                            field,
                            Button::new(("grade-band", i), &show)
                                .hint(title)
                                .choice(*selected == i)
                                .text_size(11.),
                        )
                        .clicked()
                    {
                        *selected = i;
                    }
                }
            }
        }
        self.fields.grade = selection;
        let lib = self.e.lib.clone();
        let Some(spec) = lib.entry("effects", "colorGrade") else {
            return;
        };
        let controls = arr(spec, "params");
        let entries = controls
            .iter()
            .map(|p| s(p, "id"))
            .filter(|&k| k == "strength" || selection.contains(k))
            .collect::<Vec<_>>();
        if self
            .kit
            .button(
                ui,
                area(r, w - 28., 31., 28., 26.),
                Button::icon_only(
                    "reset-grade",
                    Icon::Reset,
                    match selection.page {
                        0 => "Reset adjustments on this tab",
                        1 => "Reset this color band",
                        2 => "Center this wheel",
                        _ => "Reset this curve",
                    },
                )
                .enabled(!l.locked),
            )
            .clicked()
        {
            let result = self.e.edit("Reset color adjustments", |p, f, _| {
                let layer = p.source_mut(&f.source)?.layer_mut(&l.id)?;
                layer.editable()?;
                for spec in controls {
                    let k = s(spec, "id");
                    if k != "strength" && selection.contains(k) {
                        layer.set(k, f.time, n(spec, "value", 0.))?;
                    }
                }
                Ok(())
            });
            self.finish(result)
        }
        // The palette stays in place while the channels scroll. The header
        // reserves at least three rows for numeric adjustments on short screens.
        let mut y = 62.;
        if selection.page >= 2 {
            y = 60.;
            let h = (w * 0.68).min(156.).min(r.height() + 5. - 31. - 125.);
            if h >= 60. {
                if selection.page == 2 {
                    self.wheel_control(ui, l, selection.zone, area(r, (w - h) * 0.5, y + 4., h, h));
                } else {
                    self.curve_control(ui, l, selection.curve, area(r, 10., y + 9., w - 20., h - 10.));
                }
                y += h + 13.;
            }
        }
        let mut keys = entries;
        keys.extend(
            l.order
                .iter()
                .map(String::as_str)
                .filter(|k| *k != "text" && !controls.iter().any(|v| s(v, "id") == *k)),
        );
        keys.retain(|k| l.prop(k).is_some());
        let body = area(r, 0., y, w + 15., (r.height() - y).max(0.));
        let height = row_stride((body.height() - 1.).max(0.), keys.len());
        let max_rows = (body.height() / height).floor().max(1.);
        let body = if keys.len() as f32 > max_rows {
            area(body, 0., 0., body.width(), (max_rows * height).min(body.height()))
        } else {
            body
        };
        ScrollPanel::new(("grade panel", &l.id, selection), body)
            .gutter(w + 1.)
            .gap(metrics::GAP)
            .show(ui, |ui| {
                for k in keys {
                    let row = full_row(ui, height - 4.);
                    self.property_in_view(ui, row, l, k);
                }
            });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_hits_knots_and_does_not_overshoot() {
        let knots = [0.15, 0.4, 0.3, 0.7, 1.];
        for i in 0..=100 {
            let x = i as f32 / 100.;
            let at = (i / 25).min(3);
            let y = level(knots, x);
            assert!(y >= knots[at].min(knots[at + 1]) - 1e-5 && y <= knots[at].max(knots[at + 1]) + 1e-5);
            if i % 25 == 0 {
                assert!((knots[i / 25] - y).abs() < 1e-5);
            }
        }
    }
    #[test]
    fn every_control_has_exactly_one_home() -> Result<()> {
        let cat = Catalog::load()?;
        let spec = cat.entry("effects", "colorGrade").context("No grade")?;
        let groups = std::iter::once(Panel::default())
            .chain((0..8).map(|band| Panel {
                page: 1,
                band,
                ..Default::default()
            }))
            .chain((0..3).map(|zone| Panel {
                page: 2,
                zone,
                ..Default::default()
            }))
            .chain((0..4).map(|curve| Panel {
                page: 3,
                curve,
                ..Default::default()
            }))
            .collect::<Vec<_>>();
        for p in arr(spec, "params") {
            let k = s(p, "id");
            assert_eq!(groups.iter().filter(|g| g.contains(k)).count(), 1, "{k}");
        }
        assert_eq!(
            groups
                .iter()
                .map(|g| arr(spec, "params")
                    .iter()
                    .filter(|p| g.contains(s(p, "id")))
                    .count())
                .collect::<Vec<_>>(),
            [16, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 5]
        );
        Ok(())
    }
}
