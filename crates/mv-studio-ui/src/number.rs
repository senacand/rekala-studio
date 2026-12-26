// SPDX-License-Identifier: MPL-2.0
//! Bounded draft values for forms. The property scrubber in the editor
//! owns keyframes, units and multi-selection and stays a separate control.
use super::*;
use std::ops::RangeInclusive;

#[must_use]
pub struct NumberField<'a, V> {
    key: egui::IdSalt,
    range: RangeInclusive<V>,
    speed: f64,
    suffix: &'a str,
    decimals: Option<usize>,
}
impl<'a, V> NumberField<'a, V> {
    pub fn new(key: impl egui::AsIdSalt, range: RangeInclusive<V>) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            range,
            speed: 1.,
            suffix: "",
            decimals: None,
        }
    }
    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }
    pub fn suffix(mut self, suffix: &'a str) -> Self {
        self.suffix = suffix;
        self
    }
    pub fn decimals(mut self, max: usize) -> Self {
        self.decimals = Some(max);
        self
    }
}

impl Kit {
    /// A labelled slider and editable number bound to the same draft.
    /// The number remains usable in a narrow panel. For integer types, the
    /// slider moves one integer per arrow. Float fields use their drag speed.
    pub fn adjustment<V: egui::emath::Numeric>(
        &self,
        ui: &mut Ui,
        title: &str,
        value: &mut V,
        field: NumberField<'_, V>,
    ) -> bool {
        let before = *value;
        let bounds = full_row(ui, metrics::CONTROL_HEIGHT);
        let mut row = ToolRow::new(bounds);
        let number = row.tail(75., metrics::GROUP_GAP);
        let caption = row.take(72., metrics::GROUP_GAP);
        if caption.is_positive() {
            let text = ellipsis(ui.painter(), title, metrics::BODY, caption.width());
            label(ui.painter(), caption, &text, metrics::BODY, self.colors.ink);
            if text != title {
                region(ui, caption, ("adjustment name", field.key), Sense::hover()).on_hover_text(title);
            }
        }
        let min = field.range.start().to_f64();
        let max = field.range.end().to_f64();
        let span = max - min;
        if row.remaining() >= 32. && span.is_finite() && span > 0. {
            let step = if V::INTEGRAL {
                1.
            } else {
                field.speed.abs().max(f64::EPSILON)
            };
            let mut t = ((value.to_f64() - min) / span).clamp(0., 1.) as f32;
            let track = row.take(row.remaining(), 0.).shrink2(vec2(4., 0.));
            let spec = Slider::new(field.key, title).scaled(min, max, step, V::INTEGRAL);
            let hit = self.slider(ui, track, &mut t, spec);
            // An adjustment is an editable field. A timeline scrubber, in
            // contrast, must leave playback shortcuts with the workspace.
            if hit.clicked_by(egui::PointerButton::Primary) || hit.drag_stopped() {
                hit.request_focus();
            }
            if hit.changed() {
                let v = min + span * f64::from(t);
                *value = V::from_f64(if V::INTEGRAL { v.round() } else { v });
            }
        }
        self.number(ui, number, value, field);
        *value != before
    }

    /// Edit by dragging, clicking to type, or using the arrow keys. The
    /// value is a draft. Use the response to decide when to commit an edit.
    pub fn number<V: egui::emath::Numeric>(
        &self,
        ui: &mut Ui,
        r: Rect,
        value: &mut V,
        field: NumberField<'_, V>,
    ) -> Response {
        let id = ui.make_persistent_id(("adjust", field.key));
        // DragValue uses the next auto ID. Give the field its own scope
        // so inserting a sibling, scrolling or resizing cannot move focus.
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(r).scope_id(id));
        sub.set_clip_rect(ui.clip_rect().intersect(r));
        sub.spacing_mut().interact_size = r.size();
        sub.spacing_mut().button_padding = vec2(5., 2.);
        sub.style_mut().override_font_id = Some(font(metrics::ACTION));
        let c = self.colors;
        let inactive = &mut sub.style_mut().visuals.widgets.inactive;
        inactive.bg_fill = c.field;
        inactive.weak_bg_fill = c.field;
        inactive.fg_stroke.color = c.ink;
        inactive.bg_stroke = Stroke::NONE;
        inactive.corner_radius = egui::CornerRadius::ZERO;
        let field = egui::DragValue::new(value)
            .speed(field.speed)
            .range(field.range)
            .max_decimals_opt(field.decimals)
            .suffix(field.suffix);
        let response = sub.place(r, field);
        hline(
            ui.painter(),
            r,
            r.bottom() - 1.,
            if response.has_focus() { c.teal } else { c.weak },
        );
        response
    }
}
