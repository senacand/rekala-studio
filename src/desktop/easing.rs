// SPDX-License-Identifier: MPL-2.0
//! The graph previews the same interpolation that the renderer evaluates.
//! A dialog never holds a live write to the project. Its targets are pinned
//! when it opens so another client's selection can't redirect an edit.
use super::graph::diamond;
use super::*;
use rekala_studio::keyframes::KeyEdit;

pub(super) struct Curve {
    source: String,
    epoch: u64,
    targets: BTreeSet<KeyRef>,
    scope: String,
    track: String,
    initial: String,
    initial_mixed: bool,
    ease: String,
    slopes: [f64; 2],
    whole: bool,
    can_extend: bool,
    mixed: bool,
    start: Instant,
    paused: Option<f64>,
    range: [f64; 4],
    unit: String,
    fields: [String; 4],
    focus_first: bool,
    reveal: bool,
    issue: Option<&'static str>,
}
fn name(id: &str) -> &'static str {
    match id {
        "cubic" => "Cubic",
        "" => "Smooth",
        _ => animation::CURVES
            .iter()
            .find(|(k, _)| *k == id)
            .map_or("Custom", |p| p.1),
    }
}
type Segment = (KeyRef, i32, String, [f64; 2]);
fn segment(l: &Layer, k: &str, frame: i32) -> Result<Option<Segment>> {
    let prop = l.prop(k).context("Select an animated property")?;
    let track = &prop.track;
    ensure!(!l.locked && !track.locked, "Unlock {} to change easing", l.name);
    ensure!(
        !track.hold && !matches!(prop.kind.as_str(), "choice" | "toggle" | "text"),
        "This property uses stepped values"
    );
    let idx = track
        .keys
        .binary_search_by_key(&frame, |k| k.frame)
        .map_err(|_| anyhow::anyhow!("Select a keyframe"))?;
    let (Some(a), Some(b)) = (track.keys.get(idx), track.keys.get(idx + 1)) else {
        return Ok(None);
    };
    let id = a.ease.clone();
    let factor = if (b.value - a.value).abs() > 1e-10 {
        f64::from(b.frame - a.frame) / (b.value - a.value)
    } else {
        0.
    };
    Ok(Some((
        KeyRef {
            layer: l.id.clone(),
            property: k.to_owned(),
            time: frame,
        },
        b.frame,
        id,
        [a.out_slope * factor, b.in_slope * factor],
    )))
}
impl Curve {
    pub fn new(e: &Editor) -> Result<Self> {
        let scene = e.scene()?;
        let mut selected = Vec::new();
        if e.focus.keys.is_empty() {
            let l = e.current().context("Select an animated property first")?;
            let prop = l
                .prop(&e.focus.channel)
                .context("Select an animated property first")?;
            let keys = &prop.track.keys;
            ensure!(
                keys.len() >= 2,
                "Add two keyframes to {} to edit the motion between them",
                prop.label
            );
            let idx = keys
                .partition_point(|k| k.frame <= e.focus.time)
                .saturating_sub(1)
                .min(keys.len() - 2);
            if let Some(a) = keys.get(idx)
                && let Some(entry) = segment(l, &e.focus.channel, a.frame)?
            {
                selected.push(entry);
            }
        } else {
            for key in &e.focus.keys {
                let l = scene.layer(&key.layer).context("This layer has been removed")?;
                if let Some(entry) = segment(l, &key.property, key.time)? {
                    selected.push(entry);
                }
            }
            if selected.is_empty()
                && e.focus.keys.len() == 1
                && let Some(last) = e.focus.keys.first()
            {
                let l = scene.layer(&last.layer).context("Select an animated layer")?;
                let t = &l.prop(&last.property).context("Select a property")?.track;
                if let Some(prev) = t.keys.iter().rev().nth(1)
                    && let Some(entry) = segment(l, &last.property, prev.frame)?
                {
                    selected.push(entry);
                }
            }
        }
        let (first, end, id, slopes) = selected.first().context("Select the first key of an interval")?;
        let l = scene.layer(&first.layer).context("Select an animated layer")?;
        let prop = l.prop(&first.property).context("Select a property")?;
        let scope = if selected.len() == 1 {
            format!(
                "{}     {}   →   {}",
                prop.label,
                timecode(first.time),
                timecode(*end)
            )
        } else {
            format!("{} intervals   ·   Preview of {}", selected.len(), prop.label)
        };
        let from = prop.at(first.time);
        let to = prop.at(*end);
        let mixed = selected.iter().any(|s| s.2 != *id);
        let track = if prop.track.curve.is_empty() {
            "smooth".to_owned()
        } else {
            prop.track.curve.clone()
        };
        let fields = formatted(default_fields(if id.is_empty() { &track } else { id }));
        Ok(Self {
            source: e.focus.source.clone(),
            epoch: e.epoch,
            scope,
            initial: id.clone(),
            initial_mixed: mixed,
            fields,
            track,
            whole: false,
            can_extend: selected.len() == 1 && prop.track.keys.len() > 2,
            ease: id.clone(),
            slopes: *slopes,
            mixed,
            targets: selected.into_iter().map(|v| v.0).collect(),
            start: Instant::now(),
            paused: None,
            range: [from, to, prop.min, prop.max],
            unit: s(&prop.meta, "unit").to_owned(),
            focus_first: true,
            reveal: true,
            issue: None,
        })
    }
    pub fn apply(&self, e: &mut Editor) -> Result<()> {
        ensure!(
            self.epoch == e.epoch && self.source == e.focus.source,
            "The project changed. Reopen Keyframe easing."
        );
        ensure!(!self.mixed, "Choose a curve first");
        ensure!(self.issue.is_none(), "Correct the control values");
        let mut keys = self.targets.clone();
        if self.whole
            && let Some(first) = keys.first().cloned()
        {
            let track = &e
                .scene()?
                .layer(&first.layer)
                .and_then(|l| l.prop(&first.property))
                .context("Property unavailable")?
                .track;
            keys = track
                .keys
                .iter()
                .take(track.keys.len().saturating_sub(1))
                .map(|v| KeyRef {
                    time: v.frame,
                    ..first.clone()
                })
                .collect();
        }
        let saved = e.focus.clone();
        e.edit_keys(keys, KeyEdit::Ease(self.ease.clone()))?;
        e.focus = saved;
        Ok(())
    }
    fn effective(&self) -> &str {
        if self.ease.is_empty() {
            &self.track
        } else {
            &self.ease
        }
    }
    fn choose(&mut self, id: &str) {
        self.mixed = false;
        self.ease = id.into();
        self.fields = formatted(default_fields(self.effective()));
        self.issue = None;
        self.focus_first = true;
        self.start = Instant::now();
        self.paused = None;
    }
    fn edit(&mut self, [x, y, z, w]: [f64; 4]) {
        self.issue = None;
        self.mixed = false;
        self.ease = format!("bezier({x:.6},{y:.6},{z:.6},{w:.6})");
    }
    fn read_fields(&mut self) {
        match parse_fields(&self.fields) {
            Ok(q) => self.edit(q),
            Err(msg) => self.issue = Some(msg),
        }
    }
    fn value(&self, t: f64) -> f64 {
        let curve = self.effective();
        let mut v = animation::progress(curve, t);
        if curve == "cubic" {
            v += t * (1. - t) * ((1. - t) * self.slopes[0] - t * self.slopes[1]);
        }
        v
    }
    pub fn height(h: f32) -> f32 {
        (h - 24.).clamp(390., 530.)
    }
    pub fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool, opened: bool) -> bool {
        let c = kit.colors;
        let screen = ui.ctx().content_rect().size();
        let size = vec2((screen.x - 30.).clamp(546., 768.), Self::height(screen.y));
        let panel = graph::Panel::new(ui, kit, size, "Animation curve", &self.scope, close);
        let (r, p, edge, bottom) = (panel.r, &panel.pen, panel.edge, panel.bottom);
        let at = |x, y, w, h| area(r, x, y, w, h);
        let rows = ((r.height() - 137.) / 33.).floor().max(3.);
        self.presets(ui, c, at(21., 66., 178., rows * 33.));
        let gx = 221.;
        let width = edge - gx;
        let g = at(gx + 36., 83., width - 52., r.height() - 248.);
        let face = at(gx, 66., width, g.height() + 35.);
        self.graph(ui, p, kit, g, face);
        let y = face.bottom() - r.top() + 45.;
        let stride = (width + 8.) * 0.25;
        let mut changed = false;
        let first = std::mem::take(&mut self.focus_first);
        for (i, (txt, field)) in ["X1", "Y1", "X2", "Y2"]
            .into_iter()
            .zip(self.fields.iter_mut())
            .enumerate()
        {
            let x = gx + i as f32 * stride;
            label(p, at(x, y, 26., 26.), txt, 12., c.secondary);
            let before = field.clone();
            let mut focus = first && i == 0;
            kit.input(
                ui,
                at(x + 25., y, stride - 33., 28.),
                field,
                TextField::new(txt).focus(std::mem::take(&mut focus)),
            );
            changed |= *field != before;
        }
        if changed {
            self.read_fields();
        }
        let hint = if self.mixed {
            "Choose a curve to apply to all selected intervals."
        } else if animation::handles(self.effective()).is_some() {
            "X sets time. Y sets progress and can overshoot."
        } else {
            "Edit a handle value to switch to a custom Bézier curve."
        };
        let help = self.issue.unwrap_or(hint);
        let hint_r = at(gx, y + 35., width, 27.);
        label(
            p,
            hint_r,
            &ellipsis(p, help, 12., width),
            12.,
            if self.issue.is_some() {
                c.amber
            } else {
                c.secondary
            },
        );
        region(ui, hint_r, "hint", Sense::hover()).on_hover_text(help);
        if kit
            .button(
                ui,
                at(21., bottom - 31., 169., 31.),
                Button::new("default-ease", "Use track default")
                    .hint("Remove easing overrides on these intervals")
                    .selected(self.ease.is_empty() && !self.mixed)
                    .text_size(metrics::BODY),
            )
            .clicked()
        {
            self.choose("");
        }
        if kit
            .button(
                ui,
                at(gx, bottom - 31., 95., 31.),
                Button::new("reset-ease", "Reset")
                    .icon(Icon::Reset)
                    .hint("Return to the original curve")
                    .flat()
                    .large(),
            )
            .clicked()
        {
            self.choose(&self.initial.clone());
            self.mixed = self.initial_mixed;
            self.reveal = true;
        }
        if self.can_extend
            && width > 475.
            && kit
                .button(
                    ui,
                    at(gx + 102., bottom - 31., 148., 31.),
                    Button::new("all-ease", "Entire property")
                        .icon(if self.whole { Icon::Check } else { Icon::Key })
                        .hint("Use this curve for every interval on this property")
                        .flat()
                        .selected(self.whole)
                        .compact(),
                )
                .clicked()
        {
            self.whole = !self.whole;
        }
        let valid = self.issue.is_none() && !self.mixed;
        let ok = panel.buttons(ui, kit, valid, close);
        valid && (ok || opened && ui.input(|i| i.key_pressed(Key::Enter)))
    }
    fn presets(&mut self, ui: &mut Ui, c: Palette, library: Rect) {
        let reveal = std::mem::take(&mut self.reveal);
        graph::library(ui, library, animation::CURVES.len(), 33., |ui| {
            for (i, &(id, text)) in animation::CURVES.iter().enumerate() {
                let area_ = ui
                    .allocate_exact_size(vec2(ui.available_width(), 33.), Sense::hover())
                    .0;
                let r = area(area_, 0., 0., 169., 31.);
                let category = match i / 6 {
                    0 => "Basics",
                    1 => "Camera",
                    2 => "Rhythm",
                    _ => "Play",
                };
                if reveal && self.effective() == id && !ui.is_rect_visible(r) {
                    ui.scroll_to_rect(r, Some(egui::Align::Center));
                }
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let response = click(ui, r, ("curve", id)).on_hover_text(format!("{category}  ·  {text}"));
                if response.clicked() {
                    self.choose(id);
                }
                let active = id == self.ease && !self.mixed;
                let p = ui.painter();
                if active {
                    fill(p, r, c.active);
                } else if response.hovered() {
                    fill(p, r, c.hover);
                }
                let pts = (0..=14)
                    .map(|i| {
                        r.min
                            + vec2(
                                8. + 2. * i as f32,
                                24. - animation::progress(id, f64::from(i) / 14.) as f32 * 16.,
                            )
                    })
                    .collect();
                p.add(egui::Shape::line(
                    pts,
                    Stroke::new(1.45, if active { c.teal } else { c.secondary }),
                ));
                label(
                    p,
                    area(r, 47., 0., 118., 31.),
                    text,
                    13.,
                    if active { c.teal } else { c.ink },
                );
            }
        });
    }
    fn phase(&self) -> f64 {
        self.paused
            .unwrap_or_else(|| ((self.start.elapsed().as_secs_f64() % 2.25) / 1.78).min(1.))
    }
    fn graph(&mut self, ui: &mut Ui, p: &Painter, kit: &Kit, g: Rect, face: Rect) {
        let c = kit.colors;
        fill(p, face, c.base);
        let point = |x: f64, y: f64| {
            g.min
                + vec2(
                    g.width() * x as f32,
                    g.height() * ((2. - y.clamp(-1., 2.)) / 3.) as f32,
                )
        };
        for i in 0..=8 {
            let u = f64::from(i) / 8.;
            line(p, point(u, -1.), point(u, 2.), c.line);
            line(p, point(0., u * 3. - 1.), point(1., u * 3. - 1.), c.line);
        }
        for (at, title) in [(0., "0%"), (1., "100%")] {
            let a = point(0., at);
            p.line_segment([a, point(1., at)], Stroke::new(1.5, c.hover));
            right(p, rect(face.left(), a.y - 11., 31., 22.), title, 11., c.secondary);
        }
        let caption = if self.mixed {
            "Mixed curves".to_owned()
        } else if self.ease.is_empty() {
            format!("Track default · {}", name(&self.track))
        } else {
            name(&self.ease).into()
        };
        label(
            p,
            rect(g.left(), face.top() + 3., g.width() - 70., 26.),
            &caption,
            12.,
            c.teal,
        );
        let points = (0..=105)
            .map(|i| {
                let t = f64::from(i) / 105.;
                point(t, self.value(t))
            })
            .collect();
        p.add(egui::Shape::line(points, Stroke::new(2., c.teal)));
        if let Some(mut q) = animation::handles(self.effective()) {
            let mut moved = false;
            for (idx, end) in [(0, 0.), (2, 1.)] {
                let hit = Rect::from_center_size(point(q[idx], q[idx + 1]), Vec2::splat(18.));
                let knob =
                    region(ui, hit, ("curve-handle", idx), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
                if knob.dragged()
                    && let Some(at) = knob.interact_pointer_pos()
                {
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                    q[idx] = f64::from((at.x - g.left()) / g.width()).clamp(0., 1.);
                    q[idx + 1] = (2. - 3. * f64::from((at.y - g.top()) / g.height())).clamp(-1., 2.);
                    moved = true;
                }
                let pos = point(q[idx], q[idx + 1]);
                p.line_segment([point(end, end), pos], Stroke::new(1.6, c.secondary));
                diamond(
                    p,
                    pos,
                    8.,
                    if knob.hovered() || knob.dragged() {
                        c.ink
                    } else {
                        c.amber
                    },
                    c.base,
                );
                knob.on_hover_text(if idx == 0 {
                    "Drag the starting handle"
                } else {
                    "Drag the ending handle"
                });
            }
            if moved {
                self.fields = formatted(q);
                self.edit(q);
            }
        }
        for t in [0., 1.] {
            diamond(p, point(t, t), 4.5, c.teal, c.base);
        }
        let t = self.phase();
        let progress = self.value(t);
        let dot = point(t, progress);
        let y = face.bottom() + 19.;
        line(p, point(t, 0.), dot, c.ink);
        fill(p, Rect::from_center_size(dot, Vec2::splat(8.)), c.ink);
        if kit
            .button(
                ui,
                rect(face.left(), y - 13., 29., 26.),
                Button::icon_only(
                    "preview-ease",
                    if self.paused.is_some() {
                        Icon::Play
                    } else {
                        Icon::Pause
                    },
                    "Loop motion preview",
                ),
            )
            .clicked()
        {
            if let Some(at) = self.paused.take() {
                let now = Instant::now();
                self.start = now.checked_sub(Duration::from_secs_f64(at * 1.78)).unwrap_or(now);
            } else {
                self.paused = Some(t);
            }
        }
        let track = rect(face.left() + 40., y - 1., face.width() - 155., 2.);
        fill(p, track, c.hover);
        for t in [0.25, 0.75] {
            fill(
                p,
                rect(track.left() + track.width() * t, y - 6., 1., 12.),
                c.secondary,
            );
        }
        let travel = track.left() + (0.25 + 0.5 * progress.clamp(-0.5, 1.5) as f32) * track.width();
        diamond(p, pos2(travel, y), 7.5, c.ink, c.raised);
        let [a, b, min, max] = self.range;
        let value = (a + progress * (b - a)).max(min).min(max);
        let text = format!("{}{}", value_str(value), self.unit);
        right(
            p,
            rect(face.right() - 110., y - 11., 110., 22.),
            &ellipsis(p, &text, 13., 110.),
            13.,
            c.ink,
        );
        if self.paused.is_none() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
}
fn default_fields(id: &str) -> [f64; 4] {
    animation::handles(id).unwrap_or(match id {
        "hold" => [0., 0., 1., 1.],
        "bounce" => [0.2, 0.9, 0.3, 1.],
        "bounceIn" => [0.5, 0., 0.8, 0.],
        "spring" => [0.19, 1.52, 0.38, 1.],
        "elastic" => [0.12, 1.9, 0.3, 0.8],
        "steps4" | "steps8" => [0.32, 0.32, 0.68, 0.68],
        _ => [1. / 3., 0., 2. / 3., 1.],
    })
}
fn formatted(q: [f64; 4]) -> [String; 4] {
    q.map(|v| {
        format!("{v:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    })
}
fn parse_fields(fields: &[String; 4]) -> std::result::Result<[f64; 4], &'static str> {
    let mut points = [0.; 4];
    for (i, (value, text)) in points.iter_mut().zip(fields).enumerate() {
        let v = text
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or("Enter four numeric control values.")?;
        if !(if i % 2 == 0 { 0.0..=1.0 } else { -1.0..=2.0 }).contains(&v) {
            return Err("X must be between 0 and 1. Y can range from −1 to 2.");
        }
        *value = v;
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preset_controls_are_editable() {
        for &(id, _) in animation::CURVES {
            let q = default_fields(id);
            let parsed = parse_fields(&formatted(q));
            assert!(parsed.is_ok_and(|arr| arr.iter().zip(q).all(|(v, w)| (*v - w).abs() < 0.000051)));
        }
        for bad in ["NaN", "inf", "-0.01", "1.1", "-.", "1 0"] {
            assert!(parse_fields(&[bad, "1", "0", "0"].map(str::to_string)).is_err());
        }
        assert_eq!(
            parse_fields(&["0,2", "-1", "1", "2"].map(str::to_string)),
            Ok([0.2, -1., 1., 2.])
        );
    }
}
