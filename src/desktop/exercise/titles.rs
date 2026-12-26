// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn captions(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("caption timing", check),
        Wait,
        Shot("caption-timing"),
        simple(egui::Key::Enter),
        Wait,
        Run("caption", check),
        Run("caption styles", check),
        Wait,
        Wait,
        Wait,
        Shot("text-shelf"),
        Move(59., 234.),
        Right(59., 234., true),
        Right(59., 234., false),
        Wait,
        Run("preset choices", check),
        Shot("text-actions"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        Run("new title", check),
        cmd(egui::Key::Z),
        Wait,
        Move(231., 112.),
        Press(231., 112., true),
        Press(231., 112., false),
        Wait,
        cmd(egui::Key::A),
        Text("Show card"),
        simple(egui::Key::Enter),
        Wait,
        Run("my styles", check),
        Wait,
        Shot("my-styles"),
        Move(59., 234.),
        Right(59., 234., true),
        Right(59., 234., false),
        Wait,
        Shot("my-styles-menu"),
        Run("saved choices", check),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        cmd(egui::Key::A),
        Text("Episode"),
        simple(egui::Key::Enter),
        Wait,
        Run("renamed style", check),
        Move(59., 234.),
        Right(59., 234., true),
        Right(59., 234., false),
        Wait,
        simple(egui::Key::End),
        simple(egui::Key::Enter),
        Wait,
        Shot("forget-style"),
        simple(egui::Key::Enter),
        Wait,
        Run("confirm style", check),
        Move(861., 489.),
        Press(861., 489., true),
        Press(861., 489., false),
        Wait,
        Run("forgot style", check),
        Move(163., 112.),
        Press(163., 112., true),
        Press(163., 112., false),
        Wait,
        Run("caption shelf", check),
        Shot("caption-shelf"),
        Move(52., 269.),
        Press(52., 269., true),
        Press(52., 269., false),
        Wait,
        Run("second caption", check),
        Move(234., 181.),
        Press(234., 181., true),
        Press(234., 181., false),
        Wait,
        Shot("caption-actions"),
        simple(egui::Key::Escape),
        Run("shift lines", check),
        Wait,
        Shot("shift-lines"),
        simple(egui::Key::Escape),
        Wait,
        Run("replace lines", check),
        Wait,
        Shot("replace-lines"),
        simple(egui::Key::Escape),
        Wait,
        Run("check cue edits", check),
        simple(egui::Key::N),
        Run("snap", tracks::check),
        simple(egui::Key::N),
        simple(egui::Key::U),
        Run("animated", tracks::check),
        simple(egui::Key::U),
        Run("modified", tracks::check),
        cmd(egui::Key::C),
        Run("seek", check),
        Key(egui::Key::V, shift()),
        Run("paste-time", check),
        cmd(egui::Key::Z),
        Run("export-text", check),
        Wait,
        Shot("captions"),
        simple(egui::Key::Escape),
        simple(egui::Key::F5),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "caption timing" => {
            let path = qa.root.join("demo.lrc");
            std::fs::write(&path, "[00:00.20]First line\n[00:01.00]Second line\n[00:02.00]\n")?;
            app.dispatch(Action::ImportPath(vec![path]))?;
            ensure!(
                app.menu
                    .as_ref()
                    .is_some_and(|m| m.rows.iter().any(|row| row.name == "From playhead")),
                "Caption timing did not open"
            );
            ensure!(
                rekala_studio::captions::list(app.e.scene()?, false).is_empty(),
                "Timing menu inserted content before confirmation"
            );
        }
        "caption" => {
            let sc = app.e.scene()?;
            let cues = rekala_studio::captions::visible(&app.e.project, sc, 0, sc.ticks - 1, true)?;
            ensure!(cues.len() == 2 && cues[0].first == 12, "Bad caption import");
            let list = rekala_studio::captions::list(sc, false);
            app.e
                .focus
                .select(vec![list.first().context("First caption")?.0.clone()]);
        }
        "preset choices" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.rows.len() == 2),
            "Missing add text or apply option"
        ),
        "new title" => ensure!(
            app.e
                .current()
                .is_some_and(|l| l.kind == "text" && l.caption() != "First line"),
            "Add as new text replaced the previous title"
        ),
        "my styles" => {
            ensure!(
                arr(&app.e.project.seq, "textStyles")
                    .iter()
                    .any(|v| s(v, "title") == "Show card"),
                "Style did not save"
            );
            app.dispatch(Action::Category("Saved".into()))?;
        }
        "saved choices" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.rows.len() == 4),
            "Saved styles need rename and remove"
        ),
        "renamed style" => ensure!(
            arr(&app.e.project.seq, "textStyles")
                .iter()
                .any(|v| s(v, "title") == "Episode"),
            "Could not rename the saved style"
        ),
        "confirm style" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::RemoveStyle(_))),
            "Enter alone removed a saved style"
        ),
        "forgot style" => {
            ensure!(
                arr(&app.e.project.seq, "textStyles").is_empty(),
                "Style did not get removed"
            );
            ensure!(
                app.e.current().is_some_and(|l| l.caption() == "First line"),
                "Style removal changed the original layer"
            );
            app.dispatch(Action::Category(String::new()))?;
        }
        "caption styles" => app.dispatch(Action::Subtitle(subtitles::Task::Styles))?,
        "caption shelf" => ensure!(
            app.browser.captions,
            "The Captions button did not open the caption list"
        ),
        "second caption" => ensure!(
            app.e.focus.time == 60 && app.e.current().is_some_and(|l| l.caption() == "Second line"),
            "Clicking a subtitle did not seek"
        ),
        "shift lines" | "replace lines" => {
            let ids = rekala_studio::captions::list(app.e.scene()?, false)
                .into_iter()
                .map(|p| p.0)
                .collect::<Vec<_>>();
            app.dispatch(Action::Subtitle(if test == "shift lines" {
                subtitles::Task::Shift(ids)
            } else {
                subtitles::Task::Replace(ids)
            }))?;
        }
        "check cue edits" => {
            use rekala_studio::captions::{Edit, list};
            let ids = list(app.e.scene()?, false)
                .into_iter()
                .map(|p| p.0)
                .collect::<Vec<_>>();
            let before = app.e.project.clone();
            ensure!(
                app.e.edit_captions(&ids, Edit::Shift(-13)).is_err() && *before == *app.e.project,
                "A failed shift must be atomic"
            );
            app.e.edit_captions(&ids, Edit::Shift(6))?;
            app.e.edit_captions(
                &ids,
                Edit::Replace {
                    find: "line",
                    with: "word",
                },
            )?;
            let changed = list(app.e.scene()?, false);
            ensure!(
                changed.len() == 2 && changed[0].1.first == 18 && changed[1].1.text == "Second word",
                "Caption group edit failed"
            );
            app.dispatch(Action::Undo)?;
            app.dispatch(Action::Undo)?;
            app.e.seek(30);
            let id = app.e.insert_caption()?;
            let l = app.e.scene()?.layer(&id).context("Added caption")?;
            ensure!(
                l.start == 30 && l.end() == 60,
                "New caption should stop at the next one"
            );
            app.dispatch(Action::Undo)?;
            app.e.focus.select(vec![ids[0].clone()]);
            app.e.seek(12);
            app.dispatch(Action::Browse(Tab::Assets))?;
        }
        "seek" => app.e.seek(164),
        "paste-time" => {
            ensure!(
                app.e
                    .current()
                    .is_some_and(|l| l.start == 12 && l.caption() == "First line"),
                "Original time was lost"
            );
            ensure!(
                rekala_studio::captions::list(app.e.scene()?, false).len() == 3,
                "Missing copy"
            );
        }
        "export-text" => app.dispatch(Action::SaveCaptions)?,

        _ => bail!("Unknown titles step {test}"),
    }
    Ok(())
}
