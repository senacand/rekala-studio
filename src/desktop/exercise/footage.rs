// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::clips::Command;
use rekala_studio::audio;
use rekala_studio::clips::streams;

pub(super) fn edit(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("import", check),
        Wait,
        Shot("import"),
        Move(1330., 145.),
        Press(1330., 145., true),
        Press(1330., 145., false),
        Wait,
        Run("open video speed", check),
        Shot("video-speed"),
        Text("Playback controls"),
        simple(egui::Key::Enter),
        Wait,
        Run("open playback section", check),
        Shot("video-options"),
        Move(1242., 178.),
        Press(1242., 178., true),
        Press(1242., 178., false),
        Wait,
        Run("return to picture", check),
        Move(1230., 145.),
        Press(1230., 145., true),
        Press(1230., 145., false),
        Wait,
        Run("timing header", check),
        simple(egui::Key::Escape),
        Wait,
        Move(1361., 503.),
        Press(1361., 503., true),
        Press(1361., 503., false),
        Wait,
        Run("solo in header", check),
        cmd(egui::Key::Z),
        Wait,
        Run("picture restored", check),
        Move(1407., 145.),
        Press(1407., 145., true),
        Press(1407., 145., false),
        Wait,
        Run("split in header", check),
        cmd(egui::Key::Z),
        Wait,
        Run("picture restored", check),
        Run("assets tab", check),
        Wait,
        Move(101., 196.),
        Right(101., 196., true),
        Right(101., 196., false),
        Wait,
        Shot("asset-context"),
        Text("Add audio only"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        Run("audio from file", check),
        Shot("audio-only"),
        cmd(egui::Key::Z),
        Wait,
        Run("original video", check),
        Move(107., 213.),
        Press(107., 213., true),
        Press(107., 213., false),
        Wait,
        Shot("asset-details"),
        Run("asset selected", check),
        Move(1228., 217.),
        Press(1228., 217., true),
        Press(1228., 217., false),
        Wait,
        Run("video appended", check),
        Shot("appended"),
        cmd(egui::Key::Z),
        Wait,
        Run("append undone", check),
        Move(107., 193.),
        Press(107., 193., true),
        Press(107., 193., false),
        Wait,
        Run("asset selected", check),
        Move(1354., 217.),
        Press(1354., 217., true),
        Press(1354., 217., false),
        Wait,
        Run("video inserted", check),
        cmd(egui::Key::Z),
        Wait,
        Run("append undone", check),
        // Drop five pixels past the playhead, then repeat with the magnet off.
        Move(105., 197.),
        Press(105., 197., true),
        Move(300., 305.),
        Move(560., 740.),
        Wait,
        Shot("drop-playhead"),
        Press(560., 740., false),
        Wait,
        Run("video inserted", check),
        cmd(egui::Key::Z),
        Wait,
        Run("append undone", check),
        Move(1176., 582.),
        Press(1176., 582., true),
        Press(1176., 582., false),
        Wait,
        Move(105., 197.),
        Press(105., 197., true),
        Move(300., 305.),
        Move(560., 740.),
        Wait,
        Press(560., 740., false),
        Wait,
        Run("free video drop", check),
        cmd(egui::Key::Z),
        Wait,
        Run("append undone", check),
        Move(1176., 582.),
        Press(1176., 582., true),
        Press(1176., 582., false),
        Wait,
        Move(105., 197.),
        Press(105., 197., true),
        Move(300., 305.),
        Move(1413., 690.),
        Wait,
        Shot("drop-end"),
        Press(1413., 690., false),
        Wait,
        Run("video appended", check),
        cmd(egui::Key::Z),
        Wait,
        Run("append undone", check),
        Run("timing", check),
        Shot("timing"),
        simple(egui::Key::Escape),
        Run("ramp", check),
        Wait,
        Shot("ramp"),
        Move(424., 337.),
        Press(424., 337., true),
        Press(424., 337., false),
        Wait,
        Shot("valley"),
        Move(836., 383.),
        Press(836., 383., true),
        Move(836., 338.),
        Move(836., 274.),
        Press(836., 274., false),
        Wait,
        Shot("speed-point"),
        Move(1033., 673.),
        Press(1033., 673., true),
        Press(1033., 673., false),
        Wait,
        Run("ramp committed", check),
        cmd(egui::Key::Z),
        Wait,
        Run("ramp undone", check),
        Run("ramp", check),
        Wait,
        simple(egui::Key::Escape),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "import" => {
            let file = app
                .launch
                .exercise_media
                .as_ref()
                .context("Choose a test video")?
                .canonicalize()?;
            app.e.create(&qa.root, "Media check")?;
            app.switched();
            let root = app.e.root.clone();
            let code = app.e.edit("Import clip", |p, _, _| {
                p.import_media(&file, &root, media::VideoImport::Link)
            })?;
            ensure!(
                !root.join("Assets/Video/two-streams.mp4").exists()
                    && app.e.project.asset(&code).is_some_and(media::links::external),
                "Link should not copy footage"
            );
            ensure!(
                app.e.project.asset(&code).is_some_and(|a| streams(a) == 2),
                "Need two audio streams"
            );
            let layer = app.e.place_asset(&code, 0, false)?;
            app.e.focus.select(vec![layer]);
            app.e.seek(88);
        }
        "open video speed" => ensure!(
            app.menu.as_ref().is_some_and(|m| m.title == "Playback speed"),
            "The rate control did not open the menu"
        ),
        "open playback section" => ensure!(
            app.fields.tab == InspectorPage::Speed && app.menu.is_none(),
            "Playback controls were not reachable"
        ),
        "return to picture" => {
            ensure!(
                app.fields.tab == InspectorPage::Layer,
                "Back did not return to the picture"
            )
        }
        "timing header" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Clip(_))),
            "Clicking duration did not open clip timing"
        ),
        "solo in header" => ensure!(
            app.e.current().is_some_and(|l| b(audio::settings(l), "solo")),
            "The audio fold did not expose Solo"
        ),
        "split in header" => ensure!(
            app.e.scene()?.layers.iter().filter(|l| l.kind == "video").count() == 2 && app.e.focus.time == 88,
            "Split did not preserve the cut frame"
        ),
        "picture restored" => ensure!(
            app.e
                .current()
                .is_some_and(|l| l.kind == "video" && !b(audio::settings(l), "solo"))
                && app.e.scene()?.layers.iter().filter(|l| l.kind == "video").count() == 1
                && app.e.focus.time == 88,
            "Undo did not restore the original picture"
        ),
        "assets tab" => {
            app.dispatch(Action::Browse(Tab::Assets))?;
        }
        "audio from file" => {
            ensure!(
                app.e
                    .current()
                    .is_some_and(|l| l.kind == "audio" && l.start == 88 && audio::stream(l) == 1),
                "Failed to place only the second audio stream"
            );
        }
        "original video" => ensure!(
            app.e
                .scene()?
                .layers
                .iter()
                .filter(|v| v.kind != "output")
                .count()
                == 1,
            "Undo did not remove extracted stream"
        ),
        "asset selected" => {
            ensure!(app.fields.asset.is_some(), "Click a video to inspect the source")
        }
        "video appended" => {
            let sc = app.e.scene()?;
            let layers = sc.layers.iter().filter(|l| l.kind == "video").collect::<Vec<_>>();
            ensure!(
                layers.len() == 2
                    && layers[0].start == layers[1].end()
                    && layers[0].length == layers[1].length
                    && sc.ticks >= layers[0].end(),
                "Append the full video after the previous picture"
            );
        }
        "free video drop" => ensure!(
            !app.tracks.snap && app.e.current().is_some_and(|l| l.start == 90 && l.length == 360),
            "Free placement should use the nearest frame and keep the whole clip"
        ),
        "video inserted" => {
            let sc = app.e.scene()?;
            let layers = sc.layers.iter().filter(|l| l.kind == "video").collect::<Vec<_>>();
            ensure!(
                layers.len() == 2
                    && layers[0].start == 88
                    && layers[1].start == 0
                    && layers[0].length == layers[1].length,
                "At playhead keeps the overlap and full source length"
            );
        }
        "append undone" => {
            let layer = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("Expected a video after undo")?
                .id
                .clone();
            ensure!(
                app.e.scene()?.layers.iter().filter(|l| l.kind == "video").count() == 1,
                "Undo removes only the appended video"
            );
            app.e.focus.select(vec![layer]);
            app.e.seek(88);
        }
        "timing" => app.clip_action(Command::Timing)?,
        "ramp" => app.clip_action(Command::Ramp)?,
        "ramp committed" => {
            let l = app.e.current().context("No selected layer")?;
            let r = l.ramp().context("Missing speed ramp")?;
            ensure!(
                app.dialogs.is_empty()
                    && r.name == "custom"
                    && r.points.len() == 10
                    && r.points.get(5).is_some_and(|w| *w > 3.),
                "Wrong graph edit {r:?}"
            );
        }
        "ramp undone" => ensure!(
            app.e.current().is_some_and(|l| l.ramp().is_none()),
            "Undo did not restore the speed curve"
        ),

        _ => bail!("Unknown footage step {test}"),
    }
    Ok(())
}
