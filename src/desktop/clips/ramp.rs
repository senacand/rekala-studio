// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::retime::{average, weight};

pub(super) struct Edit {
    mode: String,
    pairs: Vec<f64>,
    speed: f64,
    edited_rate: f64,
    selected: usize,
    from_trim: bool,
    touched: bool,
    start: Instant,
    drag: bool,
    clip_length: i32,
    exact: bool,
    entry: String,
}
fn ceiling(points: &[f64]) -> f32 {
    (points.iter().skip(1).step_by(2).copied().fold(1.5, f64::max) as f32 * 1.05).ceil()
}
fn draw(p: &Painter, g: Rect, points: &[f64], cap: f32, c: Palette) {
    let coords = (0..=64)
        .map(|n| {
            let t = f64::from(n) / 64.;
            pos2(
                g.left() + g.width() * t as f32,
                g.bottom() - g.height() * weight(points, t) as f32 / cap,
            )
        })
        .collect::<Vec<_>>();
    hline(
        p,
        g,
        g.bottom() - g.height() * (average(points) as f32) / cap,
        c.weak,
    );
    for pair in coords.windows(2) {
        let a = pair[0];
        let b = pair[1];
        p.add(egui::Shape::convex_polygon(
            vec![a, b, pos2(b.x, g.bottom()), pos2(a.x, g.bottom())],
            c.edge.gamma_multiply(0.13),
            Stroke::NONE,
        ));
    }
    p.add(egui::Shape::line(coords.clone(), Stroke::new(2., c.teal)));
    for q in points.as_chunks::<2>().0 {
        p.circle_filled(
            pos2(
                g.left() + g.width() * q[0] as f32,
                g.bottom() - g.height() * q[1] as f32 / cap,
            ),
            3.,
            c.teal,
        );
    }
}
pub(super) fn thumbnail(p: &Painter, r: Rect, curve: &Ramp, c: Palette) {
    let pts = if curve.points.is_empty() {
        SPEEDS[0].2
    } else {
        &curve.points
    };
    p.rect_filled(r, 4., c.field);
    draw(p, r.shrink(10.), pts, ceiling(pts), c);
}
fn log_position(weight: f64) -> f32 {
    ((weight / 0.05).ln() / 160_f64.ln()) as f32
}
fn weight_at(t: f32) -> f64 {
    (0.05 * 160_f64.powf(f64::from(t.clamp(0., 1.)))).clamp(0.05, 8.)
}
fn ratio(v: f64) -> String {
    format!(
        "{}×",
        format!("{:.2}", (v * 100.).round() / 100.)
            .trim_end_matches('0')
            .trim_end_matches('.')
    )
}
impl Edit {
    pub fn new(l: &Layer) -> Result<Self> {
        ensure!(
            matches!(&*l.kind, "audio" | "video"),
            "Choose a video or audio clip"
        );
        let orig = l.ramp().unwrap_or_default();
        let cut = orig.phase != 0. || (orig.span - f64::from((l.length - 1).max(1))).abs() > 0.001;
        let (mode, pairs, trim) = if orig.points.is_empty() {
            ("steady".to_owned(), SPEEDS[0].2.to_vec(), false)
        } else {
            (orig.name, orig.points, cut)
        };
        Ok(Self {
            mode,
            selected: (pairs.len() / 4) * 2,
            pairs,
            speed: l.speed,
            from_trim: trim,
            edited_rate: l.curve_speed(),
            start: Instant::now(),
            clip_length: l.length,
            touched: false,
            drag: false,
            exact: false,
            entry: String::new(),
        })
    }
    pub fn change(&self) -> Result<MediaEdit> {
        ensure!(self.touched, "Choose a speed curve or drag a point");
        if self.mode == "steady" {
            return Ok(MediaEdit::Ramp(json!("steady")));
        }
        ensure!(self.clip_length >= 2, "A speed curve needs at least two ticks");
        let draft = Ramp {
            span: 1.,
            points: self.pairs.clone(),
            ..Default::default()
        };
        draft.check(self.edited_rate)?;
        Ok(MediaEdit::Ramp(json!({"mode":self.mode,"points":self.pairs})))
    }
    fn manual(&mut self) {
        self.mode = "custom".into();
        self.touched = true;
    }
    fn add(&mut self, x: f64, y: f64) -> bool {
        if self.pairs.len() >= 32 {
            return false;
        }
        let Some((i, _)) = self
            .pairs
            .windows(4)
            .step_by(2)
            .enumerate()
            .find(|(_, p)| p[0] + 0.002 <= x && x <= p[2] - 0.002)
        else {
            return false;
        };
        self.selected = 2 * i + 2;
        self.pairs
            .splice(self.selected..self.selected, [x, y.clamp(0.05, 8.)]);
        self.manual();
        true
    }
    fn remove(&mut self) {
        if self.selected > 0 && self.selected + 2 < self.pairs.len() {
            self.pairs.drain(self.selected..self.selected + 2);
            self.selected -= 2;
            self.drag = false;
            self.exact = false;
            self.manual();
        }
    }
    fn choose(&mut self, id: &str, points: &[f64]) {
        self.mode = id.into();
        self.pairs = points.to_vec();
        self.selected = (points.len() / 4) * 2;
        self.drag = false;
        self.exact = false;
        self.touched = true;
        self.start = Instant::now();
    }
    fn draw_bank(&mut self, ui: &mut Ui, r: Rect, c: Palette) {
        graph::library(ui, r, SPEEDS.len(), 34., |ui| {
            for &(id, title, points) in SPEEDS {
                let rect = ui
                    .allocate_exact_size(vec2(ui.available_width(), 34.), Sense::hover())
                    .0;
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let item = area(rect, 0., 0., 169., 32.);
                let hit = click(ui, item, ("speed", id));
                if hit.clicked() {
                    self.choose(id, points);
                }
                let p = ui.painter();
                let active = self.mode == id;
                if active || hit.hovered() {
                    fill(p, item, if active { c.active } else { c.hover });
                }
                let path = (0..=24)
                    .map(|i| {
                        item.min
                            + vec2(
                                7. + i as f32 * 1.35,
                                22. - weight(points, f64::from(i) / 24.) as f32 * 5.,
                            )
                    })
                    .collect();
                p.add(egui::Shape::line(
                    path,
                    Stroke::new(1.45, if active { c.teal } else { c.secondary }),
                ));
                label(
                    p,
                    area(item, 49., 0., 115., 32.),
                    title,
                    13.,
                    if active { c.teal } else { c.ink },
                );
            }
        });
    }
    fn plot(&mut self, ui: &mut Ui, p: &Painter, g: Rect, c: Palette, phase: f64) {
        let loc = |t: f64, w: f64| {
            pos2(
                g.left() + g.width() * t as f32,
                g.bottom() - g.height() * log_position(w),
            )
        };
        let nearest = |pos: Pos2, points: &[f64]| {
            points
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
                .map(|(i, q)| (i * 2, loc(q[0], q[1]).distance(pos)))
                .filter(|(_, d)| *d <= 11.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|p| p.0)
        };
        let hit = region(ui, g.expand(10.), "ramp graph", Sense::drag());
        let hover = hit.hover_pos().and_then(|p| nearest(p, &self.pairs));
        if let Some(pos) = hit
            .interact_pointer_pos()
            .filter(|_| hit.is_pointer_button_down_on() || hit.drag_stopped_by(PointerButton::Primary))
        {
            let x = f64::from((pos.x - g.left()) / g.width()).clamp(0., 1.);
            let w = weight_at((g.bottom() - pos.y) / g.height());
            if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
                self.exact = false;
                if let Some(i) = nearest(pos, &self.pairs) {
                    self.selected = i;
                    self.drag = true;
                } else if g.contains(pos) {
                    self.drag = self.add(x, w);
                }
            } else if self.drag {
                let i = self.selected;
                if loc(self.pairs[i], self.pairs[i + 1]).distance(pos) > 0.35 {
                    if i > 0 && i + 2 < self.pairs.len() {
                        let min = self.pairs[i - 2] + 0.001;
                        let max = self.pairs[i + 2] - 0.001;
                        if min <= max {
                            self.pairs[i] = x.clamp(min, max);
                        }
                    }
                    self.pairs[i + 1] = w;
                    self.manual();
                }
            }
        }
        if !ui.input(|i| i.pointer.button_down(PointerButton::Primary)) {
            self.drag = false;
        }
        if self.drag {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if hit.hovered() {
            ui.ctx().set_cursor_icon(if hover.is_some() {
                CursorIcon::Grab
            } else {
                CursorIcon::Crosshair
            });
        }
        let mean = average(&self.pairs);
        let multiple = self.rate();
        for i in 0..=8 {
            vline(p, g, loc(f64::from(i) / 8., 1.).x, c.line);
        }
        for i in -3..=3 {
            let value = 2_f64.powi(i);
            let y = loc(0., value).y;
            hline(p, g, y, c.line);
            right(
                p,
                rect(g.left() - 53., y - 11., 45., 22.),
                &ratio(value * multiple),
                11.,
                c.secondary,
            );
        }
        p.line_segment([loc(0., mean), loc(1., mean)], Stroke::new(1.5, c.hover));
        let curve = (0..=136)
            .map(|i| {
                let u = f64::from(i) / 136.;
                loc(u, weight(&self.pairs, u))
            })
            .collect();
        p.add(egui::Shape::line(curve, Stroke::new(2.1, c.teal)));
        let at = loc(phase, weight(&self.pairs, phase));
        line(p, pos2(at.x, g.bottom()), at, c.ink);
        graph::diamond(p, at, 5.5, c.ink, c.base);
        for (i, q) in self.pairs.as_chunks::<2>().0.iter().enumerate() {
            let color = if self.selected == 2 * i {
                c.amber
            } else if hover == Some(2 * i) {
                c.ink
            } else {
                c.teal
            };
            graph::diamond(p, loc(q[0], q[1]), 8., color, c.base);
        }
        if let Some(i) = hover {
            hit.on_hover_text(format!(
                "{:.0}%    /    {}",
                100. * self.pairs[i],
                ratio(self.pairs[i + 1] * multiple)
            ));
        }
    }
    fn rate(&self) -> f64 {
        let speed = if self.touched {
            self.edited_rate
        } else {
            self.speed
        };
        speed.abs() / average(&self.pairs).max(1e-8)
    }
    pub fn height(h: f32) -> f32 {
        (h - 24.).clamp(408., 552.)
    }
    pub fn panel(&mut self, ui: &mut Ui, kit: &Kit, layer: &Layer, close: &mut bool) -> bool {
        let c = kit.colors;
        let screen = ui.ctx().content_rect().size();
        let size = vec2((screen.x - 30.).clamp(546., 794.), Self::height(screen.y));
        let desc = format!(
            "{}    /    {} fixed",
            ellipsis(ui.painter(), &layer.name, 13., size.x - 412.),
            timecode(layer.length)
        );
        let panel = graph::Panel::new(ui, kit, size, "Speed curve", &desc, close);
        let (r, p, edge, bottom) = (panel.r, &panel.pen, panel.edge, panel.bottom);
        let at = |x, y, w, h| area(r, x, y, w, h);
        let rows = ((size.y - 131.) / 34.).floor();
        self.draw_bank(ui, at(21., 64., 178., rows * 34.), c);
        let gx = 215.;
        let width = edge - gx;
        let g = at(gx + 55., 87., width - 72., size.y - 271.);
        fill(p, at(gx, 64., width, g.height() + 50.), c.base);
        let phase = ((self.start.elapsed().as_secs_f64() % 3.) / 2.65).min(1.);
        self.plot(ui, p, g, c, phase);
        let info = g.bottom() - r.top() + 30.;
        let index = self.selected;
        let (pos, level) = (self.pairs[index], self.pairs[index + 1]);
        let profile = SPEEDS.iter().find(|p| p.0 == self.mode).map_or("Custom", |p| p.1);
        let caption = format!(
            "{profile}    /    {:.0}%    /    {}",
            100. * pos,
            slim(level * self.rate())
        );
        let mut issue = None;
        let mut consumed = false;
        if self.exact {
            label(p, at(gx, info, 65., 26.), "Weight", 13., c.secondary);
            let mut first = self.entry.is_empty();
            if first {
                self.entry = value_str(level);
            }
            kit.input(
                ui,
                at(gx + 68., info, 94., 27.),
                &mut self.entry,
                TextField::new("weight")
                    .replace_on_focus(true)
                    .focus(std::mem::take(&mut first)),
            );
            let value = self
                .entry
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|n| (0.05..=8.).contains(n));
            if value.is_none() {
                issue = Some("Use a weight from 0.05 to 8.".to_owned());
            }
            let enter = ui.input(|i| i.key_pressed(Key::Enter));
            consumed = enter;
            if (kit
                .button(
                    ui,
                    at(gx + 170., info, 30., 27.),
                    Button::new("set-weight", "").icon(Icon::Check).hint("Set weight"),
                )
                .clicked()
                || enter)
                && let Some(v) = value
            {
                self.pairs[index + 1] = v;
                self.manual();
                self.exact = false;
            }
        } else {
            let text = at(gx, info, (width - 129.).min(measure(p, &caption, 13.) + 5.), 26.);
            label(p, text, &ellipsis(p, &caption, 13., text.width()), 13., c.ink);
            if click(ui, text, "selected point")
                .on_hover_text("Edit this point’s weight")
                .clicked()
            {
                self.entry.clear();
                self.exact = true;
            }
        }
        let remove = index > 0 && index + 2 < self.pairs.len();
        let bin = kit.button(
            ui,
            at(edge - 123., info, 123., 25.),
            Button::new("remove-point", "Delete point")
                .icon(Icon::Trash)
                .hint("Remove the selected point")
                .flat()
                .enabled(remove)
                .compact(),
        );
        if remove && (bin.clicked() || !self.exact && ui.input(|i| i.key_pressed(Key::Delete))) {
            self.remove();
        }
        let track = at(gx + 3., info + 43., width - 8., 2.);
        fill(p, track, c.hover);
        let phase = Ramp {
            points: self.pairs.clone(),
            span: 1.,
            ..Default::default()
        }
        .advance(phase);
        let x = if self.speed < 0. { 1. - phase } else { phase };
        graph::diamond(
            p,
            pos2(track.left() + x as f32 * track.width(), track.center().y),
            7.5,
            c.ink,
            c.raised,
        );
        let hint = "Click to add a point. Drag it up to speed through that part.";
        label(
            p,
            at(gx, info + 54., width, 26.),
            &ellipsis(p, hint, 12., width),
            12.,
            c.secondary,
        );
        if self.touched
            && let Err(err) = self.change()
        {
            issue = Some(err.to_string());
        }
        let message = issue.as_deref().unwrap_or(if self.from_trim && !self.touched {
            "Part of a longer ramp. Edits fit a new curve to this cut."
        } else {
            "Speed balances across the clip. Audio pitch follows speed."
        });
        let help = at(gx, info + 69., width, 26.);
        label(
            p,
            help,
            &ellipsis(p, message, 12., width),
            12.,
            if issue.is_none() { c.secondary } else { c.amber },
        );
        region(ui, help, "timing help", Sense::hover()).on_hover_text(message);
        if kit
            .button(
                ui,
                at(21., bottom - 31., 97., 31.),
                Button::new("reset-ramp", "Reset")
                    .icon(Icon::Reset)
                    .hint("Restore the original timing")
                    .flat()
                    .large(),
            )
            .clicked()
            && let Ok(source) = Self::new(layer)
        {
            *self = source;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        let valid = issue.is_none() && !self.exact;
        let ok = panel.buttons(ui, kit, valid, close);
        valid && (ok || !consumed && ui.input(|i| i.key_pressed(Key::Enter)))
    }
    pub fn changed(&self) -> bool {
        self.touched
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ramp_y_mapping_round_trip() {
        for i in 0..=100 {
            let y = i as f32 / 100.;
            assert!((log_position(weight_at(y)) - y).abs() < 1e-5);
        }
        assert_eq!(weight_at(-0.5), 0.05);
        assert_eq!(weight_at(1.1), 8.);
    }
}
