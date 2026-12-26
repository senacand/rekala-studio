// SPDX-License-Identifier: MPL-2.0
//! Clip-specific inspector panels. Keep timing, mix and layer transforms
//! separate. All writes use the time mapping and mix operations used by MCP.
mod measures;
mod menu;
mod mix;
pub(super) use mix::MixRows;
mod ramp;
mod sheet;
use super::*;
use rekala_studio::{
    audio::{self, settings},
    clips::{MediaEdit, streams},
    retime::{Ramp, SPEEDS},
};
use serde_json::{Value, json};
pub(super) use sheet::Sheet;

#[derive(Clone, PartialEq)]
pub(super) enum Command {
    Retime(MediaEdit),
    Stream(usize),
    Extract(bool, bool),
    Link(String, bool),
    LinkSelected,
    ClearSolos,
    ClearDucking,
    Flag(&'static str, bool),
    Timing,
    Playback,
    Ramp,
    Fade(bool),
    ApplyFade(bool, &'static str, i32),
    Cross(String),
    Incoming(String),
    Measure(bool),
    Follow(String),
}
fn title(ui: &mut Ui, text: &str, c: Palette) {
    ui.add_space(5.);
    let r = full_row(ui, 26.);
    hline(ui.painter(), r, r.top(), c.line);
    label(ui.painter(), r, text, 13., c.ink);
}
fn slim(t: f64) -> String {
    format!("{}×", value_str(t))
}
fn clip(e: &Editor) -> Result<&Layer> {
    let l = e.current().context("Select a clip")?;
    ensure!(
        matches!(&*l.kind, "audio" | "video" | "scene"),
        "Choose an audio, video or Scene clip"
    );
    Ok(l)
}
fn linked<'a>(sc: &'a Source, l: &Layer) -> Vec<&'a Layer> {
    let audio = s(settings(l), "link");
    if audio.is_empty() {
        sc.layers
            .iter()
            .filter(|other| s(settings(other), "link") == l.id)
            .map(|r| r.as_ref())
            .collect()
    } else {
        sc.layer(audio).into_iter().collect()
    }
}
fn choices<'a>(e: &Editor, sc: &'a Source, l: &Layer) -> Vec<&'a Layer> {
    let mut choices: Vec<_> = sc
        .layers
        .iter()
        .filter(|r| {
            r.id != l.id
                && r.audio()
                && !r.locked
                && r.start >= l.start
                && r.end() >= l.end()
                && r.start <= l.end()
                && audio::has_audio(&e.project, r)
                && (r.kind != "scene" || e.project.audible_source(&r.source, 0))
        })
        .map(Arc::as_ref)
        .collect();
    let target = s(settings(l), "next");
    choices.sort_by_key(|r| {
        (
            r.id != target,
            !e.focus.selected.contains(&r.id),
            l.end() - r.start,
        )
    });
    choices
}
impl App {
    pub(super) fn clip_action(&mut self, cmd: Command) -> Result<()> {
        use Command::*;
        let id = clip(&self.e)?.id.clone();
        match cmd {
            Playback => {
                self.fields.tab = InspectorPage::Speed;
                self.panels.inspector = true;
            }
            Retime(op) => self
                .e
                .edit("Edit clip timing", |p, f, _| p.media_edit(&f.source, &id, op))?,
            Stream(i) => self.e.edit("Choose audio stream", |p, f, _| {
                p.choose_stream(&f.source, &id, i)
            })?,
            Extract(all, sync) => {
                self.e.edit("Detach audio", |p, f, lib| {
                    let ids = p.detach(lib, &f.source, &id, all, sync)?;
                    f.select(ids);
                    Ok(())
                })?;
                self.fields.tab = InspectorPage::Audio;
            }
            LinkSelected => {
                let (picture, sounds) = menu::selected_links(&self.e, self.e.scene()?)
                    .context("Choose one picture and one or more unlinked recordings")?;
                self.e.edit("Link selected clips", |p, f, _| {
                    p.source_mut(&f.source)?.link(&picture, &sounds, true)
                })?;
            }
            ClearDucking => self.e.edit("Remove ducking", |p, f, _| {
                p.source_mut(&f.source)?.layer_mut(&id)?.clear_ducking()
            })?,
            ClearSolos => self.e.edit("Clear all solos", |p, f, _| {
                p.source_mut(&f.source)?.mix_flag("", "solo", false)
            })?,
            Link(who, on) => self
                .e
                .edit(if on { "Link audio" } else { "Unlink audio" }, |p, f, _| {
                    let sc = p.source_mut(&f.source)?;
                    if on && sc.layer(&id).is_some_and(|r| r.kind == "audio") {
                        sc.link(&who, &[id], true)
                    } else {
                        let group = if who.is_empty() { vec![] } else { vec![who] };
                        sc.link(&id, &group, on)
                    }
                })?,
            ApplyFade(front, curve, n) => self.e.edit("Set audio fade", |p, f, _| {
                let (left, right) = if front {
                    ("", id.as_str())
                } else {
                    (id.as_str(), "")
                };
                p.sound_transition(
                    &f.source,
                    left,
                    right,
                    rekala_studio::clips::Fade {
                        kind: curve,
                        ticks: n,
                        align: 0,
                        overlap: false,
                    },
                )
            })?,
            Flag(key, on) => self.e.edit("Mix options", |p, f, _| {
                p.source_mut(&f.source)?.mix_flag(&id, key, on)
            })?,
            Follow(other) => {
                ensure!(self.e.scene()?.layer(&other).is_some(), "Linked clip unavailable");
                self.e.focus.select(vec![other.clone()]);
                self.fields.object = other;
                self.fields.tab = InspectorPage::Audio;
            }
            _ => {
                let sheet = Sheet::new(&self.e, cmd)?;
                self.e.focus.playing = false;
                self.dialogs.push(Dialog::Clip(Box::new(sheet)));
            }
        }
        Ok(())
    }
    fn transport_flags(&mut self, ui: &mut Ui, l: &Layer, h: f32) {
        let r = full_row(ui, h);
        let w = r.width() * 0.5;
        for (i, (icon, text, hint, active, op)) in [
            (
                Icon::Back,
                "Reverse",
                "Keep the source range",
                l.speed < 0.,
                MediaEdit::Reverse,
            ),
            (
                Icon::Loop,
                "Loop",
                "Repeat to scene end",
                l.repeat,
                MediaEdit::Repeat(!l.repeat),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if self
                .kit
                .button(
                    ui,
                    area(r, i as f32 * w, 0., w - 2., h),
                    Button::new(("flag", i), text)
                        .icon(icon)
                        .hint(hint)
                        .flat()
                        .selected(active)
                        .compact(),
                )
                .clicked()
            {
                self.action(Action::Clip(Command::Retime(op)));
            }
        }
    }
    pub(super) fn clip_summary(&mut self, ui: &mut Ui, l: &Layer) {
        let c = self.kit.colors;
        let r = full_row(ui, 32.);
        label(ui.painter(), r, "Duration", 13., c.secondary);
        let value = area(r, r.width() - 132., 0., 132., 27.);
        if self
            .kit
            .button(
                ui,
                value,
                Button::new("clip-duration", &timecode(l.length))
                    .icon(Icon::Clock)
                    .hint("Clip timing"),
            )
            .clicked()
        {
            self.action(Action::Clip(Command::Timing));
        }
        let r = full_row(ui, 21.);
        label(ui.painter(), r, "Source", 12., c.weak);
        let span = self.e.project.media_span(l);
        right(
            ui.painter(),
            r,
            &format!(
                "{} – {}",
                timecode(l.time(l.start, span)),
                timecode(l.time(l.end() - 1, span))
            ),
            12.,
            c.secondary,
        );
    }
    pub(super) fn speed_panel(&mut self, ui: &mut Ui, l: &Layer) {
        use Command::*;
        ui.spacing_mut().item_spacing.y = 4.;
        let c = self.kit.colors;
        self.clip_summary(ui, l);
        title(ui, "Playback", c);
        let r = full_row(ui, 29.);
        label(ui.painter(), r, "Speed", 13., c.secondary);
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 132., 0., 132., 26.),
                Button::new("speed", &slim(l.speed.abs()))
                    .icon(Icon::Sliders)
                    .hint("Change speed and duration"),
            )
            .clicked()
        {
            self.action(Action::Clip(Timing));
        }
        let r = full_row(ui, 27.);
        let w = (r.width() - 9.) / 4.;
        for (i, speed) in [0.5, 1., 1.5, 2.].into_iter().enumerate() {
            let selected = (l.speed.abs() - speed).abs() < 0.0001 && l.ramp().is_none();
            if self
                .kit
                .button(
                    ui,
                    area(r, i as f32 * (w + 3.), 0., w, 26.),
                    Button::new(("preset-speed", i), &slim(speed))
                        .hint("Change speed while keeping the speed curve")
                        .selected(selected),
                )
                .clicked()
            {
                self.action(Action::Clip(Retime(MediaEdit::Speed(speed * l.speed.signum()))));
            }
        }
        self.transport_flags(ui, l, 28.);
        if l.kind == "video" {
            let now = self.e.focus.time;
            let hold = l.v("holdFrame", now, -1.) >= 0.;
            let r = full_row(ui, 28.);
            let toggle = self.kit.button(
                ui,
                r,
                Button::new("hold", if hold { "Resume here" } else { "Freeze for 1 s" })
                    .icon(Icon::Pause)
                    .hint("Hold this frame until the clip ends or one second elapses")
                    .enabled(now >= l.start && now < l.end()),
            );
            if toggle.clicked() {
                self.action(Action::Clip(Retime(if hold {
                    MediaEdit::Resume(now)
                } else {
                    MediaEdit::Freeze(now, 60)
                })));
            }
        }
        title(ui, "Speed ramp", c);
        let curve = l.ramp().unwrap_or_default();
        let r = full_row(ui, 72.);
        ramp::thumbnail(ui.painter(), r, &curve, c);
        if click(ui, r, "rate_curve")
            .on_hover_text("Edit speed ramp")
            .clicked()
        {
            self.action(Action::Clip(Ramp));
        }
        let active = if curve.points.is_empty() {
            "steady"
        } else {
            curve.name.as_str()
        };
        let label = SPEEDS
            .iter()
            .find(|item| item.0 == active)
            .map_or("Custom", |item| item.1);
        if self
            .kit
            .wide_button(
                ui,
                Button::new("clip-speed-points", &format!("{label}…"))
                    .icon(Icon::Edit)
                    .hint("Edit speed points"),
            )
            .clicked()
        {
            self.action(Action::Clip(Ramp));
        }
        if let Some(sc) = self.e.active()
            && !linked(sc, l).is_empty()
        {
            ui.weak("Timing changes also affect linked clips.");
        }
        ui.add_space(8.);
        if self
            .kit
            .wide_button(
                ui,
                Button::new("clip-reset", "Reset timing")
                    .icon(Icon::Undo)
                    .hint("Use the full media at its original speed"),
            )
            .clicked()
        {
            self.action(Action::Clip(Retime(MediaEdit::Reset)));
        }
    }
}
fn selection_link<'a>(e: &Editor, sc: &'a Source, l: &'a Layer) -> Option<(&'a str, &'a str)> {
    if e.focus.selected.len() != 2 {
        return None;
    }
    let other = e
        .focus
        .selected
        .iter()
        .find(|k| **k != l.id)
        .and_then(|k| sc.layer(k))?;
    let (sound, picture) = if l.kind == "audio" { (l, other) } else { (other, l) };
    if sound.kind == "audio"
        && matches!(&*picture.kind, "video" | "scene")
        && s(settings(sound), "link").is_empty()
    {
        Some((&picture.id, &sound.id))
    } else {
        None
    }
}
fn stream_name(asset: &Value, i: usize) -> String {
    let first = format!("Stream {}", i + 1);
    let Some(v) = arr(asset, "streams").get(i) else {
        return first;
    };
    let label = s(v, "name");
    let lang = s(v, "language");
    let detail = if !label.is_empty() {
        label
    } else if !matches!(lang, "" | "und") {
        lang
    } else {
        ""
    };
    format!(
        "{first}{}  ·  {} ch",
        if detail.is_empty() {
            String::new()
        } else {
            format!("  {detail}")
        },
        int(v, "channels", 2)
    )
}
