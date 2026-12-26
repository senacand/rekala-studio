// SPDX-License-Identifier: MPL-2.0
//! Puppet is a temporary editing tool. Only the pins and their tracks belong to the project.
use super::*;
use rekala_studio::puppet::Pin;

fn focused<'a>(pins: &'a [Pin], channel: &str) -> Option<&'a Pin> {
    let (id, _) = channel.strip_prefix("pin_")?.rsplit_once('_')?;
    pins.iter().find(|p| p.id == id)
}
impl App {
    pub(super) fn posing(&self, l: &Layer) -> bool {
        l.id == self.canvas.pin_layer
            && l.pin_target()
            && !l.locked
            && self.e.focus.selected.len() == 1
            && self.e.focus.primary() == l.id
            && !self.e.focus.workspace.previewing()
            && (self.e.focus.workspace == Workspace::World) == l.world()
            && self.e.live
    }
    pub(super) fn select_pin(&mut self, id: &str) -> Result<()> {
        let l = self
            .e
            .current()
            .filter(|l| self.posing(l))
            .context("Select an artwork layer")?;
        let pin = l
            .pins()
            .into_iter()
            .find(|p| p.id == id)
            .context("Choose an existing pin")?;
        self.canvas.pin = pin.id.clone();
        self.e.focus.channel = pin.key("x");
        self.e.focus.keys.clear();
        Ok(())
    }
    pub(super) fn pose_action(&mut self, what: &str) -> Result<()> {
        let layer = self.e.current().context("Choose a layer")?;
        if what == "toggle" {
            if self.canvas.pin_layer == layer.id {
                self.canvas.pin_layer.clear();
                self.canvas.pin.clear();
                return Ok(());
            }
            ensure!(self.e.live, "Resume live preview to pose artwork");
            ensure!(
                layer.pin_target() && !layer.locked,
                "Choose an unlocked artwork layer"
            );
            let id = layer.id.clone();
            let world = layer.world();
            let pins = layer.pins();
            let focus = focused(&pins, &self.e.focus.channel).or_else(|| pins.first());
            let seek = self.e.focus.time.clamp(
                layer.start.max(0),
                layer
                    .end()
                    .saturating_sub(1)
                    .min(self.e.scene()?.ticks - 1)
                    .max(layer.start.max(0)),
            );
            self.stop_tracking();
            self.canvas.cropping.clear();
            self.canvas.reframe.clear();
            self.canvas.pin_layer = id.clone();
            self.canvas.pin = focus.map_or_else(String::new, |p| p.id.clone());
            self.canvas.mesh = false;
            self.fields.project = None;
            self.fields.asset = None;
            self.e.focus.playing = false;
            self.e.focus.select(vec![id]);
            self.e.focus.workspace = if world {
                Workspace::World
            } else {
                Workspace::Canvas
            };
            self.e.seek(seek);
            if let Some(pin) = focus {
                self.e.focus.channel = pin.key("x");
            }
            return Ok(());
        }
        ensure!(self.posing(layer), "Open Puppet to work with pins");
        let owner = layer.id.clone();
        if what == "clear" {
            self.e.edit("Remove all pins", |p, f, _| {
                p.source_mut(&f.source)?
                    .layer_mut(&owner)?
                    .change_pin("clear", "", "", None, f.time)?;
                f.keys.clear();
                f.channel.clear();
                Ok(())
            })?;
            self.canvas.pin.clear();
            self.canvas.pin_layer.clear();
            return Ok(());
        }
        if what == "confirm_clear" {
            self.dialogs.push(Dialog::RemovePins(owner));
            return Ok(());
        }
        let pins = layer.pins();
        let index = pins
            .iter()
            .position(|p| p.id == self.canvas.pin)
            .context("Select a pin")?;
        let pin = &pins[index];
        if what == "rename" {
            self.dialogs.push(Dialog::Name(Naming::Pin, pin.name.clone()));
            return Ok(());
        }
        let caption = match what {
            "key" => "Key pin position",
            "reset" => "Reset pin pose",
            "remove" => "Remove pin",
            _ => bail!("Unknown pin operation"),
        };
        self.e.edit(caption, |p, f, _| {
            let l = p.source_mut(&f.source)?.layer_mut(&owner)?;
            let point = if what == "remove" {
                None
            } else {
                ensure!(
                    !f.playing && f.time >= l.start && f.time < l.end(),
                    "Pause within this layer to key the pose"
                );
                Some([
                    l.v(&pin.key("x"), f.time, pin.u),
                    l.v(&pin.key("y"), f.time, pin.v),
                ])
            };
            l.change_pin(what, &pin.id, "", point, f.time)?;
            f.keys.clear();
            f.channel = if what == "remove" {
                String::new()
            } else {
                pin.key("x")
            };
            Ok(())
        })?;
        if what == "remove" {
            self.canvas.pin.clear();
            if let Some(next) = pins
                .get(index + 1)
                .or_else(|| index.checked_sub(1).and_then(|i| pins.get(i)))
            {
                self.select_pin(&next.id)?;
            }
        } else {
            self.tracks.expanded.insert(owner);
        }
        Ok(())
    }
    pub(super) fn pose_menu(&mut self, origin: Pos2) {
        let Some(l) = self.e.current().filter(|l| self.posing(l)) else {
            return;
        };
        let pins = l.pins();
        let mut title = "Puppet pins";
        let mut rows = vec![];
        if let Some(pin) = pins.iter().find(|p| p.id == self.canvas.pin) {
            title = &pin.name;
            rows.push(
                Entry::new(Icon::Edit, "Rename pin…", Action::Puppet("rename"))
                    .info("Edit", "Keep all animation"),
            );
            rows.push(
                Entry::new(Icon::Key, "Key position", Action::Puppet("key"))
                    .info("Edit", "Hold this position at the current frame"),
            );
            rows.push(
                Entry::new(Icon::Reset, "Reset pose", Action::Puppet("reset"))
                    .info("Edit", "Key the original position, rotation and scale"),
            );
            rows.push(
                Entry::new(Icon::Trash, "Remove pin", Action::Puppet("remove"))
                    .info("Remove", "Also remove its keyframes"),
            );
            if pins.len() > 1 {
                rows.push(
                    Entry::new(Icon::Trash, "Remove all pins…", Action::Puppet("confirm_clear"))
                        .info("Remove", "Restore the original layer"),
                );
            }
        }
        rows.push(
            Entry::new(Icon::Check, "Done", Action::Puppet("toggle")).info("Tool", "Return to layer editing"),
        );
        self.show_menu(title, origin, rows);
    }
    pub(super) fn pose_toolbar(&mut self, ui: &Ui, r: Rect, l: &Layer) {
        let p = ui.painter();
        let c = self.kit.colors;
        self.kit
            .icon(p, r.left_center() + vec2(22., 0.), Icon::Puppet, 18., c.teal);
        if r.width() > 186. {
            label(p, area(r, 40., 8., 116., 26.), "Puppet pins", 14., c.ink);
        }
        if r.width() > 488. {
            let name = area(r, 161., 8., r.width() - 357., 26.);
            label(
                p,
                name,
                &ellipsis(p, &l.name, 13., name.width()),
                13.,
                c.secondary,
            );
        }
        if r.width() > 294.
            && self
                .kit
                .button(
                    ui,
                    area(r, r.width() - 176., 6., 77., 30.),
                    Button::new("show-mesh", "Mesh")
                        .icon(Icon::Guides)
                        .hint("Trace how the artwork bends")
                        .flat()
                        .selected(self.canvas.mesh),
                )
                .clicked()
        {
            self.canvas.mesh = !self.canvas.mesh;
        }
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 90., 6., 82., 30.),
                Button::new("finish-pose", "Done")
                    .icon(Icon::Check)
                    .hint("Finish posing · Enter")
                    .primary(),
            )
            .clicked()
        {
            self.action(Action::Puppet("toggle"));
        }
    }
}
