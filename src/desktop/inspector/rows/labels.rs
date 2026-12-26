// SPDX-License-Identifier: MPL-2.0
//! Label layout, compact axis names and channel selection.
use super::*;
fn spatial_axis(l: &Layer, key: &str) -> Option<(&'static str, usize)> {
    if key.starts_with("pin_") && key.ends_with("_x") {
        return Some(("Position", 0));
    }
    if key.starts_with("pin_") && key.ends_with("_y") {
        return Some(("Position", 1));
    }
    if l.kind == "model"
        && let Some(axis) = rig::axis(key)
    {
        return Some(axis);
    }
    match key {
        "x" | "outX" => Some(("Position", 0)),
        "y" | "outY" => Some(("Position", 1)),
        "z" => Some(("Position", 2)),
        "rx" => Some(("Rotation", 0)),
        "ry" => Some(("Rotation", 1)),
        "rz" => Some(("Rotation", 2)),
        "lowX" | "midX" | "highX" if l.effect() && s(&l.meta, "effectType") == "colorGrade" => {
            Some(("Tint", 0))
        }
        "lowY" | "midY" | "highY" if l.effect() && s(&l.meta, "effectType") == "colorGrade" => {
            Some(("Tint", 1))
        }
        "sizeX" => Some(("Scale", 0)),
        "sizeY" => Some(("Scale", 1)),
        "sizeZ" => Some(("Scale", 2)),
        "aimX" => Some(("Target", 0)),
        "aimY" => Some(("Target", 1)),
        "aimZ" => Some(("Target", 2)),
        _ => None,
    }
}

impl<'a> Row<'a> {
    pub(super) fn show_label(&self, app: &mut App, ui: &mut Ui) -> (Color, &'a str) {
        let (prop, k, l, size, small) = (self.prop, self.key, self.layer, self.size, self.small);
        let c = app.kit.colors;
        let p = ui.painter().clone();
        let p = &p;
        let mut name = self.name;
        let posing = !small && app.posing(l);
        let accent = if posing {
            c.teal
        } else if small {
            c.track_tint(l)
        } else if l.kind == "camera" && app.fields.tab == InspectorPage::Output && k.starts_with("out") {
            c.amber
        } else {
            c.by_layer(l)
        };
        let selected = app.e.focus.primary() == l.id && app.e.focus.channel == k;
        let col = if selected {
            accent
        } else if l.kind == "camera" && k == "enabled" {
            c.ink
        } else {
            c.secondary
        };
        let txt = if (posing && k.starts_with("pin_")) || (!small && k.starts_with("mat_")) {
            prop.label
                .rsplit_once(" · ")
                .map_or(&prop.label[..], |(_, role)| role)
        } else if prop.label.is_empty() {
            k
        } else if prop.label == "Background opacity" && name.width() < 134. {
            "BG opacity"
        } else {
            &prop.label
        };

        if !small
            && name.width() >= 78.
            && k != "backR"
            && app.e.focus.selected.len() < 2
            && let Some(keys) = swatch_keys(l, k)
        {
            let chip = rect(name.right() - 25., name.center().y - 7., 19., 14.);
            let title = txt
                .strip_suffix(" red")
                .or_else(|| txt.strip_suffix(" R"))
                .unwrap_or(txt);
            app.color_button(
                ui,
                chip,
                l,
                keys.each_ref().map(String::as_str),
                if title == "Red" { "Layer" } else { title },
            );
            name.max.x = chip.left() - 4.;
        }
        if small
            && l.kind == "model"
            && let Some((caption, axis)) = rig::axis(k)
        {
            let letter = match axis {
                0 => "X",
                1 => "Y",
                _ => "Z",
            };
            let cap = if name.width() > 68. {
                caption
            } else if caption == "Rotation" {
                "Rot."
            } else if caption == "Position" {
                "Pos."
            } else {
                caption
            };
            label(p, name, &format!("{cap} {letter}"), size, col);
        } else if !small
            && (posing || !k.starts_with("pin_"))
            && let Some((caption, axis)) = spatial_axis(l, k)
        {
            let caption = if name.width() >= 76. {
                caption
            } else if caption == "Rotation" {
                "Rot."
            } else {
                "Pos."
            };
            if name.width() > 40. {
                label(p, name, caption, size, col);
            }
            let (letter, tint) = match axis {
                0 => ("X", c.red),
                1 => ("Y", c.green),
                _ => ("Z", c.blue),
            };
            center(
                p,
                area(name, name.width() - 23., 0., 19., name.height()),
                letter,
                size,
                tint,
            );
        } else {
            label(p, name, &ellipsis(p, txt, size, name.width()), size, col);
        }
        let help = s(&prop.meta, "help");
        let hint = if help.is_empty() {
            format!("{txt}   ·   {k}")
        } else {
            format!("{txt}\n{help}")
        };
        let label_hit = click(ui, name, ("channel", self.id())).on_hover_text(hint);
        if label_hit.clicked() || label_hit.secondary_clicked() {
            self.focus(app, small);
            if label_hit.secondary_clicked() {
                app.property_menu(label_hit.interact_pointer_pos().unwrap_or(name.center()));
            }
        }

        (accent, txt)
    }
}
