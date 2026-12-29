// SPDX-License-Identifier: MPL-2.0
//! The modal stack holds drafts. Input goes to its last entry only. Use one
//! Decision per frame and keep parent dialogs intact while a child is active.
use super::*;
mod issues;
mod projects;
mod sources;
use rekala_studio::export::{Progress, Replacement};
mod caption;
pub(super) mod format;
pub(super) mod palette;
pub(super) mod prompt;
pub(super) mod proposal;
pub(super) mod settings;

mod apply;
mod body;
mod frame;
mod home;

enum Decision {
    Stay,
    Close,
    Apply,
    Push(Box<Dialog>),
    Select(Action),
    Continue(Pending),
    DismissError(anyhow::Error),
}

#[derive(Clone)]
pub(super) enum Pending {
    Quit,
    Close,
    Open(PathBuf),
    New,
}
#[derive(Clone)]
pub(super) enum Naming {
    Material(Option<super::inspector::surfaces::Target>),
    Volume,
    FadeLength(bool),
    LibraryNew(&'static str, String, Vec<String>),
    LibraryFolder(&'static str, String),
    LibraryItem(&'static str, String),
    Pin,
    Extract(bool),
    Caption,
    Layer,
    Group,
    Style,
    StyleName(String),
    Source,
}
pub(super) enum Dialog {
    LayerTime(String, String, String, String, Option<String>),
    BeatKeys(String, u64, usize),
    ResetProperty(String, String, String),
    Music(Box<super::properties::MusicForm>),
    SoundPicker(sheet::List<String>),
    Palette(Box<palette::PaletteEdit>),
    RemoveLibrary(&'static str, String, String, bool),
    RemoveFile(String),
    CollectVideos,
    MediaIssues(issues::Sheet),
    ReplaceFile(String, Box<rekala_studio::library::Replacement>),
    RemovePins(String),
    RemoveStyle(String),
    SourceCode(PathBuf, sources::Code),
    Captions(super::output::Subtitles),
    SubtitleEdit(super::subtitles::EditSheet),
    Package(Box<super::packaging::Sheet>),
    Marker(String, String),
    Script(String, &'static str, bool),
    Scripts(super::scripts::Access),
    ReplacePack(String, String),
    Confirm(Pending),
    Recover,
    New(Box<projects::Create>),
    ChooseFile(Box<projects::Picker>),
    First(String, String),
    Source(bool, String, String, [u32; 2]),
    Append(String, String),
    Short(String, String, String, String),
    SceneShape(sheet::List<[u32; 2]>),
    SourceOptions(sheet::List<Action>),
    Fonts(sheet::List<Action>),
    Name(Naming, String),
    Format(format::Format),
    Jump(String, bool),
    Curve(Box<super::easing::Curve>),
    Clip(Box<super::clips::Sheet>),
    Beats(Box<super::timing::BeatEdit>),
    Duration(String),
    Preferences(settings::Settings),
    Media(settings::Playback),
    #[cfg(windows)]
    Updates,
    About(bool),
    ErrorDetails(String, bool),
    Shortcuts(sheet::List<()>),
    Mcp(sheet::List<connect::LinkAction>),
    Review(Box<proposal::Review>),
    Export(Box<super::output::Options>),
    Overwrite(Box<super::output::Options>, Replacement),
    Done(Box<Progress>),
}
impl Dialog {
    pub(super) fn code((name, code): (PathBuf, String)) -> Self {
        Self::SourceCode(name, sources::Code::read(code))
    }
    pub(super) fn choose(files: Vec<PathBuf>) -> Self {
        Self::ChooseFile(Box::new(projects::Picker::new(files)))
    }
    pub(super) fn new_project(parent: PathBuf) -> Self {
        Self::New(Box::new(projects::Create::new(parent)))
    }
    fn title(&self) -> &'static str {
        use Dialog::*;
        match self {
            LayerTime(..) => "Layer timing",
            BeatKeys(..) => "Create Hit keys",
            ResetProperty(..) => "Reset animation",
            Music(..) => "Animate from soundtrack",
            SoundPicker(list) => list.title,
            Fonts(..) => "Font family",
            Palette(_) => "Choose color",
            RemoveLibrary(_, _, _, true) => "Remove folder?",
            RemoveLibrary(_, _, _, false) => "Delete from library?",
            CollectVideos => "Collect linked videos?",
            MediaIssues(..) => "Media issues",
            ReplaceFile(..) => "Use this replacement?",
            RemoveFile(_) => "Remove from library?",
            RemovePins(_) => "Remove all pins?",
            RemoveStyle(_) => "Remove style?",
            SourceCode(..) => "Source code",
            Captions(_) => "Export captions",
            SubtitleEdit(s) => s.title(),
            Package(p) => p.title(),
            Marker(..) => "Review note",
            Scripts(..) => "Python scripts in this project",
            Script(..) => "New script or Rekala Look",
            ReplacePack(..) => "Replace material?",
            Confirm(_) => "Save your changes?",
            Recover => "Restore unsaved edits?",
            New(..) => "New project",
            ChooseFile(_) => "Choose a project",
            Source(true, ..) => "New Set",
            First(..) | Source(false, ..) => "New scene",
            Append(..) => "Append scene",
            SceneShape(..) => "Frame shape",
            SourceOptions(..) => "Open Scene",
            Short(..) => "Make vertical short",
            Name(Naming::Extract(true), _) => "Create Set from selection",
            Name(Naming::Extract(false), _) => "Create Scene from selection",
            Name(Naming::Volume, _) => "Preview volume",
            Name(Naming::FadeLength(true), _) => "Audio transition length",
            Name(Naming::FadeLength(false), _) => "Transition length",
            Name(Naming::LibraryNew(..), _) => "New folder",
            Name(Naming::Material(_), _) => "Create material",
            Name(Naming::Caption, _) => "Edit text",
            Name(Naming::Group, _) => "Group in folder",
            Name(Naming::Style, _) => "Save text style",
            Name(Naming::StyleName(_), _) => "Rename style",
            Name(..) => "Rename",
            Format(spec) => spec.heading(),
            Jump(..) => "Go to time",
            Clip(clip) => clip.title(),
            Curve(_) => "Animation curve",
            Beats(_) => "Beat markers",
            Duration(_) => "Duration",
            Preferences(_) => "Preferences",
            Media(_) => "Media settings",
            #[cfg(windows)]
            Updates => "App updates",
            About(_) => "About Rekala Studio",
            ErrorDetails(..) => "Last error",
            Shortcuts(_) => "Keyboard shortcuts",
            Mcp(_) => "Connect an AI assistant",
            Review(_) => "Review proposed changes",
            Export(o) => {
                if o.image {
                    "Export frame"
                } else {
                    "Export video"
                }
            }
            Overwrite(..) => "Replace file?",
            Done(_) => "Export complete",
        }
    }
}

impl App {
    pub(super) fn dialog(&mut self, ctx: &egui::Context, was_open: bool) {
        let Some(mut draft) = self.dialogs.pop() else {
            return;
        };
        let response = draft
            .modal(self, ctx)
            .show(ctx, |ui| self.dialog_body(ui, &mut draft, was_open))
            .inner;
        let outcome = match response {
            Ok(Decision::DismissError(e)) => {
                self.finish(Err(e));
                return;
            }
            Ok(Decision::Select(a)) => {
                let action = self.dispatch(a);
                self.finish(action);
                return;
            }
            Ok(Decision::Continue(next)) => self.continue_with(next).map(|()| true),
            Ok(Decision::Push(child)) => {
                self.dialogs.push(draft);
                self.dialogs.push(*child);
                return;
            }
            Ok(Decision::Close) => {
                if let Dialog::ReplaceFile(ticket, _) = &draft {
                    let _ = self.connection.session.imports.cancel(ticket);
                }
                Ok(true)
            }
            Ok(Decision::Stay) => self.poll_dialog(&mut draft, ctx),
            Ok(Decision::Apply) => self.submit_dialog(&mut draft, ctx),
            Err(e) => Err(e),
        };
        let mut error = None;
        let close = match outcome {
            Ok(done) => done,
            Err(e) => {
                if let Dialog::Scripts(sheet) = &mut draft {
                    sheet.fail(e.to_string());
                } else {
                    error = Some(e);
                }
                false
            }
        };
        if close {
            if matches!(draft, Dialog::Recover) {
                if self.recovery.has_previous() {
                    self.e.note = "Recovery available in File".to_owned();
                }
                self.ask_scripts();
            }
        } else {
            self.dialogs.push(draft);
        }
        self.finish(error.map_or(Ok(()), Err));
    }

    fn poll_dialog(&mut self, draft: &mut Dialog, ctx: &egui::Context) -> Result<bool> {
        if let Dialog::Music(sheet) = draft
            && sheet.running()
        {
            ctx.request_repaint_after(Duration::from_millis(16));
            let done = sheet.poll(&mut self.e)?;
            if done && let Some(row) = self.e.current() {
                self.tracks.reveal_property(row, &self.e.focus.channel);
            }
            return Ok(done);
        }
        Ok(false)
    }
}
pub(super) fn pretty_path(p: &Path) -> String {
    rekala_studio::project_io::display_path(p)
}
pub(super) fn display_rate(code: i32) -> String {
    if code > 1000 {
        value_str(code as f64 / 1000.)
    } else {
        code.to_string()
    }
}
