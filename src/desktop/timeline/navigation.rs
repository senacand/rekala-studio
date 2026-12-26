// SPDX-License-Identifier: MPL-2.0
//! Timeline navigation is local view state. Wheel and playback preferences
//! survive a restart without becoming part of the project revision.
use super::*;
#[derive(Default, Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
pub(in crate::desktop) enum Wheel {
    #[default]
    Context,
    Horizontal,
    Zoom,
}
#[derive(Default, Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
pub(in crate::desktop) enum Follow {
    #[default]
    Page,
    Continuous,
    Off,
}
#[derive(Default, Serialize, Deserialize, Clone, Copy)]
#[serde(default)]
pub(in crate::desktop) struct Settings {
    pub wheel: Wheel,
    pub follow: Follow,
}
#[derive(Clone, Copy)]
enum Part {
    Left,
    Middle,
    Right,
}
#[derive(Clone, Copy)]
struct RailDrag {
    part: Part,
    start: f32,
    end: f32,
    origin: f32,
}
#[derive(Default)]
pub(super) struct Navigation {
    pub settings: Settings,
    manual: bool,
    rail: Option<RailDrag>,
    edge_start: f32,
    drag_span: f32,
    drag_max: f32,
}
#[derive(Clone, Copy)]
enum Motion {
    Zoom(f32),
    Pan(f32, f32),
}
fn wheel_action(
    map: Wheel,
    mods: egui::Modifiers,
    delta: Vec2,
    labels: bool,
    over_tracks: bool,
    over_bar: bool,
) -> Motion {
    let horizontal = delta.x.abs() > delta.y.abs();
    if mods.shift {
        return Motion::Pan(if horizontal { delta.x } else { delta.y }, 0.);
    }
    if map == Wheel::Context && !mods.alt && !mods.command && over_tracks && delta.x.abs() > 0.001 {
        return Motion::Pan(delta.x, delta.y);
    }
    if horizontal {
        return Motion::Pan(delta.x, 0.);
    }
    if mods.alt
        || mods.command && map != Wheel::Horizontal
        || over_bar
        || !mods.command && map != Wheel::Horizontal && !labels && (!over_tracks || map == Wheel::Zoom)
    {
        return Motion::Zoom(1.22f32.powf(delta.y.clamp(-12., 12.)));
    }
    if labels || over_tracks && (map == Wheel::Context || mods.command) {
        Motion::Pan(0., delta.y)
    } else {
        Motion::Pan(delta.y, 0.)
    }
}
struct Range {
    left: f32,
    right: f32,
}
impl RailDrag {
    fn position(self, x: f32, scale: f32, duration: f32) -> Range {
        let shift = (x - self.origin) * scale;
        let min = duration.min(7.);
        match self.part {
            Part::Left => Range {
                left: (self.start + shift).clamp(0., (self.end - min).max(0.)),
                right: self.end,
            },
            Part::Right => Range {
                left: self.start,
                right: (self.end + shift).clamp((self.start + min).min(duration), duration),
            },
            Part::Middle => {
                let w = self.end - self.start;
                let left = (self.start + shift).clamp(0., (duration - w).max(0.));
                Range {
                    left,
                    right: left + w,
                }
            }
        }
    }
}
impl Tracks {
    pub(in crate::desktop) fn navigation(&self) -> Settings {
        self.nav.settings
    }
    pub(in crate::desktop) fn set_navigation(&mut self, settings: Settings) {
        self.nav = Navigation {
            settings,
            ..Default::default()
        };
    }
    pub(in crate::desktop) fn center(&mut self, duration: f32, t: i32) {
        let count = duration / self.zoom;
        self.x = (t as f32 - count * 0.5).clamp(0., (duration - count).max(0.));
    }
    pub(in crate::desktop) fn zoom_clock(&mut self, duration: f32, t: i32, factor: f32) {
        let at = (t as f32 - self.x) * self.zoom / duration;
        self.zoom_at(factor, if (0.0..=1.).contains(&at) { at } else { 0.5 }, duration);
    }
    pub(in crate::desktop) fn cancel_pan(&mut self, duration: f32) -> bool {
        let Some(d) = self.nav.rail.take() else {
            return false;
        };
        self.x = d.start;
        self.zoom = duration / (d.end - d.start).max(1.);
        true
    }
}
impl Navigation {
    pub(super) fn begin_motion(&mut self, a: Axis, ticks: i32) {
        self.edge_start = a.start;
        self.drag_span = a.r.width() / a.ppf;
        self.drag_max = (ticks as f32 - self.drag_span).max(0.);
    }
    fn edge_pan(&self, a: Axis, x: f32, dt: f32) -> f32 {
        let speed = ((x - a.r.right() + 18.).max(0.) + (x - a.r.left() - 18.).min(0.)) / 48.;
        (a.start + speed.clamp(-1., 1.) * self.drag_span * dt.clamp(0., 0.06)).clamp(0., self.drag_max)
    }
}
impl Tracks {
    pub(super) fn drag_frames(&mut self, ui: &Ui, a: Axis, x: f32, dx: f32) -> i32 {
        let next = self.nav.edge_pan(a, x, ui.input(|i| i.stable_dt));
        if next != a.start {
            self.x = next;
            ui.ctx().request_repaint();
        }
        (dx / a.ppf + a.start - self.nav.edge_start).round() as i32
    }
    fn follow(&mut self, duration: f32, play: bool, t: i32) {
        if !play {
            self.nav.manual = false;
        }
        let count = duration / self.zoom;
        if play && !self.nav.manual {
            match self.nav.settings.follow {
                Follow::Continuous => self.center(duration, t),
                Follow::Page => {
                    let tick = t as f32;
                    if tick >= self.x + count || tick < self.x {
                        self.x = tick;
                    }
                }
                Follow::Off => (),
            }
        }
        self.x = self.x.clamp(0., (duration - count).max(0.));
    }
    pub(super) fn wheel_input(
        &mut self,
        ui: &Ui,
        r: Rect,
        body: Rect,
        tick: i32,
        playing: bool,
        duration: f32,
    ) {
        let ctx = ui.ctx();
        if let Some(pos) = ctx
            .pointer_hover_pos()
            .filter(|p| r.contains(*p) && p.y >= body.top() - 34.)
            && self.drag.is_none()
            && self.nav.rail.is_none()
        {
            let labels = pos.x < body.left() || pos.x > body.right();
            let rail = pos.y >= r.bottom() - 24.;
            let rows = pos.y >= body.top() && !rail;
            let (motion, events) = ui.input(|i| {
                let held = (i.pointer.middle_down() || i.pointer.secondary_down())
                    && i.pointer
                        .press_origin()
                        .is_some_and(|p| r.contains(p) && p.y >= body.top() - 34.);
                let pan = if held { i.pointer.delta() } else { Vec2::ZERO };
                let mut events = vec![];
                for event in &i.events {
                    match event {
                        egui::Event::MouseWheel {
                            delta,
                            modifiers,
                            unit,
                            ..
                        } => {
                            let factor = match unit {
                                egui::MouseWheelUnit::Line => 1.,
                                egui::MouseWheelUnit::Point => 1. / 50.,
                                egui::MouseWheelUnit::Page => 5.,
                            };
                            events.push(wheel_action(
                                self.nav.settings.wheel,
                                *modifiers,
                                *delta * factor,
                                labels,
                                rows,
                                rail,
                            ))
                        }
                        egui::Event::Zoom(factor) => events.push(Motion::Zoom(*factor)),
                        _ => (),
                    }
                }
                (pan, events)
            });
            if motion != Vec2::ZERO {
                self.nav.manual = playing;
                self.x -= motion.x * duration / (self.zoom * body.width().max(1.));
                self.y -= motion.y;
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            }
            for m in events {
                match m {
                    Motion::Pan(x, y) => {
                        self.y -= y * 75.;
                        self.x -= x * (duration / self.zoom * 0.088).max(1.);
                        if x != 0. {
                            self.nav.manual = playing;
                        }
                    }
                    Motion::Zoom(factor) => {
                        if rail || labels {
                            self.zoom_clock(duration, tick, factor)
                        } else {
                            self.zoom_at(
                                factor,
                                ((pos.x - body.left()) / body.width().max(1.)).clamp(0., 1.),
                                duration,
                            )
                        }
                        self.nav.manual = playing;
                    }
                }
            }
        }
        if self.drag.as_ref().is_some_and(Drag::edits_time) {
            // Extending a clip may grow the scene. Keep the original time scale
            // throughout the gesture so the pointer stays on the same frame.
            self.zoom = (duration / self.nav.drag_span.max(1.)).max(1.);
        } else {
            self.follow(duration, playing, tick);
        }
    }
    pub(super) fn rail(&mut self, ui: &Ui, hor: Rect, t: i32, duration: f32, playing: bool, c: Palette) {
        let p = ui.painter();
        let w = hor.width().max(1.);
        let count = duration / self.zoom;
        let scale = duration / w;
        let left = hor.left() + self.x / scale;
        let right = left + count / scale;
        fill(p, hor, c.control);
        let slider = rect(left, hor.top(), (right - left).max(8.), hor.height()).intersect(hor);
        fill(p, slider, c.weak);
        let clock_x = hor.left() + t as f32 / scale;
        fill(p, rect(clock_x - 1., hor.top(), 3., hor.height()), c.base);
        fill(p, rect(clock_x, hor.top(), 1.5, hor.height()), c.playhead);
        let part = |x: f32| {
            let threshold = (slider.width() * 0.3).min(13.);
            if (x - slider.left()).abs() < threshold {
                Part::Left
            } else if (x - slider.right()).abs() < threshold {
                Part::Right
            } else {
                Part::Middle
            }
        };
        let hit = region(
            ui,
            hor.expand2(vec2(0., 2.)),
            "time slider",
            Sense::click_and_drag(),
        )
        .on_hover_text("Drag the middle to pan or an edge to zoom. Double-click to fit.");
        let pos = ui.ctx().pointer_hover_pos().unwrap_or(hor.min);
        if slider.width() > 28. {
            for x in [slider.left() + 6., slider.right() - 8.] {
                let tone = if hit.hovered() && (pos.x - x).abs() < 10. {
                    c.teal
                } else {
                    c.panel
                };
                for dx in [0., 3.] {
                    fill(
                        p,
                        rect(
                            x + dx,
                            hor.top() + 3.,
                            if dx == 0. { 2. } else { 1. },
                            hor.height() - 6.,
                        ),
                        tone,
                    );
                }
            }
        }
        if slider.width() > 100. {
            for dx in [-4., 0., 4.] {
                vline(p, slider.shrink(3.), slider.center().x + dx, c.panel);
            }
        }
        if hit.double_clicked() {
            self.zoom = 1.;
            self.x = 0.;
            self.nav.rail = None;
            return;
        }
        if hit.drag_started_by(PointerButton::Primary) {
            let x = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos).x;
            if !(slider.left()..=slider.right()).contains(&x) {
                self.center(duration, ((x - hor.left()) * scale) as i32);
            }
            self.nav.rail = Some(RailDrag {
                part: part(x),
                start: self.x,
                end: self.x + count,
                origin: x,
            });
        }
        if let Some(d) = self.nav.rail {
            if !ui.input(|i| i.focused) {
                self.cancel_pan(duration);
                return;
            }
            let range = d.position(pos.x, scale, duration);
            self.x = range.left;
            self.zoom = (duration / (range.right - range.left).max(1.)).max(1.);
            self.nav.manual = playing;
            if !ui.input(|i| i.pointer.primary_down()) {
                self.nav.rail = None
            }
        } else if hit.clicked() {
            self.center(duration, ((pos.x - hor.left()) * scale) as i32);
            self.nav.manual = playing;
        }
        if hit.hovered() || hit.dragged() {
            ui.ctx()
                .set_cursor_icon(match self.nav.rail.map_or_else(|| part(pos.x), |d| d.part) {
                    Part::Left | Part::Right => CursorIcon::ResizeHorizontal,
                    Part::Middle if hit.dragged() => CursorIcon::Grabbing,
                    Part::Middle => CursorIcon::Grab,
                });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_keep_the_opposite_endpoint() {
        let mut drag = RailDrag {
            part: Part::Left,
            start: 30.,
            end: 630.,
            origin: 50.,
        };
        let r = drag.position(130., 3., 700.);
        assert_eq!((r.left, r.right), (270., 630.));
        drag.part = Part::Right;
        let r = drag.position(-400., 3., 700.);
        assert_eq!((r.left, r.right), (30., 37.));
        drag.part = Part::Middle;
        let r = drag.position(300., 3., 700.);
        assert_eq!((r.left, r.right), (100., 700.));
    }
    #[test]
    fn manual_pan_suspends_follow_until_pause() {
        let mut nav = Tracks {
            zoom: 4.,
            ..Default::default()
        };
        nav.follow(400., true, 102);
        assert_eq!(nav.x, 102.);
        nav.nav.settings.follow = Follow::Continuous;
        nav.follow(400., true, 104);
        assert_eq!(nav.x, 54.);
        nav.nav.manual = true;
        nav.follow(400., true, 221);
        assert_eq!(nav.x, 54.);
        nav.follow(400., false, 221);
        nav.follow(400., true, 221);
        assert_eq!(nav.x, 171.);
        nav.nav.settings.follow = Follow::Off;
        nav.follow(400., true, 370);
        assert_eq!(nav.x, 171.);
    }
    #[test]
    fn edge_pan_is_limited_to_the_original_view_extent() {
        let a = Axis {
            r: rect(50., 0., 600., 90.),
            start: 80.,
            ppf: 6.,
        };
        let mut nav = Navigation::default();
        nav.begin_motion(a, 181);
        assert_eq!(nav.edge_pan(a, 800., 0.05), 81.);
        assert_eq!(nav.edge_pan(a, 500., 0.05), 80.);
        assert_eq!(nav.edge_pan(a, -20., 0.05), 75.);
    }
    #[test]
    fn scrolling_has_context() {
        let wheel =
            |mode, mods, labels, tracks| wheel_action(mode, mods, vec2(0., -1.), labels, tracks, false);
        let normal = egui::Modifiers::default();
        let ctrl = egui::Modifiers {
            command: true,
            ..normal
        };
        assert!(matches!(
            wheel(Wheel::Context, normal, false, true),
            Motion::Pan(0., -1.)
        ));
        assert!(matches!(wheel(Wheel::Context,normal,false,false),Motion::Zoom(f) if f<1.));
        assert!(matches!(
            wheel(Wheel::Context, ctrl, false, true),
            Motion::Zoom(_)
        ));
        assert!(matches!(
            wheel(Wheel::Horizontal, normal, false, true),
            Motion::Pan(-1., 0.)
        ));
        assert!(matches!(
            wheel(Wheel::Horizontal, ctrl, false, true),
            Motion::Pan(0., -1.)
        ));
        assert!(matches!(
            wheel(Wheel::Zoom, normal, true, true),
            Motion::Pan(0., -1.)
        ));
    }
}
