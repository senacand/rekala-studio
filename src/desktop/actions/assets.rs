// SPDX-License-Identifier: MPL-2.0
//! Asset commands from the library, inspector and drop targets. Keep the same
//! intent when moving an asset between panels. Only here do we resolve the selection.
use super::*;
use rekala_studio::media;

impl App {
    pub(in crate::desktop) fn find_missing_media(&mut self) -> Result<()> {
        ensure!(
            !self.connection.session.packages.active(),
            "Wait for the package transfer to finish"
        );
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Find missing media in this folder")
            .pick_folder()
        {
            self.connection.session.imports.find_missing(&self.e, folder)?;
        }
        Ok(())
    }
    pub(in crate::desktop) fn collect_videos(&mut self, id: Option<&str>) -> Result<()> {
        ensure!(
            !self.connection.session.packages.active(),
            "Wait for the package transfer to finish"
        );
        self.connection.session.imports.collect(&self.e, id)?;
        Ok(())
    }
    pub(in crate::desktop) fn asset_action(&mut self, id: &str, action: AssetAction) -> Result<()> {
        use AssetAction::*;
        let doc = &self.e.project;
        let a = doc.asset(id).context("Missing asset")?;
        let root = &self.e.root;
        if matches!(action, Relink | Reload) {
            ensure!(
                !self.connection.session.packages.active(),
                "Wait for the package transfer to finish"
            );
        }

        if matches!(
            action,
            Place | Plane | DropAt(_) | AtPlayhead | Append | Font | World | Surface | Unity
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
            DropAt(at) if s(a, "kind") == "audio" => {
                self.e.add_sound(id, at)?;
            }
            DropAt(at) => {
                self.e.insert_footage(id, Some(at))?;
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
            Relink => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title(format!(
                        "Find or replace {}",
                        media::links::file_label(a)
                            .rsplit(['/', '\\'])
                            .next()
                            .unwrap_or("file")
                    ))
                    .set_file_name(
                        media::links::file_label(a)
                            .rsplit(['/', '\\'])
                            .next()
                            .unwrap_or_default(),
                    )
                    .add_filter("Compatible files", media::replacement_extensions(a))
                    .pick_file()
                {
                    self.connection.session.imports.relink(&self.e, id, path)?;
                }
            }
            Collect => self.collect_videos(Some(id))?,
            Reload
                if s(a, "kind") == "video"
                    || (self.watcher.state(id) == media::MediaState::Changed
                        && !rekala_studio::extensions::scripted(a)) =>
            {
                let path = doc.asset_location(root, a)?;
                self.connection.session.imports.relink(&self.e, id, path)?;
            }
            Reload => self.e.reload_asset(id)?,
            Reveal => {
                let file = doc.asset_location(root, a)?;
                open_folder(file.parent().context("Invalid media folder")?, Some(&file))?;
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
