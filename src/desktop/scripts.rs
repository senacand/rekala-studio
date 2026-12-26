// SPDX-License-Identifier: MPL-2.0
use super::*;
mod review;
use mv_studio_2::extensions::scripted;
pub(super) use review::Access;
use serde_json::Value;

impl App {
    pub(super) fn ask_scripts(&mut self) {
        if self.launch.test_session {
            return;
        }
        if self
            .e
            .project
            .assets
            .iter()
            .any(|a| scripted(a) && !self.e.project.grants.allowed(&self.e.root, a))
        {
            self.dialogs.push(Dialog::Scripts(Access::new(&self.e, "")));
        }
    }
    pub(super) fn imports(&mut self, ctx: &egui::Context) {
        let import = &mut self.connection.session.imports;
        if import.active() {
            ctx.request_repaint_after(Duration::from_millis(50));
            if !import.poll(&mut self.e) {
                return;
            }
        } else if self.browser.place_sound.is_none() && self.browser.first_drop.is_none() {
            return;
        }
        let first = self.browser.first_drop.take().is_some_and(|(ticket, scene)| {
            ticket == import.ticket && import.state == "done" && self.e.focus.source == scene
        });
        let sound = self
            .browser
            .place_sound
            .take()
            .filter(|(ticket, _, _)| *ticket == import.ticket && import.state == "done");
        if let Some((_, scene, time)) = sound
            && let Some(id) = import.ids.first().cloned()
            && self.e.focus.source == scene
        {
            self.browser.selected = id.clone();
            let result = self.e.add_sound(&id, time);
            self.finish(result.map(|_| ()));
            return;
        }
        if !import.failure.is_empty() {
            let msg = import.failure.clone();
            self.notify(&msg, true);
            return;
        }
        let place = first.then(|| import.ids.clone());
        let n = import.ids.len();
        if let Some(id) = import.ids.last() {
            self.browser.selected = id.clone();
            let script = self.e.project.asset(id).is_some_and(|a| s(a, "kind") == "script");
            self.browser.tab = if script { Tab::Scripts } else { Tab::Assets };
        }
        self.browser.query.clear();
        if let Some(ids) = place
            && self.at_overview()
        {
            let mut at = 0;
            for id in ids {
                let Some(item) = self.e.project.asset(&id) else {
                    continue;
                };
                let result = match s(item, "kind") {
                    "audio" => self.e.add_sound(&id, 0),
                    "video" => self.e.insert_footage(&id, Some(at)),
                    "image" | "model" => self.e.place_asset(&id, 0, false),
                    _ => continue,
                };
                match result {
                    Ok(key) => {
                        if let Some(l) = self.e.active().and_then(|sc| sc.layer(&key))
                            && l.kind == "video"
                        {
                            at = l.end();
                        }
                        self.fields.asset = None;
                    }
                    Err(err) => {
                        self.notify(&format!("{err:#}"), true);
                        return;
                    }
                }
            }
            self.e.seek(0);
        }
        self.notify(
            &format!("Imported {n} file{}", if n == 1 { "" } else { "s" }),
            false,
        );
    }
    pub(super) fn update_permissions(&mut self, sheet: &Access) -> Result<()> {
        sheet.apply(&self.e)?;
        self.job.forget_frame();
        self.e.epoch = self.e.epoch.wrapping_add(1);
        self.preview.reset();
        if let Some(p) = self.shot.as_mut() {
            p.reset();
        }
        Ok(())
    }
}
pub(in crate::desktop) fn has_source(asset: &Value) -> bool {
    let ext = Path::new(s(asset, "path"))
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("");
    s(asset, "kind") == "script" && (ext.eq_ignore_ascii_case("py") || ext.eq_ignore_ascii_case("mvlook"))
}

pub(super) fn source_path(root: &Path, asset: &Value) -> Result<PathBuf> {
    ensure!(has_source(asset), "Select a project script or MV Look");
    let path = resolve(root, s(asset, "path"))?;
    ensure!(
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("py") || ext.eq_ignore_ascii_case("mvlook")),
        "Choose a Python or MV Look source file"
    );
    Ok(path)
}

pub(in crate::desktop) fn launch_editor(e: &mut Editor, file: &Path) -> Result<()> {
    let file = file.canonicalize()?;
    ensure!(
        file.is_file()
            && file.starts_with(e.root.canonicalize()?)
            && file
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("py") || ext.eq_ignore_ascii_case("mvlook")),
        "This source file is no longer part of the project"
    );
    // Never hand a project script to the OS file association. It may run Python.
    let (exe, label) =
        editor_install().context("No text editor found. Copy the path and open it in your editor.")?;
    let base = exe.parent().context("No installation directory")?;
    let mut child = std::process::Command::new(&exe)
        .current_dir(base)
        .arg(mv_studio_2::project_io::display_path(&file))
        .spawn()
        .with_context(|| format!("Could not open {label}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    e.focus.playing = false;
    e.note = format!("Opened in {label} · Save your changes, then reload the asset");
    Ok(())
}
#[cfg(windows)]
fn editor_install() -> Option<(PathBuf, &'static str)> {
    [
        ("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe", "VS Code"),
        ("ProgramFiles", r"Microsoft VS Code\Code.exe", "VS Code"),
        ("ProgramFiles(x86)", r"Microsoft VS Code\Code.exe", "VS Code"),
        ("SystemRoot", r"System32\notepad.exe", "Notepad"),
    ]
    .into_iter()
    .filter_map(|(root, name, label)| Some((PathBuf::from(std::env::var_os(root)?).join(name), label)))
    .find(|(exe, _)| exe.is_absolute() && exe.is_file())
}
#[cfg(not(windows))]
fn editor_install() -> Option<(PathBuf, &'static str)> {
    [
        (
            "/Applications/Visual Studio Code.app/Contents/MacOS/Electron",
            "VS Code",
        ),
        (
            "/System/Applications/TextEdit.app/Contents/MacOS/TextEdit",
            "TextEdit",
        ),
        ("/usr/bin/code", "VS Code"),
        ("/usr/bin/gnome-text-editor", "Text Editor"),
        ("/usr/bin/kate", "Kate"),
    ]
    .into_iter()
    .map(|(path, label)| (PathBuf::from(path), label))
    .find(|(exe, _)| exe.is_file())
}
pub(super) fn read_code(root: &Path, a: &Value) -> Result<(PathBuf, String)> {
    use std::io::Read;
    let file = source_path(root, a)?;
    let mut text = String::new();
    let handle = std::fs::File::open(&file)?;
    ensure!(handle.metadata()?.is_file(), "Choose a source file");
    handle
        .take(2_097_153)
        .read_to_string(&mut text)
        .context("Open a UTF-8 source file")?;
    ensure!(
        text.len() <= 2_097_152,
        "This file is over 2 MB. Choose Show file to open it in your own editor."
    );
    Ok((file, text))
}
