// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn dialogs(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("dialog MCP", check),
        Wait,
        Shot("mcp"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Preferences", check),
        Wait,
        Shot("prefs"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Export", check),
        Wait,
        Shot("output"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Format", check),
        Wait,
        Shot("format"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog About", check),
        Wait,
        Shot("about"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Keys", check),
        Wait,
        Shot("shortcuts"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog clean", check),
    ]);
}

pub(super) fn workspace(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Shot("workspace"),
        Move(1157., 583.),
        Press(1157., 583., true),
        Press(1157., 583., false),
        Wait,
        Shot("quality"),
        Text("preview storage"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("quality-storage"),
        Run("quality entries", check),
        simple(egui::Key::Escape),
        Wait,
        simple(egui::Key::Escape),
        Wait,
        Move(1187., 620.),
        Press(1187., 620., true),
        Press(1187., 620., false),
        Wait,
        Shot("range-tools"),
        Run("range tools", check),
        simple(egui::Key::Escape),
        Wait,
        Move(750., 26.),
        Press(750., 26., true),
        Press(750., 26., false),
        Wait,
        Shot("project"),
        Run("panel project", check),
        Move(1381., 168.),
        Press(1381., 168., true),
        Press(1381., 168., false),
        Wait,
        Run("panel format", check),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Export", check),
        Wait,
        Shot("export"),
        Move(680., 493.),
        Press(680., 493., true),
        Press(680., 493., false),
        Wait,
        Shot("resolution"),
        Run("child open", delivery::check),
        simple(egui::Key::Escape),
        Wait,
        Run("export open", delivery::check),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Format", check),
        Wait,
        Shot("format"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Preferences", check),
        Wait,
        Shot("prefs"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog Media", check),
        Wait,
        Shot("media-settings"),
        Move(851., 370.),
        Press(851., 370., true),
        Press(851., 370., false),
        Wait,
        Shot("media-draft"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog clean", check),
        Run("dialog About", check),
        Wait,
        Shot("about"),
        simple(egui::Key::Escape),
        Wait,
    ]);
    #[cfg(windows)]
    q.extend([
        Run("update panel", check),
        Wait,
        Shot("updates"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog clean", check),
    ]);
    q.extend([
        Run("dialog MCP", check),
        Wait,
        Shot("mcp"),
        simple(egui::Key::Escape),
        Wait,
        Run("dialog clean", check),
    ]);
}

pub(super) fn notes(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("note form", check),
        Wait,
        Shot("note"),
        simple(egui::Key::Escape),
        Wait,
        Key(egui::Key::P, shift()),
        Wait,
        Text("find media"),
        simple(egui::Key::Enter),
        Wait,
        Text("song"),
        Wait,
        Run("media search", check),
        Shot("media-search"),
        Run("restore sheet", check),
        Wait,
        Shot("restore"),
        simple(egui::Key::Escape),
        Wait,
    ]);
}

pub(super) fn check(_qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "dialog MCP" => app.dispatch(Action::Connect)?,
        "duration form" => app.dispatch(Action::Duration)?,
        "note form" => app.dialogs.push(Dialog::Marker(
            String::new(),
            "Check the text at the end".to_owned(),
        )),
        "media search" => ensure!(
            app.browser.tab == Tab::Assets && app.browser.query == "song",
            "Media search did not take focus"
        ),
        "quality entries" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.title == "Preview storage"),
            "Preview storage menu missing"
        ),
        "range tools" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.title == "Playback range"),
            "Missing range tools"
        ),
        "pinned now" => ensure!(
            app.dialogs.is_empty() && app.e.active_mark().is_some() && app.e.has_review_pins(),
            "M must immediately pin the playhead"
        ),
        "pin resolved" => ensure!(
            !app.e.has_review_pins() && app.menu.is_none(),
            "Resolve did not remove the review pin"
        ),
        "restore sheet" => app.dialogs.push(Dialog::Recover),
        "panel project" => ensure!(
            app.fields.project.is_some(),
            "Title did not open the project panel"
        ),
        "panel format" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Format(_))),
            "Project panel did not open format"
        ),
        "dialog Preferences" => app.dispatch(Action::Prefs)?,
        "dialog Media" => app.dispatch(Action::MediaSettings)?,
        "dialog Export" => app.dispatch(Action::Export)?,
        "dialog Format" => app.dispatch(Action::Settings)?,
        "dialog About" => app.dispatch(Action::About)?,
        // Layout exercises are isolated. Do not request an online update.
        #[cfg(windows)]
        "update panel" => app.dialogs.push(Dialog::Updates),
        "dialog Keys" => app.dispatch(Action::Help)?,
        "dialog clean" => ensure!(
            app.dialogs.is_empty() && !app.e.dirty(),
            "Closing app dialogs must preserve the saved project"
        ),

        _ => bail!("Unknown settings step {test}"),
    }
    Ok(())
}
