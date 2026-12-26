// SPDX-License-Identifier: MPL-2.0
//! Selection-specific controls and keyboard editing.
use super::*;

impl App {
    pub(super) fn delete_selection(&mut self) -> Result<()> {
        if self.canvas.pin_layer == self.e.focus.primary()
            && !self.canvas.pin_layer.is_empty()
            && self.e.focus.keys.is_empty()
        {
            ensure!(!self.canvas.pin.is_empty(), "Select a pin to remove it");
            return self.pose_action("remove");
        }
        if self.active_join().is_some() {
            return self.remove_join();
        }
        self.e.delete()
    }

    pub(super) fn pin_channel(&mut self) {
        let id = self.e.focus.primary().to_owned();
        let channel = format!("{}.{}", id, self.e.focus.channel);
        if !self.tracks.pinned.remove(&channel) {
            self.tracks.pinned.insert(channel);
            self.tracks.expanded.insert(id);
        }
    }

    pub(super) fn choose_feed_camera(&mut self, origin: Pos2) -> Result<()> {
        let items = self
            .e
            .scene()?
            .layers
            .iter()
            .filter(|l| l.kind == "camera")
            .map(|l| Entry::new(Icon::Shot, &l.name, Action::AddFeed(l.id.clone())))
            .collect::<Vec<_>>();
        ensure!(!items.is_empty(), "Add a camera first");
        self.show_menu("Select camera", origin, items);
        Ok(())
    }

    pub(super) fn add_layer(&mut self, kind: kinds::Kind) -> Result<()> {
        self.e.add(kind.id, "", "", "", self.e.focus.time)?;
        if kind == kinds::TEXT {
            self.browser.tab = Tab::Text;
            self.fields.tab = InspectorPage::Text;
            self.fields.focus_text = true;
            self.panels.inspector = true;
        }
        Ok(())
    }

    pub(super) fn toggle_property_key(&mut self) -> Result<()> {
        let id = self.e.focus.primary().to_owned();
        let k = self.e.focus.channel.clone();
        ensure!(!k.is_empty(), "Choose a property first");
        self.e.toggle(&id, &k)?;
        if let Some(layer) = self.e.current() {
            self.tracks.reveal_property(layer, &k);
        }
        Ok(())
    }

    pub(super) fn toggle_crop(&mut self) -> Result<()> {
        let id = self.e.focus.primary().to_owned();
        let layer = self.e.current().context("Choose a layer")?;
        ensure!(
            (layer.canvas() || layer.surface_crop()) && !layer.locked && self.e.focus.selected.len() == 1,
            "Select one unlocked 2D layer, 3D plane or camera"
        );
        if self.canvas.cropping == id {
            self.canvas.cropping.clear();
        } else {
            self.canvas.cropping = id;
            self.canvas.pin.clear();
            self.canvas.pin_layer.clear();
            self.canvas.reframe.clear();
            self.e.focus.workspace = if layer.surface_crop() {
                Workspace::World
            } else {
                Workspace::Canvas
            };
        }
        Ok(())
    }

    pub(super) fn edit_curve(&mut self) -> Result<()> {
        let edit = easing::Curve::new(&self.e)?;
        self.e.focus.playing = false;
        self.dialogs.push(Dialog::Curve(Box::new(edit)));
        Ok(())
    }

    pub(super) fn search_tracks(&mut self) {
        self.panels.maximized = false;
        self.tracks.start_search();
    }

    pub(super) fn edit_caption(&mut self) -> Result<()> {
        let row = self.e.current().context("Select a title")?;
        ensure!(row.kind == "text", "Select a title");
        self.dialogs
            .push(Dialog::Name(Naming::Caption, row.caption().replace('|', "\n")));
        Ok(())
    }

    pub(super) fn rename_selection(&mut self) -> Result<()> {
        let row = self.e.current().context("Select an object")?;
        self.dialogs.push(Dialog::Name(Naming::Layer, row.name.clone()));
        Ok(())
    }

    pub(super) fn select_layer(&mut self, k: String) {
        self.fields.project = None;

        self.e.focus.select(vec![k]);
        self.canvas.forget_hit();
    }

    pub(super) fn inspect_project(&mut self) {
        self.panels.show_inspector();
        self.fields.project = Some((self.e.focus.source.clone(), self.e.focus.primary().to_owned()));
    }
}
