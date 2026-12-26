// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::puppet::{PIN_FIELDS, PIN_LIMIT};

impl App {
    pub(super) fn pose_panel(&mut self, ui: &mut Ui, inner: Rect, l: &Layer) {
        let pins = l.pins();
        let kit = &self.kit;
        let c = kit.colors;
        let p = ui.painter().clone();
        let w = inner.width() + 1.;
        let field = |y, h| area(inner, 0., y, w, h);
        label(&p, field(0., 26.), "Puppet pins", 14., c.teal);
        let Some(first) = pins.first() else {
            for (offset, message, ink) in [
                (32., "Click the artwork to add pins.", c.ink),
                (55., "Pin a point that should stay still.", c.secondary),
                (78., "Add a pin where you want it to bend.", c.secondary),
                (126., "Move the playhead, then drag a pin.", c.ink),
                (149., "That records a new pose.", c.secondary),
            ] {
                if inner.height() >= offset + 22. {
                    label(&p, field(offset, 26.), &ellipsis(&p, message, 13., w), 13., ink);
                }
            }
            if inner.height() > 148. {
                fill(&p, field(115., 1.), c.line);
            }
            return;
        };
        right(
            &p,
            field(0., 26.),
            &format!("{} / {PIN_LIMIT}", pins.len()),
            12.,
            c.secondary,
        );
        let pin = pins.iter().find(|pin| pin.id == self.canvas.pin).unwrap_or(first);
        self.canvas.pin.clone_from(&pin.id);
        let picker = area(inner, 0., 32., w - 37., 29.);
        if kit
            .button(
                ui,
                picker,
                Button::new("pin-name", &ellipsis(&p, &pin.name, 13., picker.width() - 47.))
                    .icon(Icon::Down)
                    .hint("Select a pin")
                    .text_size(metrics::BODY),
            )
            .clicked()
        {
            let choices = pins
                .iter()
                .map(|entry| {
                    Entry::new(
                        if entry.id == pin.id {
                            Icon::Check
                        } else {
                            Icon::Pin
                        },
                        &entry.name,
                        Action::PickPin(entry.id.clone()),
                    )
                    .info("Select", "Select this pin")
                })
                .collect();
            self.show_menu("Puppet pins", picker.left_bottom(), choices);
            return;
        }
        let more = area(inner, w - 32., 32., 32., 29.);
        if kit
            .button(
                ui,
                more,
                Button::icon_only("pin-actions", Icon::More, "Rename, key, reset or remove pin"),
            )
            .clicked()
        {
            self.pose_menu(more.left_bottom());
            return;
        }
        let now = self.e.focus.time;
        let ok = !self.e.focus.playing && !l.locked && (l.start..l.end()).contains(&now);
        for (box_at, icon, text, hint, cmd) in [
            (
                area(inner, 0., 67., w * 0.55 - 3., 27.),
                Icon::Key,
                "Key position",
                "Key both X and Y here",
                "key",
            ),
            (
                area(inner, w * 0.55 + 2., 67., w * 0.45 - 2., 27.),
                Icon::Reset,
                "Reset pose",
                "Return to the original position, rotation and scale",
                "reset",
            ),
        ] {
            if kit
                .button(
                    ui,
                    box_at,
                    Button::new(("pin", cmd), text)
                        .icon(icon)
                        .hint(hint)
                        .enabled(ok)
                        .compact(),
                )
                .clicked()
                && ok
            {
                self.action(Action::Puppet(cmd));
                return;
            }
        }
        let mut y = 101.;
        if pins.len() == 1 && inner.height() - y > 288. {
            label(
                &p,
                field(y, 26.),
                "Add a second pin to create a bend.",
                12.,
                c.secondary,
            );
            y += 30.;
        }
        let area = area(inner, 0., y, w + 14., (inner.height() - y).max(0.));
        let step = if area.height() > 258. { 32. } else { 28. };
        ScrollPanel::new(("pin controls", &l.id, &pin.id), area)
            .gutter(w)
            .gap(0.)
            .show(ui, |ui| {
                for k in PIN_FIELDS
                    .iter()
                    .map(|(k, ..)| pin.key(k))
                    .chain(std::iter::once("puppetMix".to_owned()))
                {
                    let (bounds, _) = ui.allocate_exact_size(vec2(w, step), Sense::hover());
                    if k == "puppetMix" {
                        hline(ui.painter(), bounds, bounds.top() - 2., c.line);
                    }
                    self.reveal_property_row(ui, super::area(bounds, 0., 0., w, step - 4.), l, &k, area);
                }
            });
    }
}
