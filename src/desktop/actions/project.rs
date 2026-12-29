// SPDX-License-Identifier: MPL-2.0
//! Project lifecycle, file pickers, imports and export requests.
use super::*;
use rekala_studio::media::formats;

impl App {
    pub(in crate::desktop) fn opened_document(&mut self) {
        self.watcher.opened();
        self.shaders = Default::default();
        let res = self.prepare_looks(false);
        self.finish(res);
        self.sound.clear_media();
        self.tiles.invalidate_media();
        self.recovery = Default::default();
        #[cfg(debug_assertions)]
        let exercise = self.exercise.is_some();
        #[cfg(not(debug_assertions))]
        let exercise = false;
        if !self.isolated || exercise {
            match rekala_studio::recovery::Recovery::attach(&self.e) {
                Ok(journal) => self.recovery = journal,
                Err(error) => self.notify(&format!("Recovery unavailable · {error:#}"), true),
            }
            if self.recovery.has_previous() {
                self.dialogs.push(Dialog::Recover);
                return;
            }
        }
        self.ask_scripts();
    }

    pub(in crate::desktop) fn pending(&mut self, next: Pending) -> Result<()> {
        self.e.focus.playing = false;
        if self.e.dirty() {
            self.dialogs.push(Dialog::Confirm(next));
            return Ok(());
        }
        self.continue_with(next)
    }
    pub(in crate::desktop) fn continue_with(&mut self, next: Pending) -> Result<()> {
        match next {
            Pending::Quit => {
                self.recovery.discard()?;
                self.quit = true;
            }
            Pending::Close => {
                self.recovery.discard()?;
                self.e.close();
                self.switched()
            }
            Pending::Open(path) => {
                let options = if path.is_dir() {
                    rekala_studio::project_io::project_choices(&path)?
                } else {
                    Vec::new()
                };
                if options.len() > 1 {
                    self.dialogs.push(Dialog::choose(options));
                    return Ok(());
                }
                self.e.open_guarded(&path, || self.recovery.discard())?;
                self.switched();
            }
            Pending::New => self
                .dialogs
                .push(Dialog::new_project(self.prefs.projects.clone())),
        }
        Ok(())
    }
    pub(in crate::desktop) fn switched(&mut self) {
        self.alert = None;
        self.tracking = Default::default();
        self.transport.reset();
        self.connection = connect::Connection::default();
        self.opened_document();
        self.job.forget_frame();
        let navigation = self.tracks.navigation();
        let snap = self.tracks.snap;
        self.tracks = Default::default();
        self.tracks.set_navigation(navigation);
        self.tracks.snap = snap;
        self.browser = Default::default();
        self.fields = Default::default();
        self.canvas = Default::default();
        self.preview.canvas_plane = false;
        self.panels.maximized = false;
        self.preview.reset();
        if let Some(s) = self.shot.as_mut() {
            s.reset();
        }
        if let Some(file) = &self.e.file {
            self.prefs.recent.retain(|p| p != file);
            self.prefs.recent.insert(0, file.clone());
            self.prefs.recent.truncate(10);
        }
    }

    pub(super) fn choose_project(&mut self) -> Result<()> {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Open Rekala Studio project folder")
            .set_directory(&self.prefs.projects)
            .pick_folder()
        {
            self.pending(Pending::Open(path))?
        }
        Ok(())
    }

    pub(super) fn save_project(&mut self) -> Result<()> {
        self.e.save()?;
        self.recovery.discard()?;
        Ok(())
    }

    pub(super) fn pick_font(&mut self) -> Result<()> {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Fonts", &formats::font_picker_extensions())
            .add_filter("All files", &["*"])
            .set_title("Import font")
            .pick_file()
        {
            ensure!(formats::is_font_input(&path), "Select a font file");
            let root = self.e.root.clone();
            self.e.edit("Import font", |p, f, _| {
                let file = p.import_asset(&path, &root)?;
                let asset = p.asset(&file).context("Could not open this font")?.clone();
                p.source_mut(&f.source)?
                    .layer_mut(f.primary())?
                    .set_face(Some(&asset), "")
            })?;
        }
        Ok(())
    }

    pub(super) fn choose_media(&mut self) -> Result<()> {
        if let Some(paths) = rfd::FileDialog::new().set_title("Import media").pick_files() {
            return self.import_files(paths);
        }
        Ok(())
    }

    pub(super) fn pick_package(&mut self) -> Result<()> {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Rekala Studio package", &[formats::PACKAGE.preferred])
            .add_filter("All files", &["*"])
            .pick_file()
        {
            ensure!(formats::PACKAGE.matches(&path), "Select a Rekala Studio package");
            self.show_package(Some(path), "")?;
        }
        Ok(())
    }

    pub(super) fn pick_composition(&mut self) -> Result<()> {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Import scenes")
            .add_filter("Rekala Studio scene", &[formats::SCENE.preferred])
            .add_filter("All files", &["*"])
            .pick_file()
        {
            ensure!(formats::SCENE.matches(&path), "Select a Rekala Studio scene");
            self.import_recipe(&path)?;
        }
        Ok(())
    }

    pub(super) fn ask_save_captions(&mut self) -> Result<()> {
        ensure!(!self.e.scene()?.is_set, "Choose a Scene to export captions");
        self.dialogs.push(Dialog::Captions(Default::default()));
        Ok(())
    }

    pub(in crate::desktop) fn import_files(&mut self, paths: Vec<PathBuf>) -> Result<()> {
        if let [path] = paths.as_slice()
            && let Some(ext) = path.extension().and_then(|ext| ext.to_str())
        {
            match ext.to_ascii_lowercase().as_str() {
                ext if formats::SCENE.accepts(ext) => return self.import_recipe(path),
                "srt" | "vtt" | "lrc" => return self.add_captions(path),
                _ => {}
            }
        }
        if paths.iter().any(|p| formats::PACKAGE.matches(p)) {
            ensure!(paths.len() == 1, "Import one package at a time");
            return self.show_package(paths.into_iter().next(), "");
        }
        ensure!(
            !self.connection.session.packages.active(),
            "Wait for the package transfer to finish"
        );
        self.connection.session.imports.start(&self.e, paths)?;
        self.panels.library = true;
        Ok(())
    }

    pub(super) fn open_manual(&mut self) -> Result<()> {
        let path = resources::folder("Guide").join("index.html");
        ensure!(
            path.is_file(),
            "The offline manual is missing. Reinstall Rekala Studio to restore it."
        );
        open_folder(&path, None)?;
        Ok(())
    }

    pub(super) fn start_export(&mut self, image: bool) -> Result<()> {
        ensure!(!self.at_overview(), "Add a scene or a clip before exporting");
        ensure!(
            !self.shaders.busy(),
            "Rekala Looks are still loading. Wait until the preview is ready."
        );
        self.export_dialog(image)?;
        Ok(())
    }

    pub(super) fn reveal_asset(&mut self) -> Result<()> {
        let row = self.e.current().context("Select a file")?;
        let asset = self.e.project.asset(&row.asset).context("Choose a media layer")?;
        let file = self.e.project.asset_location(&self.e.root, asset)?;
        open_folder(file.parent().context("Invalid media folder")?, Some(&file))?;
        Ok(())
    }

    pub(super) fn open_example(&mut self) -> Result<()> {
        self.import_recipe(&resources::folder("Guide").join("Daybreak.rekalascene"))?;
        self.notify(
            &format!(
                "Daybreak · Press {} to play. {} removes the example.",
                keyboard::key(&Action::Play),
                keyboard::key(&Action::Undo)
            ),
            false,
        );
        Ok(())
    }

    pub(super) fn show_last_error(&mut self) -> Result<()> {
        let message = self.last_error.clone().context("No errors in this session")?;
        self.dialogs.push(Dialog::ErrorDetails(message, false));
        Ok(())
    }

    pub(super) fn connection_settings(&mut self) -> Result<()> {
        ensure!(self.e.is_open(), "Open a project first");
        self.dialogs.push(Dialog::Mcp(self.link_menu()));
        Ok(())
    }

    pub(super) fn format_dialog(&mut self, local: bool) -> Result<()> {
        let p = &self.e.project;
        let scene = self.e.scene()?;
        let [w, h] = if local {
            scene.dimensions(p)
        } else {
            [p.width, p.height]
        };
        self.dialogs
            .push(Dialog::Format(dialogs::format::Format::new(local, [w, h], p)));
        Ok(())
    }
}
pub(in crate::desktop) fn open_folder(folder: &Path, select: Option<&Path>) -> Result<()> {
    let mut cmd = if cfg!(target_os = "windows") {
        std::process::Command::new("explorer.exe")
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else {
        std::process::Command::new("xdg-open")
    };
    if cfg!(target_os = "windows")
        && let Some(file) = select
    {
        cmd.arg("/select,").arg(file);
    } else {
        cmd.arg(folder);
    }
    let child = cmd.spawn()?;
    std::thread::spawn(move || {
        let mut proc = child;
        let _ = proc.wait();
    });
    Ok(())
}
