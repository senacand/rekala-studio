// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::sheet::{Choice, Form, List};

pub(in crate::desktop) struct Sheet {
    target: String,
    source: String,
    revision: u64,
    epoch: u64,
    panel: Panel,
    issue: String,
}
enum Panel {
    Timing(Timing),
    Ramp(ramp::Edit),
    Fade(Fade),
    Measure(Box<measures::Measure>),
}
struct Timing {
    first: i32,
    offset: f64,
    duration: i32,
    speed: f64,
    repeat: bool,
    span: i32,
}
struct Fade {
    incoming: bool,
    other: String,
    length: i32,
    curve: String,
    align: i32,
    overlap: bool,
    remove: bool,
}
impl Sheet {
    pub fn new(e: &Editor, command: Command) -> Result<Self> {
        let current = clip(e)?;
        current.editable()?;
        let (l, command) = if let Command::Incoming(id) = command {
            let from = e.scene()?.layer(&id).context("Outgoing clip missing")?;
            from.editable()?;
            ensure!(s(settings(from), "next") == current.id, "This crossfade changed");
            (from, Command::Cross(current.id.clone()))
        } else {
            (current, command)
        };
        let panel = match command {
            Command::Ramp => Panel::Ramp(ramp::Edit::new(l)?),
            Command::Measure(duck) => Panel::Measure(Box::new(measures::Measure::new(e, l, duck)?)),
            Command::Timing => Panel::Timing(Timing {
                first: l.start,
                offset: l.offset,
                duration: l.length,
                speed: l.speed,
                repeat: l.repeat,
                span: e.project.media_span(l),
            }),
            Command::Fade(incoming) => Panel::Fade(Fade::new(l, incoming, "")),
            Command::Cross(other) => Panel::Fade(Fade::new(l, false, &other)),
            _ => bail!("Unknown clip editor"),
        };
        Ok(Self {
            target: l.id.clone(),
            source: e.focus.source.clone(),
            revision: e.revision,
            epoch: e.epoch,
            panel,
            issue: String::new(),
        })
    }
    pub fn title(&self) -> &'static str {
        match &self.panel {
            Panel::Timing(_) => "Clip timing",
            Panel::Ramp(_) => "Speed curve",
            Panel::Measure(m) => m.title(),
            Panel::Fade(v) if !v.other.is_empty() => "Audio crossfade",
            Panel::Fade(v) if v.incoming => "Fade in",
            Panel::Fade(_) => "Fade out",
        }
    }
    fn current<'a>(&self, e: &'a Editor) -> Result<&'a Layer> {
        ensure!(
            self.epoch == e.epoch && self.revision == e.revision && self.source == e.focus.source,
            "The project changed. Reopen this control."
        );
        e.scene()?
            .layer(&self.target)
            .context("This clip has been removed")
    }
    pub fn is_ramp(&self) -> bool {
        matches!(self.panel, Panel::Ramp(_))
    }
    pub fn height(&self, h: f32) -> f32 {
        match &self.panel {
            Panel::Ramp(_) => ramp::Edit::height(h),
            Panel::Timing(_) => 431.,
            Panel::Fade(f) => {
                if f.other.is_empty() {
                    465.
                } else {
                    567.
                }
            }
            Panel::Measure(m) => m.height(),
        }
    }
    pub fn choose(&mut self, id: String) {
        match &mut self.panel {
            Panel::Measure(m) => m.choose(id),
            Panel::Fade(f) => {
                f.other = id;
                f.remove = false;
                f.overlap = false;
            }
            _ => {}
        }
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        e: &Editor,
        close: &mut bool,
        sub: &mut Option<Dialog>,
    ) -> Result<bool> {
        let l = self.current(e)?;
        let sc = e.scene()?;
        let height = self.height(ui.ctx().content_rect().height());
        let title = self.title();
        let (width, icon) = match &mut self.panel {
            Panel::Measure(t) => return Ok(t.panel(ui, kit, e, l, close, sub)),
            Panel::Ramp(t) => return Ok(t.panel(ui, kit, l, close)),
            Panel::Timing(_) => (548., Icon::Clock),
            Panel::Fade(_) => (620., Icon::Music),
        };
        let f = Form::new(ui, kit, vec2(width, height), title, icon, close);
        let c = f.c;
        f.text(0., 70., width - 257., &l.name, 14., c.ink);
        right(
            &f.p,
            f.at(width - 245., 70., 197., 26.),
            &format!("{}  –  {}", timecode(l.start), timecode(l.end() - 1)),
            13.,
            c.secondary,
        );
        self.issue.clear();
        let answer = match &mut self.panel {
            Panel::Timing(t) => t.panel(ui, &f, sc, l),
            Panel::Fade(t) => t.panel(ui, &f, e, sc, l, sub),
            _ => bail!("Unknown clip editor"),
        };
        if let Err(err) = answer {
            self.issue = err.to_string();
        }
        let accept = if matches!(&self.panel, Panel::Fade(Fade { remove: true, .. })) {
            "Remove"
        } else {
            "Apply"
        };
        Ok(f.finish(ui, &self.issue, c.amber, accept, self.issue.is_empty(), close))
    }
    pub fn apply(&mut self, e: &mut Editor) -> Result<()> {
        let l = self.current(e)?;
        let id = self.target.clone();
        ensure!(self.issue.is_empty(), "{}", self.issue);
        match &mut self.panel {
            Panel::Timing(t) => {
                let steps = t.steps(l);
                e.edit("Change clip timing", |p, f, _| {
                    for op in steps {
                        p.media_edit(&f.source, &id, op)?;
                    }
                    Ok(())
                })?;
            }
            Panel::Ramp(t) => {
                if !t.changed() {
                    return Ok(());
                }
                let change = t.change()?;
                e.edit("Edit speed ramp", |p, f, _| p.media_edit(&f.source, &id, change))?;
            }
            Panel::Fade(t) => e.edit("Audio transition", |p, f, _| t.change(p, &f.source, &id))?,
            Panel::Measure(m) => m.apply(e, &id)?,
        }
        Ok(())
    }
}
fn duration(
    ui: &mut Ui,
    f: &Form<'_>,
    y: f32,
    id: &'static str,
    label: &str,
    value: &mut i32,
    range: std::ops::RangeInclusive<i32>,
) {
    let (lo, hi) = range.into_inner();
    f.text(0., y + 2., 117., label, 14., f.c.ink);
    f.kit.number(
        ui,
        f.at(128., y, 163., 31.),
        value,
        NumberField::new(id, lo..=hi).suffix(" f").decimals(4),
    );
    if f.kit
        .button(ui, f.at(299., y, 33., 31.), Button::new(("short", id), "−"))
        .clicked()
    {
        *value = value.saturating_sub(1).max(lo);
    }
    if f.kit
        .button(ui, f.at(334., y, 33., 31.), Button::new(("long", id), "+"))
        .clicked()
    {
        *value = value.saturating_add(1).min(hi);
    }
    f.text(378., y + 2., 118., &timecode(*value), 13., f.c.secondary);
}
impl Timing {
    fn steps(&self, l: &Layer) -> Vec<MediaEdit> {
        let mut steps = Vec::new();
        if (self.offset - l.offset).abs() > 1e-8 || self.speed != l.speed {
            steps.push(MediaEdit::Timing {
                first: self.first,
                duration: self.duration,
                media_in: self.offset,
                speed: self.speed,
                repeat: self.repeat,
            });
        } else {
            if self.repeat && !l.repeat {
                steps.push(MediaEdit::RepeatWithinTrim(true));
            }
            if self.first != l.start {
                steps.push(MediaEdit::Move(self.first));
            }
            if self.duration != l.length {
                steps.push(MediaEdit::Trim(self.first, self.duration));
            }
            if !self.repeat && l.repeat {
                steps.push(MediaEdit::RepeatWithinTrim(false));
            }
        }
        steps
    }
    fn panel(&mut self, ui: &mut Ui, f: &Form<'_>, sc: &Source, l: &Layer) -> Result<()> {
        use animation::MAX_TICKS;
        let c = f.c;
        duration(
            ui,
            f,
            113.,
            "scene-start",
            "Scene start",
            &mut self.first,
            (-MAX_TICKS + 1)..=(MAX_TICKS - 1),
        );
        duration(ui, f, 156., "span", "Duration", &mut self.duration, 1..=MAX_TICKS);
        f.text(0., 201., 118., "Source in", 14., c.ink);
        f.kit.number(
            ui,
            f.at(128., 199., 163., 31.),
            &mut self.offset,
            NumberField::new("offset", 0.0..=(f64::from(self.span.max(1)) - 1e-8))
                .suffix(" f")
                .decimals(4),
        );
        if f.kit
            .button(ui, f.at(299., 199., 33., 31.), Button::new("trim-short", "−"))
            .clicked()
        {
            self.offset = (self.offset - 1.).max(0.);
        }
        if f.kit
            .button(ui, f.at(334., 199., 33., 31.), Button::new("trim-long", "+"))
            .clicked()
        {
            self.offset = (self.offset + 1.).min((f64::from(self.span) - 1.).max(self.offset));
        }
        f.text(
            378.,
            201.,
            118.,
            &timecode(self.offset.floor() as i32),
            13.,
            c.secondary,
        );
        if l.kind != "scene" {
            f.text(0., 244., 118., "Speed", 14., c.ink);
            f.kit.number(
                ui,
                f.at(128., 242., 163., 31.),
                &mut self.speed,
                NumberField::new("speed", -8.0..=8.)
                    .speed(0.01)
                    .suffix("×")
                    .decimals(4),
            );
            let direction = if self.speed < 0. { "Reverse" } else { "Forward" };
            f.text(301., 244., 174., direction, 13., c.secondary);
        }
        f.kit.checkbox(
            ui,
            f.at(0., 281., 500., 28.),
            "loop",
            "Loop source",
            &mut self.repeat,
        );
        let changed = (self.offset - l.offset).abs() > 1e-8 || self.speed != l.speed;
        let (hint, tint) = if l.ramp().is_some() && changed {
            (
                "Changing the source in point or speed here clears the curve.",
                c.amber,
            )
        } else if !linked(sc, l).is_empty() {
            ("Timing changes apply to all linked clips.", c.secondary)
        } else if l.kind == "scene" {
            ("Linked scene audio follows the source timing.", c.secondary)
        } else {
            (
                "Times use 60 frames per second. Use a negative speed for reverse.",
                c.secondary,
            )
        };
        f.note(ui, f.at(0., 319., 500., 28.), hint, tint);
        ensure!(
            (0.05..=8.).contains(&self.speed.abs()),
            "Speed must be between 0.05× and 8×."
        );
        ensure!(
            self.duration + self.first > 0 && self.duration + self.first <= MAX_TICKS,
            "The clip needs to overlap the timeline."
        );
        let end = if changed {
            self.offset + self.speed * f64::from(self.duration - 1)
        } else {
            l.layer_time(l.start.saturating_add(self.duration - 1))
        };
        ensure!(
            self.repeat || (-1e-5..f64::from(self.span) + 1e-5).contains(&end),
            "The clip exceeds the source. Shorten it or turn on Loop."
        );
        Ok(())
    }
}
impl Fade {
    fn new(l: &Layer, incoming: bool, other: &str) -> Self {
        let m = settings(l);
        let pair = !other.is_empty();
        let (len, kind) = if pair {
            ("duration", "curve")
        } else if incoming {
            ("fadeIn", "inCurve")
        } else {
            ("fadeOut", "outCurve")
        };
        let active = !pair || s(m, "next") == other;
        let curve = if active && audio::CURVES.iter().any(|x| x.0 == s(m, kind)) {
            s(m, kind)
        } else {
            "power"
        };
        let size = if active { int(m, len, 0) } else { 0 };
        Self {
            incoming,
            other: other.into(),
            length: if size > 0 { size } else { l.length.min(30) },
            curve: curve.into(),
            align: if pair { int(m, "align", 0) } else { 0 },
            overlap: false,
            remove: false,
        }
    }
    fn change(&self, p: &mut Project, sid: &str, id: &str) -> Result<()> {
        let (from, to) = if self.incoming {
            ("", id)
        } else {
            (id, self.other.as_str())
        };
        p.sound_transition(
            sid,
            from,
            to,
            rekala_studio::clips::Fade {
                kind: if self.remove { "cut" } else { &self.curve },
                ticks: self.length,
                align: self.align,
                overlap: !self.remove && self.overlap,
            },
        )
    }
    fn panel(
        &mut self,
        ui: &mut Ui,
        f: &Form<'_>,
        e: &Editor,
        sc: &Source,
        l: &Layer,
        sub: &mut Option<Dialog>,
    ) -> Result<()> {
        let c = f.c;
        let p = &f.p;
        let pair = !self.other.is_empty();
        let y = if pair { 155. } else { 109. };
        if pair {
            let options = choices(e, sc, l);
            let target = options
                .iter()
                .find(|r| r.id == self.other)
                .context("Choose overlapping or adjacent clips.")?;
            f.text(0., 108., 115., "Fade into", 14., c.ink);
            if f.kit
                .dropdown(
                    ui,
                    f.at(128., 104., 444., 33.),
                    Dropdown::new("fade-target", &target.name).field(Icon::Music),
                )
                .clicked()
            {
                let rows = options
                    .iter()
                    .map(|r| {
                        Choice::new(
                            &r.name,
                            format!("{} – {}", timecode(r.start), timecode(r.end() - 1)),
                            Icon::Music,
                            r.id == self.other,
                            r.id.clone(),
                        )
                    })
                    .collect();
                *sub = Some(Dialog::SoundPicker(List::new("Fade into", rows)));
            }
        }
        let r = f.at(0., y, 572., 89.);
        fill(p, r, c.base);
        let g = r.shrink2(vec2(10., 9.));
        for i in 0..=4 {
            let t = i as f32 / 4.;
            vline(p, g, g.left() + g.width() * t, c.line);
            hline(p, g, g.top() + g.height() * t, c.line);
        }
        for dir in [false, true] {
            if !pair && self.incoming != dir {
                continue;
            }
            let points = (0..=96)
                .map(|i| {
                    let t = i as f32 / 96.;
                    let x = if dir { t } else { 1. - t };
                    let x = if pair && self.curve == "dip" {
                        (x * 2. - 1.).max(0.)
                    } else {
                        x
                    };
                    pos2(
                        g.left() + t * g.width(),
                        g.bottom() - audio::rise(&self.curve, x) * g.height(),
                    )
                })
                .collect();
            p.add(egui::Shape::line(
                points,
                Stroke::new(2.2, if dir { c.teal } else { c.hot }),
            ));
        }
        let count = audio::CURVES
            .iter()
            .filter(|&&(key, _)| key != "dip" || pair)
            .count()
            .max(1);
        let stride = 574. / count as f32;
        for (i, &(key, name)) in audio::CURVES
            .iter()
            .filter(|&&(key, _)| key != "dip" || pair)
            .enumerate()
        {
            let cell = f.at(i as f32 * stride, y + 99., stride - 2., 30.);
            if f.kit
                .button(
                    ui,
                    cell,
                    Button::new(("curve", key), name)
                        .selected(self.curve == key)
                        .compact(),
                )
                .clicked()
            {
                self.curve = key.into();
                self.remove = false;
            }
        }
        duration(
            ui,
            f,
            y + 146.,
            "fade-duration",
            "Duration",
            &mut self.length,
            1..=if pair {
                l.length.saturating_mul(2)
            } else {
                l.length
            },
        );
        let m = settings(l);
        let prev = sc.layers.iter().any(|r| s(settings(r), "next") == l.id);
        let active = if pair {
            s(m, "next") == self.other
        } else if self.incoming {
            int(m, "fadeIn", 0) > 0 || prev
        } else {
            int(m, "fadeOut", 0) > 0 || !s(m, "next").is_empty()
        };
        if active {
            f.kit.checkbox(
                ui,
                f.at(0., f.r.height() - 110., 572., 29.),
                "remove",
                if pair { "Remove crossfade" } else { "Remove fade" },
                &mut self.remove,
            );
        }
        if pair {
            f.tag(y + 195., "Alignment");
            f.kit.segmented(
                ui,
                f.at(128., y + 192., 444., 31.),
                "align",
                &[(-1, "End at cut"), (0, "Center"), (1, "Start at cut")],
                &mut self.align,
            );
            let to = sc.layer(&self.other).context("Incoming clip missing")?;
            let eligible = to.kind == "audio"
                && s(settings(to), "link").is_empty()
                && l.end() - to.start < self.length
                && self.length < l.length.min(to.length);
            if eligible {
                f.kit.checkbox(
                    ui,
                    f.at(0., y + 231., 572., 28.),
                    "overlap",
                    "Move the incoming audio earlier to make room",
                    &mut self.overlap,
                );
            } else {
                self.overlap = false;
            }
            if !self.remove {
                let mut draft = e.project.as_ref().clone();
                self.change(&mut draft, &sc.id, &l.id)?;
                let shot = draft.source(&sc.id).context("Missing Scene")?;
                let a = shot.layer(&l.id).context("Missing outgoing clip")?;
                let b = shot.layer(&self.other).context("Missing incoming clip")?;
                if let Some(join) = audio::Join::between(&draft, a, b) {
                    if join.dip && join.curve != "dip" {
                        f.text(
                            0.,
                            y + 262.,
                            572.,
                            "No overlap or spare audio. The mix will dip to silence.",
                            13.,
                            c.amber,
                        );
                    } else {
                        f.text(
                            0.,
                            y + 262.,
                            572.,
                            &format!(
                                "{} – {}  ·  {} frames",
                                timecode(join.start),
                                timecode(join.end - 1),
                                join.end - join.start
                            ),
                            13.,
                            c.secondary,
                        );
                    }
                }
            }
        } else if self.incoming && prev || !self.incoming && !s(m, "next").is_empty() {
            f.text(
                0.,
                y + 192.,
                572.,
                "This will replace the crossfade on this edge.",
                13.,
                c.amber,
            );
        }
        Ok(())
    }
}
