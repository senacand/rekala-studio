// SPDX-License-Identifier: MPL-2.0
//! Horizontal unit sliders. The caller converts logical values (for example
//! logarithmic time zoom) and decides whether edits are live or drafts.
use super::*;
use egui::accesskit::{Action, ActionData};

/// Public slider positions are normalized. A linked number field also
/// supplies the logical scale for keyboard steps and assistive technology.
#[derive(Clone, Copy)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    whole: bool,
}
impl Scale {
    const PERCENT: Self = Self {
        min: 0.,
        max: 100.,
        step: 1.,
        whole: true,
    };
    fn unit(self, v: f64) -> f32 {
        ((v - self.min) / (self.max - self.min)).clamp(0., 1.) as f32
    }
    fn value(self, t: f32) -> f64 {
        let v = self.min + f64::from(t) * (self.max - self.min);
        if self.whole { v.round() } else { v }
    }
}

#[derive(Clone, Copy)]
enum Style {
    Normal,
    Compact,
    Scrub,
}

#[derive(Clone, Copy)]
#[must_use]
pub struct Slider<'a> {
    key: egui::IdSalt,
    name: &'a str,
    style: Style,
    scale: Scale,
}
impl<'a> Slider<'a> {
    pub fn new(key: impl egui::AsIdSalt, name: &'a str) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            name,
            style: Style::Normal,
            scale: Scale::PERCENT,
        }
    }
    /// Match keyboard steps and the accessibility value to the adjacent
    /// numeric readout. The pointer still travels over the unit interval.
    pub fn units(self, min: f64, max: f64, step: f64) -> Self {
        if (max - min).is_finite() && max > min && step.is_finite() && step > 0. {
            self.scaled(min, max, step, false)
        } else {
            self
        }
    }
    pub(super) fn scaled(mut self, min: f64, max: f64, step: f64, whole: bool) -> Self {
        self.scale = Scale {
            min,
            max,
            step,
            whole,
        };
        self
    }
    pub fn compact(mut self) -> Self {
        self.style = Style::Compact;
        self
    }
    /// A position on an unfilled rail.
    pub fn scrub(mut self) -> Self {
        self.style = Style::Scrub;
        self
    }
}

#[derive(Clone, Copy)]
struct Drag {
    start: f32,
    cancelled: bool,
}

/// Check before dispatching global Escape. Only the active widget can
/// own the event. Losing the panel can't leave a global drag lock behind.
pub fn dragging_slider(ctx: &egui::Context) -> bool {
    // Escape clears the dragged ID before the app routes shortcuts.
    // The release frame still belongs to this control.
    ctx.dragged_id()
        .or_else(|| ctx.drag_stopped_id())
        .is_some_and(|id| ctx.data(|d| d.get_temp::<Drag>(id).is_some()))
}

impl Kit {
    /// The bounds describe the track, including its vertical hit area.
    /// Values range from 0 through 1. Use Response::changed for live edits.
    pub fn slider(&self, ui: &Ui, bounds: Rect, value: &mut f32, desc: Slider<'_>) -> Response {
        let (hit_rect, thickness, handle) = match desc.style {
            Style::Normal => (bounds, 4., vec2(8., 14.)),
            Style::Compact => (bounds.expand2(vec2(5., 0.)), 2., vec2(6., 10.)),
            Style::Scrub => (bounds.expand2(vec2(5., 0.)), 4., vec2(5., 12.)),
        };
        let key = ("slider", desc.key);
        let enabled = ui.is_enabled() && bounds.is_positive();
        let mut hit = region(
            ui,
            hit_rect,
            key,
            if enabled {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        if enabled {
            hit = hit.on_hover_cursor(CursorIcon::ResizeHorizontal);
            let before = *value;
            if let Some(next) = position(ui, &hit, bounds, before, desc.scale) {
                *value = next.clamp(0., 1.);
                if *value != before {
                    hit.mark_changed();
                }
            }
        }
        announce(ui, &hit, desc, *value, enabled);
        if !bounds.is_positive() {
            return hit;
        }
        let p = ui.painter();
        let c = self.colors;
        let active = enabled && (hit.hovered() || hit.dragged() || hit.has_focus());
        let (rail, progress, thumb) = match desc.style {
            Style::Normal => (c.weak, Some(c.edge), c.ink),
            Style::Compact if active => (c.weak, Some(c.teal), c.teal),
            Style::Compact => (c.weak, Some(c.audio_wave), c.secondary),
            Style::Scrub => (c.line, None, c.ink),
        };
        let track = Rect::from_center_size(bounds.center(), vec2(bounds.width(), thickness));
        let end = track.left() + track.width() * value.clamp(0., 1.);
        fill(p, track, rail);
        if let Some(color) = progress {
            fill(p, Rect::from_min_max(track.min, pos2(end, track.bottom())), color);
        }
        fill(
            p,
            Rect::from_center_size(pos2(end, track.center().y), handle),
            if enabled { thumb } else { c.weak },
        );
        focus_control(&hit, p, c);
        hit
    }
}

fn position(ui: &Ui, hit: &Response, track: Rect, current: f32, scale: Scale) -> Option<f32> {
    let id = hit.id;
    if hit.drag_started() {
        ui.data_mut(|d| {
            d.insert_temp(
                id,
                Drag {
                    start: current,
                    cancelled: false,
                },
            )
        });
    }
    if hit.dragged() || hit.drag_stopped() {
        let mut drag = ui.data(|d| d.get_temp::<Drag>(id))?;
        if hit.drag_stopped() {
            ui.data_mut(|d| d.remove::<Drag>(id));
        }
        if drag.cancelled {
            return None;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            drag.cancelled = true;
            if hit.dragged() {
                ui.data_mut(|d| d.insert_temp(id, drag));
            }
            return Some(drag.start);
        }
    }
    if hit.clicked() || hit.dragged() {
        return hit
            .interact_pointer_pos()
            .map(|pt| (pt.x - track.left()) / track.width());
    }
    if hit.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
    }
    let focused = hit.has_focus();
    ui.input(|i| {
        if let Some(v) = i
            .accesskit_action_requests(id, Action::SetValue)
            .filter_map(|a| match a.data {
                Some(ActionData::NumericValue(n)) if n.is_finite() => Some(n),
                _ => None,
            })
            .last()
        {
            return Some(scale.unit(v));
        }
        let mut delta = i.num_accesskit_action_requests(id, Action::Increment) as f32
            - i.num_accesskit_action_requests(id, Action::Decrement) as f32;
        if focused {
            delta += i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32;
        }
        (delta != 0.).then(|| scale.unit(scale.value(current) + f64::from(delta) * scale.step))
    })
}

fn announce(ui: &Ui, hit: &Response, desc: Slider<'_>, value: f32, enabled: bool) {
    let scale = desc.scale;
    let logical = scale.value(value);
    hit.widget_info(|| egui::WidgetInfo::slider(enabled, logical, desc.name));
    ui.ctx().accesskit_node_builder(hit.id, |node| {
        node.set_min_numeric_value(scale.min);
        node.set_max_numeric_value(scale.max);
        node.set_numeric_value_step(scale.step);
        if enabled {
            node.add_action(Action::SetValue);
            if logical < scale.max {
                node.add_action(Action::Increment);
            }
            if logical > scale.min {
                node.add_action(Action::Decrement);
            }
        }
    });
}
