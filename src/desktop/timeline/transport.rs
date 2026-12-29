// SPDX-License-Identifier: MPL-2.0
//! The center transport stays pinned to the window midpoint. Reserve space
//! for the right controls before measuring the optional audio meter.
use super::*;
use crate::desktop::timing::Command;

impl App {
    pub(super) fn range_menu(&mut self, pt: Pos2) {
        let Some(sc) = self.e.active() else {
            return;
        };
        let [a, b] = self.e.focus.play_range(sc);
        let clock = timeline_origin(&self.e);
        self.show_menu(
            "Playback range",
            pt,
            vec![
                Entry::new(
                    Icon::Play,
                    if self.preview.warm {
                        "Stop pre-render"
                    } else {
                        "Pre-render from playhead"
                    },
                    Action::PreRender,
                )
                .help(if self.preview.warm {
                    "Keep the frames already cached"
                } else {
                    "Cache preview frames from the current time"
                }),
                Entry::new(Icon::In, "Start range here", Action::Range(true))
                    .help("Start playback at the current frame"),
                Entry::new(Icon::Out, "End range here", Action::Range(false))
                    .help("Stop playback after the current frame"),
                Entry::new(Icon::Reset, "Clear range", Action::ResetRange).help("Play the entire timeline"),
                Entry::new(Icon::Clips, "Use this scene", Action::SceneRange).info("Range", &sc.name),
                Entry::new(Icon::In, "Go to in", Action::GoToRange(true)).info("Jump", timecode(a + clock)),
                Entry::new(Icon::Out, "Go to out", Action::GoToRange(false))
                    .info("Jump", timecode(b + clock)),
                Entry::new(Icon::Clock, "Duration…", Action::Duration),
                Entry::new(Icon::FitTime, "Fit to content", Action::Fit),
            ],
        )
    }

    pub(super) fn transport_bar(&mut self, ui: &Ui, r: Rect, sc: &Source) {
        let w = r.width();
        let mid = (w / 2.).floor();
        let compact = w < 1230.;
        self.timeline_path(ui, r, sc, compact);
        self.playback_clock(ui, r, sc, mid, compact);
        self.playback_buttons(ui, r, mid);

        let range_w = if compact {
            34.
        } else if self.e.focus.range.is_some() && w >= 1460. {
            185.
        } else {
            86.
        };
        let mut bar = ToolRow::new(area(r, mid + 137., 9., w - mid - 137., 30.));
        let gap = if compact { 2. } else { 3. };
        bar.tail(if compact { 182. } else { 247. }, 0.);
        let snap = bar.tail(34., gap);
        let mark = bar.tail(34., gap);
        let range = bar.tail(range_w, 5.);
        if self.transport_meter(ui, sc, bar) {
            return;
        }
        self.playback_options(ui, compact, range, mark, snap);
        self.timeline_zoom(ui, r, sc, compact);
    }
    fn timeline_path(&mut self, ui: &Ui, r: Rect, sc: &Source, compact: bool) {
        let c = self.kit.colors;
        let p = ui.painter();
        let w = r.width();
        let mut left = 9.;
        if let Some(visit) = self.e.focus.parents.last() {
            let name = self
                .e
                .project
                .source(&visit.source)
                .map_or("Back", |s| s.name.as_str());
            let ww = (measure(p, name, 13.) + 42.)
                .min(144.)
                .min((w * 0.5 - 350.).max(120.) * 0.42);
            let title = ellipsis(p, name, 13., ww - 36.);
            if self
                .kit
                .button(
                    ui,
                    area(r, left, 9., ww, 30.),
                    Button::new("parent-scene", &title)
                        .icon(Icon::Back)
                        .hint("Back to parent Scene")
                        .flat(),
                )
                .clicked()
            {
                self.action(Action::Back)
            }
            left += ww + 4.;
            self.kit
                .icon(p, r.min + vec2(left + 6., 24.), Icon::Right, 13., c.secondary);
            left += 16.;
        } else {
            self.kit.icon(
                p,
                r.min + vec2(left + 16., 24.),
                if sc.is_set { Icon::World } else { Icon::Layers },
                16.,
                c.teal,
            );
            left += 29.;
        }
        let span = (measure(p, &sc.name, 14.) + 39.)
            .max(92.)
            .min((w * 0.5 - left - if compact { 295. } else { 361. }).max(52.));
        let title = ellipsis(p, &sc.name, 14., span - 29.);
        let scene = area(r, left, 9., span, 30.);
        let response = click(ui, scene, "timeline source").on_hover_text(&sc.name);
        if response.hovered() {
            fill(p, scene, c.raised)
        }
        label(p, area(scene, 6., 0., span - 28., 30.), &title, 14., c.ink);
        self.kit.icon(
            p,
            pos2(scene.right() - 12., scene.center().y),
            Icon::Down,
            14.,
            c.secondary,
        );
        if response.clicked() {
            self.scene_path_menu(scene.left_bottom());
        }
    }
    fn playback_clock(&mut self, ui: &Ui, r: Rect, sc: &Source, mid: f32, compact: bool) {
        let p = ui.painter();
        let c = self.kit.colors;
        let snip = area(
            r,
            mid - if compact { 279. } else { 345. },
            9.,
            if compact { 35. } else { 101. },
            30.,
        );
        if self
            .kit
            .button(
                ui,
                snip,
                Button::new("scissors", if compact { "" } else { "Scissors" })
                    .icon(Icon::Split)
                    .hint(keyboard::tip(&Action::Scissors))
                    .flat()
                    .selected(self.tracks.scissors),
            )
            .clicked()
        {
            self.action(Action::Scissors);
        }
        let clock = area(r, mid - 232., 1., 119., 45.);
        center(
            p,
            area(clock, 0., 0., 119., 25.),
            &timecode(self.e.focus.time + timeline_origin(&self.e)),
            18.,
            c.playhead,
        );
        center(
            p,
            area(clock, 0., 23., 119., 18.),
            &if self.e.focus.parents.is_empty() {
                timecode(sc.ticks)
            } else {
                format!("Source   {} f", self.e.focus.time)
            },
            12.,
            c.secondary,
        );
        if click(ui, area(clock, 0., 0., 119., 24.), "go to time")
            .on_hover_text(keyboard::tip(&Action::Timing(Command::Jump)))
            .clicked()
        {
            self.action(Action::Timing(Command::Jump))
        }
        if click(ui, area(clock, 0., 24., 119., 20.), "change duration")
            .on_hover_text("Change duration")
            .clicked()
        {
            self.action(Action::Duration)
        }
        vline(p, r.shrink(11.), clock.right() + 8., c.line);
    }
    fn playback_buttons(&mut self, ui: &Ui, r: Rect, mid: f32) {
        for (dx, icon, delta) in [(-89., Icon::Previous, -1), (53., Icon::Next, 1)] {
            let hint = keyboard::step_tip(delta);
            if self
                .kit
                .button(
                    ui,
                    area(r, mid + dx, 8., 36., 32.),
                    Button::icon_only(("step", delta), icon, hint),
                )
                .clicked()
            {
                self.jump_to(self.e.focus.time.saturating_add(delta));
            }
        }
        let play = self.e.focus.playing;
        if self
            .kit
            .button(
                ui,
                area(r, mid - 43., 6., 86., 36.),
                Button::new("play", if play { "Pause" } else { "Play" })
                    .icon(if play { Icon::Pause } else { Icon::Play })
                    .hint(keyboard::key(&Action::Play))
                    .flat()
                    .selected(play)
                    .large(),
            )
            .clicked()
        {
            self.action(Action::Play)
        }
        if self
            .kit
            .button(
                ui,
                area(r, mid + 95., 8., 36., 32.),
                Button::icon_only("loop", Icon::Loop, "Loop playback").selected(self.e.focus.looping),
            )
            .clicked()
        {
            self.action(Action::Timing(Command::Loop))
        }
    }

    // The badge spans the project mix, even when a different layer or Scene
    // is selected. A clip context menu only clears solos in that Scene.
    fn transport_meter(&mut self, ui: &Ui, sc: &Source, mut bar: ToolRow) -> bool {
        let c = self.kit.colors;
        let p = ui.painter();
        let sound = |l: &Layer| rekala_studio::audio::has_audio(&self.e.project, l);
        if bar.remaining() >= 24. && self.e.project.has_solos() {
            let wide = bar.remaining() >= 69.;
            let badge = bar.take(if wide { 66. } else { 24. }, 8.).shrink2(vec2(0., 1.));
            fill(p, badge, c.amber);
            center(p, badge, if wide { "Solo   ×" } else { "S" }, 12., c.base);
            if click(ui, badge, "clear solo")
                .on_hover_text("Clear all solos for playback and export")
                .clicked()
            {
                self.action(Action::Timing(Command::ClearProjectSolos));
                return true;
            }
        }
        let length = bar.remaining().min(135.);
        if length >= 50.
            && (!self.e.meters.is_null()
                || sc.layers.iter().any(|l| l.audio() && sound(l))
                || !self.e.focus.parents.is_empty())
        {
            let meter = bar.take(length, 0.).shrink2(vec2(0., 1.));
            let level = |key: &str| n(&self.e.meters, key, -90.) as f32;
            for (idx, key) in ["leftDbfs", "rightDbfs"].iter().enumerate() {
                let bar = area(meter, 0., 7. + 8. * idx as f32, length - 6., 5.);
                fill(p, bar, c.weak);
                let db = level(key);
                fill(
                    p,
                    area(bar, 0., 0., bar.width() * ((db + 60.) / 60.).clamp(0., 1.), 5.),
                    c.audio_wave,
                );
                if db > -6. {
                    fill(
                        p,
                        area(
                            bar,
                            bar.width() * 0.9,
                            0.,
                            bar.width() * (db + 6.).clamp(0., 6.) / 60.,
                            5.,
                        ),
                        c.amber,
                    );
                }
                let peak = level("heldDbfs");
                if peak > -60. {
                    vline(
                        p,
                        bar,
                        bar.left() + bar.width() * ((peak + 60.) / 60.).min(1.),
                        c.ink,
                    );
                }
                fill(
                    p,
                    area(bar, length - 4., 0., 4., 5.),
                    if peak > 0. { c.red } else { c.weak },
                );
            }
            let tip = if self.e.meters.is_null() {
                "Stereo output level in dBFS".into()
            } else {
                format!(
                    "Left {:.1} dBFS   ·   Right {:.1} dBFS\nPeak {:.1} dBFS",
                    level("leftDbfs"),
                    level("rightDbfs"),
                    level("heldDbfs")
                )
            };
            region(ui, meter, "output meter", Sense::hover()).on_hover_text(tip);
        }

        false
    }
    fn playback_options(&mut self, ui: &Ui, compact: bool, end: Rect, mark: Rect, snap: Rect) {
        let range_text = if let Some([a, b]) = self.e.focus.range.filter(|_| end.width() > 100.) {
            format!("{} – {}", timecode(a), timecode(b))
        } else {
            "Range".to_string()
        };
        if self
            .kit
            .button(
                ui,
                end,
                Button::new("range", if compact { "" } else { &range_text })
                    .icon(Icon::Trim)
                    .hint("Playback range")
                    .flat()
                    .selected(self.e.focus.range.is_some())
                    .compact(),
            )
            .clicked()
        {
            self.range_menu(end.left_bottom());
        }
        let pinned = self.e.has_review_pins();
        if self
            .kit
            .button(
                ui,
                mark,
                Button::icon_only(
                    "pin",
                    Icon::Pin,
                    if pinned {
                        keyboard::tip(&Action::Timing(Command::Notes))
                    } else {
                        keyboard::tip(&Action::Marker(NoteAction::Pin))
                    },
                )
                .selected(pinned),
            )
            .clicked()
        {
            if pinned {
                let result = self.time_action(Command::Notes, mark.left_bottom());
                self.finish(result);
            } else {
                self.action(Action::Marker(NoteAction::Pin))
            }
        }
        if self
            .kit
            .button(
                ui,
                snap,
                Button::icon_only(
                    "snap",
                    Icon::Magnet,
                    "Snap the playhead to markers, beats and clip edges. Snap clips and canvas guides. Hold Alt to bypass.",
                )
                .selected(self.tracks.snap),
            )
            .clicked()
        {
            self.action(Action::Timing(Command::Snap));
        }
    }
    fn timeline_zoom(&mut self, ui: &Ui, r: Rect, sc: &Source, compact: bool) {
        let w = r.width();
        let size = if compact { 64. } else { 97. };
        let start = w - size - 83.;
        let duration = sc.ticks as f32;
        let anchor = (self.e.focus.time as f32 - self.tracks.x) * self.tracks.zoom / duration;
        for (x, key, icon, help, mult) in [
            (start - 33., "out", Icon::ZoomOut, "Zoom out", 0.69),
            (w - 79., "in", Icon::ZoomIn, "Zoom in", 1.45),
            (w - 43., "fit", Icon::FitTime, "Fit timeline", 0.),
        ] {
            if self
                .kit
                .button(
                    ui,
                    area(r, x, 8., 30., 31.),
                    Button::icon_only(("zoom", key), icon, help),
                )
                .clicked()
            {
                self.tracks.zoom_at(mult, anchor.clamp(0., 1.), duration);
            }
        }
        let limit = (duration / 7.).max(1.01);
        let mut v = self.tracks.zoom.ln() / limit.ln();
        let r = area(r, start, 16., size, 14.);
        if self
            .kit
            .slider(ui, r, &mut v, Slider::new("zoom scrub", "Timeline zoom").scrub())
            .changed()
        {
            self.tracks
                .zoom_at(limit.powf(v) / self.tracks.zoom, anchor.clamp(0., 1.), duration);
        }
    }
}
