// SPDX-License-Identifier: MPL-2.0
//! Labels for compact prompts. Keep copy and dynamic names out of the input logic.
use super::*;

pub(super) struct Labels {
    pub title: String,
    pub detail: String,
    pub caption: &'static str,
    pub ok: &'static str,
}
type Definition = (&'static str, &'static str, &'static str, &'static str);
fn rename(k: &Naming, set: bool) -> Definition {
    match k {
        Naming::Volume => (
            "Preview volume",
            "Set playback volume for all projects. This leaves the exported mix unchanged.",
            "Volume (%)",
            "Apply",
        ),
        Naming::FadeLength(audio) => (
            if *audio {
                "Audio transition length"
            } else {
                "Transition length"
            },
            "Enter seconds or frames (150f).",
            "Duration (s)",
            "Apply",
        ),
        Naming::LibraryNew(..) => (
            "New folder",
            "Organize the selected items in the library.",
            "Name",
            "Create folder",
        ),
        Naming::LibraryFolder(..) => ("Rename folder", "Only the folder name changes.", "Name", "Rename"),
        Naming::LibraryItem(..) => (
            "Rename",
            "This changes the name shown in the library.",
            "Name",
            "Rename",
        ),
        Naming::Material(_) => (
            "Create material",
            "Choose a shader, textures and colors in the Inspector.",
            "Name",
            "Create material",
        ),
        Naming::Source => (
            if set { "Rename Set" } else { "Rename scene" },
            "Placements keep their custom labels.",
            "Name",
            "Rename",
        ),
        Naming::Pin => (
            "Rename pin",
            "Give this pin a name you can find in the timeline.",
            "Name",
            "Rename",
        ),
        Naming::Extract(true) => (
            "Create Set from selection",
            "Move these objects into a shared 3D Set. Changes to the Set appear in every placement.",
            "Name",
            "Create Set",
        ),
        Naming::Extract(false) => (
            "Create Scene from selection",
            "Move the selection into a Scene and keep a linked layer here.",
            "Name",
            "Create scene",
        ),
        Naming::Group => (
            "Group in folder",
            "Folders organize the timeline. Each layer keeps its timing and transform.",
            "Name",
            "Group",
        ),
        Naming::StyleName(_) => (
            "Rename style",
            "Existing text keeps its formatting.",
            "Name",
            "Rename",
        ),
        Naming::Style => (
            "Save text style",
            "Reuse the current formatting on other titles in this project.",
            "Name",
            "Save style",
        ),
        Naming::Layer | Naming::Caption => (
            "Rename object",
            "This instance keeps its keyframes and source.",
            "Name",
            "Rename",
        ),
    }
}

pub(super) fn labels(p: &Painter, d: &Dialog, app: &App) -> Option<Labels> {
    let mut detail = String::new();
    let set = app.e.active().is_some_and(|sc| sc.is_set);
    let (heading, desc, caption, ok) = match d {
        Dialog::LayerTime(..) => (
            "Layer timing",
            "Enter Scene frames at 60 per second. This keeps the keyframes in place. Drag the layer in the timeline to move them with it.",
            "Start",
            "Apply",
        ),
        Dialog::BeatKeys(_, _, count) => {
            detail = format!(
                "Replace Hit and Timing on this effect using all {count} beat markers in the scene? You can edit the new keys individually."
            );
            ("Create Hit keys", "", "", "Create keys")
        }
        Dialog::ResetProperty(..) => (
            "Reset animation?",
            "Restore the default and remove all keys for this property.",
            "",
            "Reset",
        ),
        Dialog::Music(form) => {
            detail = form.description();
            (
                "Animate from soundtrack",
                "",
                "Quiet value",
                if form.running() {
                    "Analyzing…"
                } else if form.count > 0 {
                    "Replace keys"
                } else {
                    "Create keys"
                },
            )
        }
        Dialog::Short(..) => (
            "Make vertical short",
            "A linked 9:16 Scene with sound. Drag to reframe or use Fit to show the entire picture. Enter seconds or frames (120f).",
            "Name",
            "Create short",
        ),
        Dialog::Source(true, ..) => (
            "New Set",
            "Create a shared 3D environment. Each placement loops for as long as its layer lasts.",
            "Name",
            "Create Set",
        ),
        Dialog::Append(..) => (
            "Append scene",
            "Add a linked scene after the last scene or video on this timeline.",
            "Name",
            "Append",
        ),
        Dialog::First(..) => (
            "New scene",
            "Auto starts at 5 seconds and follows the edit. For a fixed length, enter seconds or ticks (120f).",
            "Name",
            "Create scene",
        ),
        Dialog::Source(false, ..) => (
            "New scene",
            "Open a separate timeline. Drag scenes from the library to use them as linked layers.",
            "Name",
            "Create scene",
        ),
        Dialog::Duration(_) => {
            if set {
                (
                    "Set duration",
                    "Enter seconds or frames (150f). This changes the shared timeline. Longer placements repeat it automatically.",
                    "Duration (s)",
                    "Apply",
                )
            } else {
                (
                    "Scene duration",
                    if app.e.focus.parents.is_empty() {
                        "Enter seconds or frames (150f). Fit to content uses the last timed layer or key and keeps review pins and linked trims. Apply sets a fixed length."
                    } else {
                        "This changes the source Scene. Fit to content preserves linked trims and review pins. Enter seconds or frames (150f)."
                    },
                    "Duration (s)",
                    "Apply",
                )
            }
        }
        Dialog::Name(k, _) => rename(k, set),
        Dialog::Marker(..) => (
            "Review note",
            "Connected MCP clients can see this note, its frame, your selection and the pin position.",
            "Note",
            "Apply",
        ),
        Dialog::Jump(..) => (
            "Go to time",
            "Enter a timecode (00:02:10), seconds (2.5s) or a frame number (150f).",
            "Time",
            "Go",
        ),
        Dialog::Overwrite(o, _) => {
            let leaf = o.file.file_name().unwrap_or_default().to_string_lossy();
            let dir = pretty_path(o.file.parent().unwrap_or(Path::new(".")));
            detail = format!(
                "{}\n{}\nThe current file stays in place until export succeeds.",
                ellipsis(p, &leaf, 14., 472.),
                ellipsis(p, &dir, 14., 472.)
            );
            (
                if o.image {
                    "Replace existing image?"
                } else {
                    "Replace existing video?"
                },
                "",
                "",
                "Replace",
            )
        }
        Dialog::RemoveStyle(id) => {
            let name = app
                .e
                .project
                .style(&app.e.lib, id)
                .map_or("this style", |v| s(v, "title"));
            detail = format!("Remove {name} from the saved styles? Existing text keeps its formatting.");
            ("Remove style?", "", "", "Remove")
        }
        Dialog::RemoveLibrary(_, _, name, true) => {
            detail = format!("Remove {name}? Its items and subfolders will move up one level.");
            ("Remove folder?", "", "", "Remove")
        }
        Dialog::RemoveLibrary(area, _, name, false) => {
            let kind = if *area == "sets" { "Set" } else { "scene" };
            detail = format!(
                "Delete the unused {kind} {name} from this project? Its assets will stay in the library."
            );
            ("Delete from library?", "", "", "Delete")
        }
        Dialog::RemovePins(id) => {
            let name = app
                .e
                .current()
                .filter(|l| l.id == *id)
                .map_or("this layer", |l| l.name.as_str());
            detail = format!("Removes the pins and their keyframes from {name}.");
            ("Remove all pins?", "", "", "Remove pins")
        }
        Dialog::CollectVideos => {
            let n = app
                .e
                .project
                .assets
                .iter()
                .filter(|a| media::links::external(a))
                .count();
            let noun = if n == 1 { "video" } else { "videos" };
            detail = format!(
                "Copy {n} linked {noun} into this project and use the copies for every clip. The originals stay in place. Save the project before moving it."
            );
            ("Collect linked videos?", "", "", "Collect")
        }
        Dialog::ReplaceFile(_, review) => {
            let uses = review.uses;
            let noun = if uses == 1 { "clip" } else { "clips" };
            detail = if uses == 0 {
                "The selected file differs from the original. No clips use this asset yet.".into()
            } else {
                format!(
                    "This file differs from the original. Replacing it updates {uses} {noun} and keeps the timing, effects and keyframes."
                )
            };
            ("Use this replacement?", "", "", "Use replacement")
        }
        Dialog::RemoveFile(id) => {
            let name = app.e.project.asset(id).map_or("this asset", |v| s(v, "name"));
            detail = format!("Remove {name} from the library? The file stays on disk.");
            ("Remove from library?", "", "", "Remove")
        }
        Dialog::ReplacePack(code, target) => {
            let item = app
                .e
                .lib
                .entry("packs", code)
                .or_else(|| app.e.project.asset(code))
                .map_or("the default material", |it| s(it, "name"));
            let name = app
                .e
                .active()
                .and_then(|sc| sc.layer(target))
                .map_or("this layer", |l| l.name.as_str());
            detail = format!(
                "Replace the current material on {name} with {item}? This also replaces its material keyframes."
            );
            ("Replace material?", "", "", "Replace")
        }
        Dialog::Confirm(next) => (
            "Save changes?",
            "Save the current project before continuing.",
            "",
            if matches!(next, Pending::Quit | Pending::Close) {
                "Save and close"
            } else {
                "Save and continue"
            },
        ),
        _ => return None,
    };
    let title = if let Dialog::LayerTime(_, name, ..) = d {
        format!("Layer timing    ·    {name}")
    } else if let Dialog::Music(form) = d {
        format!("Animate    ·    {}", form.name)
    } else if let Dialog::ResetProperty(_, _, name) = d {
        format!("Reset {name}?")
    } else if matches!(d, Dialog::Confirm(_)) {
        format!("Save changes to {}?", app.e.project.title)
    } else if matches!(d, Dialog::Marker(..)) {
        format!("Review note  ·  {}", timecode(app.e.focus.time))
    } else {
        heading.into()
    };

    if detail.is_empty() {
        detail = desc.to_owned();
    }
    Some(Labels {
        title,
        detail,
        caption,
        ok,
    })
}
