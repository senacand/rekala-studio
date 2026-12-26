// SPDX-License-Identifier: MPL-2.0
//! Asset pickers, presets and project panels.
use super::*;

impl App {
    pub(super) fn add_sound_only(&mut self, asset: String, stream: usize) -> Result<()> {
        ensure!(!self.e.scene()?.is_set, "Add audio to a Scene");
        self.e.edit("Add audio only", |p, f, lib| {
            let row = p.place_sound(
                lib,
                &f.source,
                &asset,
                rekala_studio::clips::AudioPlacement {
                    start: f.time,
                    offset: 0,
                    length: 0,
                    stream,
                },
            )?;
            f.select(vec![row]);
            Ok(())
        })?;
        self.fields.asset = None;
        Ok(())
    }

    pub(super) fn search_media(&mut self) {
        self.panels.maximized = false;
        self.fields.asset = None;
        self.browse_tab(Tab::Assets);
        self.browser.request_search = true;
    }

    pub(super) fn open_collection(&mut self, key: &'static str) {
        self.panels.library = true;
        self.browser.tab = Tab::Effects;
        self.browser.open_collection(key);
    }

    pub(super) fn browse_packs(&mut self) {
        self.panels.library = true;
        self.browser.tab = Tab::Effects;
        self.browser.show_packs();
    }

    pub(super) fn show_music_guide(&mut self, clip: String) -> Result<()> {
        let main = self.e.project.source("main").context("Open a project")?;
        let scene = main.id.clone();
        let tick = main.layer(&clip).context("Missing audio clip")?.start;
        self.open_at(&scene, None)?;
        self.e.seek(tick.max(0));
        self.e.focus.select(vec![clip]);
        self.fields.project = None;
        Ok(())
    }

    pub(super) fn audio_transitions(&mut self) {
        self.browser.tab = Tab::Effects;
        self.panels.library = true;
        self.browser.browse_audio();
    }

    pub(super) fn pick_audio(&mut self) -> Result<()> {
        if let Some(file) = rfd::FileDialog::new()
            .set_title("Import audio")
            .add_filter("Audio", rekala_studio::media::formats::AUDIO)
            .pick_file()
        {
            return self.import_sound(file);
        }
        Ok(())
    }

    pub(super) fn browse_effects(&mut self) {
        self.browser.tab = Tab::Effects;
        self.panels.library = true;
        self.browser.browse_effects();
    }

    pub(super) fn choose_category(&mut self, name: String) {
        self.browser.category = name;
        self.browser.query.clear();
    }

    pub(super) fn browse_tab(&mut self, t: Tab) {
        self.panels.show_library();
        self.browser.browse(t);
    }

    pub(super) fn manage_style(&mut self, code: String, rename: bool) -> Result<()> {
        let style = self.e.project.style(&self.e.lib, &code)?;
        let name = s(style, "title").to_owned();
        self.dialogs.push(if rename {
            Dialog::Name(Naming::StyleName(code), name)
        } else {
            Dialog::RemoveStyle(code)
        });
        Ok(())
    }
}
