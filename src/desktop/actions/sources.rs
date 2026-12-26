// SPDX-License-Identifier: MPL-2.0
//! Open a source directly or in context. Keep view resets in one place.
use super::*;

impl App {
    pub(super) fn open_at(&mut self, source: &str, layer: Option<&str>) -> Result<()> {
        self.e.open_source(source, layer)?;
        self.entered_source();
        Ok(())
    }

    fn entered_source(&mut self) {
        self.tracks.reset();
        self.canvas.home();
        self.fields.tab = InspectorPage::General;
    }
    pub(super) fn ask_extract(&mut self, set: bool) {
        self.dialogs.push(Dialog::Name(
            Naming::Extract(set),
            if set { "New Set" } else { "New Scene" }.into(),
        ))
    }

    pub(super) fn rename_layer_group(&mut self, id: String) -> Result<()> {
        let name = self
            .e
            .scene()?
            .folders
            .iter()
            .find(|g| g.id == id)
            .context("Missing folder")?
            .name
            .clone();
        self.dialogs
            .push(Dialog::Name(Naming::LibraryFolder("layers", id), name));
        Ok(())
    }

    pub(super) fn move_to_group(&mut self, id: String) -> Result<()> {
        self.e.edit("Move to folder", |p, f, _| {
            p.source_mut(&f.source)?.stack_with(&f.selected, &id)?;
            Ok(())
        })?;
        self.browser.layers.open(&id);
        self.tracks.expanded.insert(id);
        Ok(())
    }

    pub(super) fn new_set_dialog(&mut self) {
        self.dialogs.push(Dialog::Source(
            true,
            format!(
                "Set {}",
                self.e.project.sources.iter().filter(|s| s.is_set).count() + 1
            ),
            "4".into(),
            [0, 0],
        ))
    }

    pub(super) fn append_scene_dialog(&mut self) {
        self.dialogs.push(Dialog::Append(
            format!(
                "Scene {:02}",
                self.e.project.sources.iter().filter(|s| !s.is_set).count() + 1
            ),
            "5".into(),
        ))
    }

    pub(super) fn new_scene_dialog(&mut self) {
        self.dialogs
            .push(Dialog::SceneShape(dialogs::format::creation_options(
                &self.e.project,
            )))
    }

    pub(super) fn browse_source(&mut self, sid: String) -> Result<()> {
        if let Some(list) = dialogs::prompt::placements(&self.e, &sid) {
            self.dialogs.push(Dialog::SourceOptions(list));
        } else {
            self.open_at(&sid, None)?;
        }
        Ok(())
    }

    pub(super) fn ask_short(&mut self, sid: String) -> Result<()> {
        let sc = self.e.project.source(&sid).context("Select a Scene")?;
        ensure!(!sc.is_set, "Choose a Scene for the linked short");
        let first = if sc.id == self.e.focus.source {
            self.e.focus.time.clamp(0, sc.ticks - 1)
        } else {
            0
        };
        let name = format!("{} · Short", sc.name.chars().take(51).collect::<String>());
        self.dialogs.push(Dialog::Short(
            sid,
            name,
            dialogs::prompt::seconds(first),
            dialogs::prompt::seconds((sc.ticks - first).min(1800)),
        ));
        Ok(())
    }

    pub(super) fn open_placement(&mut self, path: String) -> Result<()> {
        rekala_studio::scope::Scope::resolve(&self.e.project, &path)?.enter(&mut self.e)?;
        self.entered_source();
        Ok(())
    }

    pub(super) fn place_source(&mut self, sid: String) -> Result<()> {
        let kind = if self.e.project.source(&sid).is_some_and(|s| s.is_set) {
            "set"
        } else {
            "scene"
        };
        self.e.add(kind, "", "", &sid, self.e.focus.time)?;
        Ok(())
    }

    pub(super) fn open_child(&mut self, parent: String, l: String) -> Result<()> {
        let source = self
            .e
            .project
            .source(&parent)
            .context("Missing parent")?
            .layer(&l)
            .context("Missing placement")?
            .source
            .clone();
        self.open_at(&parent, None)?;
        self.open_at(&source, Some(&l))?;
        Ok(())
    }

    pub(super) fn enter_selection(&mut self) -> Result<()> {
        let row = self.e.current().context("Select a Scene or Set")?;
        if row.kind == "text" {
            return self.edit_caption();
        }
        let source = row.source.clone();
        let id = row.id.clone();
        self.open_at(&source, Some(&id))?;
        Ok(())
    }

    pub(super) fn parent_source(&mut self) -> Result<()> {
        self.e.back()?;
        self.entered_source();
        Ok(())
    }
}
