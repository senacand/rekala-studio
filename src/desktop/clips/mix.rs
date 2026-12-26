// SPDX-License-Identifier: MPL-2.0
//! The inspector uses the same fold and scroll surface for picture and sound.
//! Derive the mix rows once so drawing and scroll measurements always agree.
use super::*;
use Command::*;

#[derive(Clone, Copy)]
pub(in crate::desktop) struct MixRows {
    pub active: bool,
    pub detached: bool,
    pub transport: bool,
    pub streams: usize,
    guide: bool,
    links: bool,
}

impl MixRows {
    pub fn new(project: &Project, sc: &Source, l: &Layer) -> Self {
        let audio_only = l.kind == "audio";
        let info = settings(l);
        let active = audio::show_mix(project, sc, l);
        let detached = l.audio() && b(info, "detached");
        let recording = if active { project.asset(&l.asset) } else { None };
        Self {
            active,
            detached,
            links: !active
                && matches!(l.kind.as_str(), "video" | "scene")
                && (detached || sc.layers.iter().any(|row| s(settings(row), "link") == l.id)),
            transport: audio_only && !l.asset.is_empty() && s(info, "link").is_empty(),
            streams: recording.map_or(0, streams),
            guide: audio::guide_eligible(project, sc, l),
        }
    }
    pub fn visible(self) -> bool {
        self.active || self.detached || self.links
    }
    pub fn extra(self) -> usize {
        // Head and tail fades, level controls and the link/attachment action.
        usize::from(self.detached)
            + usize::from(self.links)
            + 4 * usize::from(self.active)
            + usize::from(self.streams > 1)
            + usize::from(self.guide)
            + usize::from(self.transport)
    }
}

impl App {
    fn clip_speed_menu(&mut self, l: &Layer, at: Pos2) {
        let mut rows =
            vec![Entry::new(Icon::Sliders, "Speed curve…", Action::Clip(Ramp)).badge("Keep clip length")];
        for rate in [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 4.] {
            let active = (l.speed.abs() - rate).abs() < 0.0001 && l.ramp().is_none();
            rows.push(Entry::new(
                if active { Icon::Check } else { Icon::Clock },
                &slim(rate),
                Action::Clip(Retime(MediaEdit::Speed(rate * l.speed.signum()))),
            ));
        }
        rows.push(Entry::new(Icon::Sliders, "Custom speed…", Action::Clip(Timing)));
        if l.kind == "video" {
            rows.push(
                Entry::new(Icon::Edit, "Playback controls…", Action::Clip(Playback))
                    .badge("Speed, loop, reverse or freeze"),
            );
        }
        self.show_menu("Playback speed", at, rows);
    }

    /// Linked sound follows its picture. Keep Split and show where to change timing.
    pub(in crate::desktop) fn media_transport(&mut self, ui: &mut Ui, r: Rect, l: &Layer) {
        let w = r.width();
        let linked = !s(settings(l), "link").is_empty();
        let editable = !linked && !l.locked;
        let split = if w >= 232. { 73. } else { 36. };
        let speed = if w >= 232. { 68. } else { 56. };
        let mid = w - split - speed - 4.;
        let slot = area(r, mid, 0., speed, r.height());
        if self
            .kit
            .button(
                ui,
                area(r, -3., 0., mid + 1., r.height()),
                Button::new("mix-duration", &timecode(l.length))
                    .icon(Icon::Trim)
                    .hint(if linked {
                        "Change timing on the picture or unlink this sound"
                    } else {
                        "Edit source in, start and duration"
                    })
                    .flat()
                    .enabled(editable)
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::Clip(Timing));
        }
        if editable && !l.asset.is_empty() {
            let rate = if l.ramp().is_some() {
                "Curve".to_owned()
            } else {
                slim(l.speed.abs())
            };
            if self
                .kit
                .dropdown(
                    ui,
                    slot,
                    Dropdown::new("playback-speed", &rate).hint("Playback speed"),
                )
                .clicked()
            {
                self.clip_speed_menu(l, slot.left_bottom());
            }
        }
        let on = self.e.focus.time > l.start && self.e.focus.time < l.end() && !l.locked;
        if self
            .kit
            .button(
                ui,
                area(r, w - split, 0., split, r.height()),
                Button::new("mix-split", if split > 40. { "Split" } else { "" })
                    .icon(Icon::Split)
                    .hint(keyboard::tip(&Action::Split))
                    .flat()
                    .enabled(on)
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::Split);
        }
    }

    pub(in crate::desktop) fn audio_header(&mut self, ui: &mut Ui, r: Rect, l: &Layer, audible: bool) {
        let solo = b(settings(l), "solo");
        let h = r.height() + 1.;
        if audible || solo {
            let btn = area(r, r.width() - 87., 0., 48., h);
            if self
                .kit
                .button(
                    ui,
                    btn,
                    Button::new("mix-solo", "Solo")
                        .hint("Solo in preview and export")
                        .selected(solo)
                        .enabled(!l.locked)
                        .compact(),
                )
                .clicked()
            {
                self.action(Action::Clip(Flag("solo", !solo)));
            }
        }
        let menu = area(r, r.width() - 36., 0., 36., h);
        if self
            .kit
            .button(
                ui,
                menu,
                Button::icon_only("mix-options", Icon::More, "Audio options"),
            )
            .clicked()
        {
            let rows = self.clip_entries().audio;
            self.show_menu("Audio", menu.left_bottom(), rows);
        }
    }
    fn fade_control(&mut self, ui: &mut Ui, sc: &Source, l: &Layer, front: bool, h: f32) {
        let mix = settings(l);
        let (key, name, curve) = if front {
            ("fadeIn", "Fade in", "inCurve")
        } else {
            ("fadeOut", "Fade out", "outCurve")
        };
        let r = full_row(ui, h);
        let width = r.width();
        let seconds = area(r, width - 70., 1., 70., h - 1.);
        let choice = area(r, 68., 1., width - 141., h - 1.);
        let join = if front {
            sc.layers
                .iter()
                .find(|row| s(settings(row), "next") == l.id)
                .and_then(|out| {
                    audio::Join::between(&self.e.project, out, l).map(|j| (j, Incoming(out.id.clone())))
                })
        } else {
            sc.layer(s(mix, "next")).and_then(|to| {
                audio::Join::between(&self.e.project, l, to).map(|j| (j, Cross(to.id.clone())))
            })
        };
        let n = join
            .as_ref()
            .map_or_else(|| int(mix, key, 0), |(j, _)| j.end - j.start);
        let kind = join
            .as_ref()
            .map_or_else(|| s(mix, curve), |(j, _)| if j.dip { "dip" } else { &j.curve });
        let pick = if n <= 0 {
            "None"
        } else {
            audio::CURVES
                .iter()
                .find(|c| c.0 == kind)
                .map_or("Equal power", |c| c.1)
        };
        let name = if join.is_some() {
            if front { "Blend in" } else { "Blend out" }
        } else {
            name
        };
        label(
            ui.painter(),
            area(r, 0., 0., 68., r.height()),
            name,
            12.,
            self.kit.colors.ink,
        );
        let hint = if join.is_some() {
            "Edit crossfade"
        } else {
            "Choose a fade curve"
        };
        if self
            .kit
            .dropdown(ui, choice, Dropdown::new(("mix-curve", front), pick).hint(hint))
            .clicked()
        {
            if let Some((_, op)) = &join {
                self.action(Action::Clip(op.clone()));
                return;
            }
            let mut rows = vec![Entry::new(
                if n == 0 { Icon::Check } else { Icon::Close },
                "None",
                Action::Clip(ApplyFade(front, "cut", 0)),
            )];
            for &(id, title) in audio::CURVES {
                rows.push(Entry::new(
                    if pick == title {
                        Icon::Check
                    } else {
                        Icon::Transition
                    },
                    title,
                    Action::Clip(ApplyFade(front, id, if n > 0 { n } else { l.length.min(30) })),
                ));
            }
            self.show_menu(name, choice.left_bottom(), rows);
        }
        let caption = format!("{} s", value_str((n as f64 / 60. * 100.).round() / 100.));
        if self
            .kit
            .button(
                ui,
                seconds,
                Button::new(("mix-length", front), &caption)
                    .hint("Set duration and curve")
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::Clip(join.map_or(Fade(front), |(_, op)| op)));
        }
    }

    fn audio_stream(&mut self, ui: &mut Ui, l: &Layer, count: usize, h: f32) {
        let Some(asset) = self.e.project.asset(&l.asset) else {
            return;
        };
        let current = audio::stream(l);
        let r = full_row(ui, h);
        let text = arr(asset, "streams")
            .get(current)
            .map(|v| s(v, "name"))
            .filter(|v| !v.is_empty())
            .unwrap_or("Audio");
        let title = format!("{}  {text}", current + 1);
        label(
            ui.painter(),
            area(r, 0., 0., 69., h + 2.),
            "Stream",
            12.,
            self.kit.colors.secondary,
        );
        let at = area(r, 70., 1., r.width() - 71., h - 1.);
        let label = ellipsis(ui.painter(), &title, 12., at.width() - 25.);
        if self
            .kit
            .dropdown(
                ui,
                at,
                Dropdown::new("mix-stream", &label).hint("Choose an audio stream"),
            )
            .clicked()
            && !l.locked
        {
            let rows = menu::streams_menu(asset, l, count);
            self.show_menu("Audio streams", at.left_bottom(), rows);
        }
    }

    fn link_row(&mut self, ui: &mut Ui, sc: &Source, l: &Layer, h: f32, plan: MixRows) {
        let sounds = linked(sc, l);
        let is_audio = l.kind == "audio";
        let peer = selection_link(&self.e, sc, l).map(|(a, b)| if is_audio { a } else { b });
        let label = if let Some(first) = sounds.first() {
            if is_audio {
                format!("Linked to {}", first.name)
            } else if sounds.len() == 1 {
                "1 linked sound".into()
            } else {
                format!("{} linked sounds", sounds.len())
            }
        } else if peer.is_some() {
            "Link to selected clip".into()
        } else if !is_audio {
            if plan.active {
                "Detach audio…".into()
            } else {
                "Link audio…".into()
            }
        } else if l.asset.is_empty() {
            "Scene mix   ·   Link timing…".into()
        } else {
            "Link to picture…".into()
        };
        let r = full_row(ui, h).expand2(vec2(2., 0.)).translate(vec2(-1., 1.));
        let hint = if is_audio {
            "Choose a picture or edit the timing link"
        } else {
            "Separate the audio or change which recording follows this clip"
        };
        let title = ellipsis(ui.painter(), &label, 12., r.width() - 39.);
        if !self
            .kit
            .button(
                ui,
                r,
                Button::new("mix-action", &title)
                    .icon(if is_audio && l.asset.is_empty() {
                        Icon::Layers
                    } else {
                        Icon::Link
                    })
                    .hint(hint)
                    .flat()
                    .selected(!sounds.is_empty())
                    .enabled(!l.locked)
                    .compact(),
            )
            .clicked()
        {
            return;
        }
        let rows = menu::link_menu(&self.e, sc, l, plan);
        if rows.is_empty() {
            self.notify("Add a video or scene clip to link to.", false);
        } else {
            self.show_menu(
                if is_audio { "Link timing" } else { "Separate audio" },
                r.left_bottom(),
                rows,
            );
        }
    }

    pub(in crate::desktop) fn mix_tools(
        &mut self,
        ui: &mut Ui,
        sc: &Source,
        l: &Layer,
        plan: MixRows,
        h: f32,
    ) {
        if plan.detached {
            let r = full_row(ui, h);
            if self
                .kit
                .button(
                    ui,
                    r,
                    Button::new("mix-restore", "Restore audio…")
                        .icon(Icon::Volume)
                        .hint("Separated clips keep playing")
                        .flat()
                        .enabled(!l.locked)
                        .compact(),
                )
                .clicked()
            {
                self.show_menu("Restore source audio?", r.left_bottom(), menu::restore_menu());
            }
        }
        if !plan.active {
            if plan.links {
                self.link_row(ui, sc, l, h, plan);
            }
            return;
        }
        self.fade_control(ui, sc, l, true, h);
        self.fade_control(ui, sc, l, false, h);
        if plan.streams > 1 {
            self.audio_stream(ui, l, plan.streams, h)
        }
        let r = full_row(ui, h).expand2(vec2(2., 0.)).translate(vec2(-1., 1.));
        if self
            .kit
            .button(
                ui,
                r,
                Button::new("mix-levels", "Audio levels…")
                    .icon(Icon::Sliders)
                    .hint("Normalize or adjust ducking")
                    .flat()
                    .enabled(!l.locked)
                    .compact(),
            )
            .clicked()
        {
            self.show_menu("Audio levels", r.left_bottom(), menu::levels_menu(l));
        }
        self.link_row(ui, sc, l, h, plan);
        if plan.guide {
            let guide = b(settings(l), "guide");
            let r = full_row(ui, h).expand2(vec2(2., 0.)).translate(vec2(-1., 1.));
            if self
                .kit
                .button(
                    ui,
                    r,
                    Button::new(
                        "mix-guide",
                        if r.width() < 242. {
                            "Music guide"
                        } else if guide {
                            "Music guide for nested scenes"
                        } else {
                            "Use as music guide"
                        },
                    )
                    .icon(Icon::Pin)
                    .hint("Show this waveform in nested scenes")
                    .flat()
                    .selected(guide)
                    .enabled(!l.locked)
                    .compact(),
                )
                .clicked()
            {
                self.action(Action::Clip(Flag("guide", !guide)));
            }
        }
        if plan.transport {
            self.transport_flags(ui, l, h);
        }
    }
}
