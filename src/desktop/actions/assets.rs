// SPDX-License-Identifier: MPL-2.0
//! Asset commands from the library, inspector and drop targets. Keep the same
//! intent when moving an asset between panels. Only here do we resolve the selection.
use super::*;

impl App {
    pub(super) fn asset_action(&mut self, id: &str, action: AssetAction) -> Result<()> {
        use AssetAction::*;
        let doc = &self.e.project;
        let a = doc.asset(id).context("Missing asset")?;
        let root = &self.e.root;

        if matches!(
            action,
            Place | Plane | AtPlayhead | Append | Font | World | Surface | Unity
        ) {
            self.fields.asset = None;
        }
        match action {
            Material => self.assign_material_menu(id, None)?,
            Thumbnail => self.tiles.refresh_thumbnail(&self.e, id),
            Remove => {
                ensure!(doc.uses(id) == 0, "Remove the instances using this asset first");
                self.dialogs.push(Dialog::RemoveFile(id.to_owned()));
            }
            ViewCode => self.dialogs.push(Dialog::code(scripts::read_code(root, a)?)),
            EditCode => {
                let path = scripts::source_path(root, a)?;
                scripts::launch_editor(&mut self.e, &path)?;
            }
            Append | AtPlayhead => {
                self.e
                    .insert_footage(id, (action == AtPlayhead).then_some(self.e.focus.time))?;
            }

            Place if s(a, "kind") == "audio" => {
                self.e.add_sound(id, self.e.focus.time)?;
            }
            Place | Plane => {
                self.e.place_asset(id, self.e.focus.time, action == Plane)?;
            }
            Reload => self.e.reload_asset(id)?,
            Reveal => {
                let file = resolve(root, s(a, "path"))?;
                open_folder(root, Some(&file))?;
            }
            Permissions => {
                self.dialogs
                    .push(Dialog::Scripts(scripts::Access::new(&self.e, id)));
            }

            Font => self.e.apply_font(id)?,
            Unity | Surface | World => {
                let target = if action == World {
                    self.e
                        .scene()?
                        .output()
                        .context("Scene Output missing")?
                        .id
                        .clone()
                } else {
                    self.e.focus.primary().to_owned()
                };
                self.change_material(&target, id, false)?;
            }
        }
        Ok(())
    }
}
