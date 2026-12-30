// SPDX-License-Identifier: MPL-2.0
//! Presentation units for inspector and timeline fields. The project,
//! keyframes and MCP keep using the property's declared storage units.
use super::*;

pub(super) fn percent(p: &Property) -> bool {
    s(&p.meta, "display") == "percent"
        && matches!(p.kind.as_str(), "number" | "angle")
        && (p.max - p.min).is_finite()
        && p.max > p.min
}

/// Existing properties keep their native units and their text-entry
/// precision. A bounded interval alone is insufficient: coordinates, crop
/// edges, RGB channels and curve points have very different editing needs.
pub(super) fn adjustment(l: &Layer, k: &str, p: &Property) -> bool {
    if !p.choices().is_empty() || !arr(&p.meta, "presets").is_empty() {
        return false;
    }
    if percent(p) {
        return true;
    }
    if p.kind != "number" || !s(&p.meta, "unit").is_empty() {
        return false;
    }
    if l.kind == "model" && is_shape(k) {
        return p.min == 0. && p.max == 100.;
    }
    // Soft edges and decay may stop just short of zero to keep their
    // shader kernels well-defined. Keep the displayed minimum intact.
    if matches!(k, "softness" | "decay" | "param_softness") && (l.effect() || l.kind == "text") {
        return (0. ..=0.05).contains(&p.min) && p.max == 1.;
    }
    p.min == 0.
        && p.max == 1.
        && match k {
            "opacity" | "outOpacity" | "backgroundAlpha" | "fillOpacity" | "feather" => true,
            "letters" | "highlight" | "gradient" | "plate" | "glow" | "shadow" => l.kind == "text",
            "shadowStrength" | "coneSoft" => l.light(),
            "strength" | "mix" | "amount" | "blend" | "progress" | "density" | "fade" | "threshold"
            | "spill" | "protect" | "param_mix" | "param_amount" | "param_alpha" | "param_reveal" => {
                l.effect()
            }
            _ => false,
        }
}

impl Row<'_> {
    pub(super) fn input_value(&self) -> String {
        if percent(self.prop) {
            value_str((self.value - self.prop.min) * 100. / (self.prop.max - self.prop.min))
        } else {
            value_str(self.value)
        }
    }

    pub(super) fn parse_input(&self, text: &str) -> Option<f64> {
        let pct = percent(self.prop);
        let text = text.trim();
        let value = if pct {
            text.strip_suffix('%').unwrap_or(text).trim_end()
        } else {
            text
        };
        let v = value.replace(',', ".").parse::<f64>().ok()?;
        let raw = if pct {
            self.prop.min + (self.prop.max - self.prop.min) * (v / 100.)
        } else {
            v
        };
        raw.is_finite().then_some(raw)
    }

    pub(super) fn slider(&self, app: &mut App, ui: &Ui, bounds: Rect, title: &str) {
        let p = self.prop;
        let span = p.max - p.min;
        let mut t = ((self.value - p.min) / span).clamp(0., 1.) as f32;
        let spec = Slider::new(("property", self.id()), title);
        let step = if p.max == 1. { 0.01 } else { span / 100. };
        let spec = if percent(p) {
            spec
        } else {
            spec.units(p.min, p.max, step)
        };
        let hit = app.kit.slider(ui, bounds, &mut t, spec);
        // Live properties keep editor shortcuts (including Undo) after a
        // pointer drag. Tab can still focus the slider for arrow steps.
        let base = hit.id.with("initial");
        let dragging = hit.dragged_by(PointerButton::Primary) || hit.drag_stopped_by(PointerButton::Primary);
        if hit.drag_started_by(PointerButton::Primary) {
            ui.data_mut(|d| d.insert_temp(base, self.value));
            app.e.begin_gesture(&format!("Adjust {title}"));
        }
        if (hit.dragged() || hit.drag_stopped()) && ui.input(|i| !i.focused || i.key_pressed(Key::Escape)) {
            app.e.cancel_gesture();
        } else if hit.changed() {
            // The number keeps its original units, precision and scrub speed.
            let raw = if percent(p) {
                p.min + span * (f64::from(t) * 100.).round() / 100.
            } else {
                (((p.min + span * f64::from(t)) / step).round() * step).clamp(p.min, p.max)
            };
            if dragging {
                if app.e.in_gesture()
                    && let Some(start) = ui.data(|d| d.get_temp::<f64>(base))
                {
                    app.value_op(self.layer, self.key, raw - start, true);
                }
            } else if hit.clicked_by(PointerButton::Primary) || hit.has_focus() && !hit.dragged() {
                app.value_op(self.layer, self.key, raw, false);
            }
        }
        if hit.drag_stopped() {
            ui.data_mut(|d| d.remove::<f64>(base));
        }
        if hit.secondary_clicked() {
            self.focus(app, false);
            app.property_menu(hit.interact_pointer_pos().unwrap_or(bounds.center()));
        }
    }
}
