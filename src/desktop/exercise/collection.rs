// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn scenes(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("make short", check),
        Wait,
        Shot("short"),
        simple(egui::Key::Enter),
        Wait,
        Run("short made", check),
        Shot("short-scene"),
        Run("split placement", check),
        Wait,
        Move(114., 195.),
        Press(114., 195., true),
        Press(114., 195., false),
        Wait,
        Run("placements list", check),
        Shot("placements"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        Run("through link", check),
        Run("new scene", check),
        Wait,
        Shot("frame-shape"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        Shot("new-scene"),
        simple(egui::Key::Escape),
        Wait,
        Run("shape back", check),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("shape created", check),
        Run("show scenes", gallery::check),
        Wait,
        Move(198., 115.),
        Press(198., 115., true),
        Press(198., 115., false),
        Wait,
        Shot("scene-options"),
        simple(egui::Key::Enter),
        Wait,
        Shot("append-form"),
        simple(egui::Key::Enter),
        Wait,
        Run("first link", check),
        Shot("appended"),
        Move(198., 115.),
        Press(198., 115., true),
        Press(198., 115., false),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("second link", check),
        cmd(egui::Key::Z),
        Wait,
        Run("first link", check),
    ]);
}

pub(super) fn packages(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("open package", check),
        Wait,
        Wait,
        Wait,
        Wait,
        Shot("package"),
        Run("package selection", check),
        Move(713., 463.),
        Wait,
        Shot("package-required"),
        Move(131., 436.),
        Wait,
        Text("Scene 03"),
        Wait,
        Shot("package-search"),
        simple(egui::Key::Enter),
        Wait,
        Shot("package-none"),
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Wait,
        Run("package selection", check),
        simple(egui::Key::Escape),
        Wait,
        Run("show scenes", gallery::check),
        Wait,
        Shot("choose-pair"),
        Move(90., 195.),
        ShiftPress(90., 195., true),
        ShiftPress(90., 195., false),
        ShiftMove(91., 244.),
        ShiftPress(91., 244., true),
        ShiftPress(91., 244., false),
        Wait,
        Move(112., 243.),
        Right(112., 243., true),
        Right(112., 243., false),
        Wait,
        Shot("pair-menu"),
        Run("pair menu", check),
        Text("Export package"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Wait,
        Wait,
        Shot("pair-package"),
        Run("pair package", check),
        simple(egui::Key::Escape),
        Wait,
        Move(112., 243.),
        Right(112., 243., true),
        Right(112., 243., false),
        Wait,
        Text("New folder with selection"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("pair-folder-name"),
        simple(egui::Key::Enter),
        Wait,
        Shot("pair-folder"),
        Run("folder pair", check),
        Move(71., 490.),
        Right(71., 490., true),
        Right(71., 490., false),
        Wait,
        Shot("folder-blank"),
        Text("Collapse all"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("folder closed", check),
        Shot("folder-collapsed"),
        Move(83., 196.),
        Right(83., 196., true),
        Right(83., 196., false),
        Wait,
        Shot("folder-actions"),
        Text("Remove folder"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("folder-ask"),
        Move(925., 517.),
        Press(925., 517., true),
        Press(925., 517., false),
        Wait,
        Run("folder empty", check),
    ]);
}

pub(super) fn check(_qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "make short" => {
            // A short starts at the playhead. The preceding crop exercise
            // can leave it at the last tick, with no room for the split.
            app.e.seek(0);
            app.dispatch(Action::MakeShort(app.e.focus.source.clone()))?;
        }
        "short made" => ensure!(
            app.dialogs.is_empty()
                && app.e.scene()?.width == 1080
                && app.e.scene()?.height == 1920
                && app.e.current().is_some_and(|l| l.kind == "scene"),
            "Make a linked vertical short"
        ),
        "split placement" => {
            app.e.seek(45);
            app.dispatch(Action::Split)?;
            app.dispatch(Action::Browse(Tab::Scenes))?;
        }
        "placements list" => {
            ensure!(
                matches!(app.dialogs.last(), Some(Dialog::SourceOptions(_))),
                "Release a Scene row to pick a placement"
            );
        }
        "through link" => ensure!(
            app.e.focus.parents.len() == 1
                && app.e.scene()?.name == "First scene"
                && app.e.focus.time == 45
                && rekala_studio::scope::Scope::current(&app.e)?.first == 45,
            "Open the second trim of a linked Scene"
        ),
        "new scene" => app.dispatch(Action::NewSource(false))?,
        "shape back" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::SceneShape(_))),
            "Esc should return to the shape list"
        ),
        "pair menu" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.title == "2 selected"),
            "Multi-item selection was lost on context click"
        ),
        "pair package" => {
            let Some(Dialog::Package(sheet)) = app.dialogs.last() else {
                bail!("Expected package for both items")
            };
            ensure!(
                sheet
                    .selection_counts()
                    .is_some_and(|(selected, count)| selected == 2 && count >= 2),
                "Missing items or dependencies in package: {:?}",
                sheet.selection_counts()
            );
        }
        "folder pair" | "folder closed" | "folder empty" => {
            let groups = app.e.project.collections("scenes");
            ensure!(
                app.menu.is_none()
                    && app.dialogs.is_empty()
                    && if test == "folder empty" {
                        groups.is_empty()
                    } else {
                        groups.first().is_some_and(|g| {
                            g.members.len() == 2
                                && app.browser.tree.closed.contains(&g.id) == (test == "folder closed")
                        })
                    },
                "Folder menu failed at {test} ({groups:?})"
            );
        }
        "open package" => app.dispatch(Action::ExportPackage(String::new()))?,
        "package selection" => {
            let Some(Dialog::Package(sheet)) = app.dialogs.last() else {
                bail!("Package form missing")
            };
            ensure!(
                sheet.selection_counts() == Some((1, 2)),
                "Need one selected parent and one dependent scene. Found {:?}",
                sheet.selection_counts()
            );
        }
        "first link" | "second link" => {
            let target = if test == "first link" { 1 } else { 2 };
            let sc = app.e.scene()?;
            let rows = sc.layers.iter().filter(|r| r.kind == "scene").count() as i32;
            ensure!(
                app.dialogs.is_empty()
                    && rows == target
                    && sc.sequence_end() == target * 300
                    && app.e.focus.time == (target - 1) * 300,
                "{test} · {rows} linked through {} at {}",
                sc.sequence_end(),
                app.e.focus.time
            );
        }
        "shape created" => ensure!(
            app.dialogs.is_empty() && app.e.scene()?.height == 1920 && app.e.scene()?.width == 1080,
            "New scene should use the chosen 9:16 shape"
        ),

        _ => bail!("Unknown collection step {test}"),
    }
    Ok(())
}
