// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desktop::clips::Command;
use rekala_studio::audio;
use rekala_studio::clips::MediaEdit;

pub(super) fn streams(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("audio", check),
        Shot("audio"),
        Move(1406., 501.),
        Press(1406., 501., true),
        Press(1406., 501., false),
        Wait,
        Shot("audio-tools"),
        Text("Choose stream"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("stream-picker"),
        Text("Extract all tracks"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("two-recordings"),
        Run("select recordings and picture", check),
        Wait,
        Shot("link-selection"),
        Text("Link selected clips"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("both recordings follow", check),
        Shot("sound-follows"),
        cmd(egui::Key::Z),
        Wait,
        cmd(egui::Key::Z),
        Wait,
        Run("select", joins::check),
        Run("undo extraction", check),
    ]);
}

pub(super) fn nested(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("multi", check),
        Shot("extracted"),
        Run("reopen", check),
        Shot("reopened"),
        Run("nest", check),
        Wait,
        Wait,
        Shot("guide"),
        Run("music menu", guide::check),
        Wait,
        Shot("property-context"),
        Text("animate from"),
        simple(egui::Key::Enter),
        Wait,
        Shot("sound-keys"),
        Run("music dialog", guide::check),
        simple(egui::Key::Enter),
        Wait,
        Run("music keys", guide::check),
        Wait,
        Shot("music-animation"),
        Run("all keys", guide::check),
        Wait,
        Shot("key-actions"),
        simple(egui::Key::Escape),
        Wait,
        Run("freeze music", guide::check),
        Wait,
        Run("revert animation", guide::check),
        Wait,
        Move(652., 860.),
        Press(652., 860., true),
        Press(652., 860., false),
        Run("scrub", guide::check),
        Move(82., 857.),
        Press(82., 857., true),
        Press(82., 857., false),
        Run("music", guide::check),
        Shot("music"),
        Move(41., 751.),
        Press(41., 751., true),
        Press(41., 751., false),
        Wait,
        Run("row muted", check),
        Shot("mute-track"),
        cmd(egui::Key::Z),
        Wait,
        Run("row restored", check),
        Move(70., 751.),
        Press(70., 751., true),
        Press(70., 751., false),
        Wait,
        Run("row solo", check),
        Shot("solo-track"),
        cmd(egui::Key::Z),
        Wait,
        Run("row restored", check),
        Run("levels", check),
        Wait,
        Wait,
        Shot("levels"),
        simple(egui::Key::Escape),
        Run("ducker", check),
        Wait,
        Wait,
        Shot("ducker"),
        simple(egui::Key::Escape),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "audio" => {
            app.clip_action(Command::Stream(1))?;
            app.fields.tab = InspectorPage::Audio;
            ensure!(
                app.e.current().is_some_and(|l| audio::stream(l) == 1),
                "Wrong stream"
            );
        }
        "select recordings and picture" => {
            let sc = app.e.scene()?;
            let pic = sc
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("Picture missing")?;
            ensure!(
                app.e.focus.selected.len() == 2 && !audio::has_audio(&app.e.project, pic),
                "Extract all should create two separate recordings"
            );
            let mut clips = app.e.focus.selected.clone();
            clips.push(pic.id.clone());
            app.e.focus.select(clips);
            app.object_menu(pos2(700., 510.));
        }
        "both recordings follow" => {
            let sc = app.e.scene()?;
            let vid = sc
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("No picture")?
                .id
                .clone();
            let tracks = sc
                .layers
                .iter()
                .filter(|l| s(audio::settings(l), "link") == vid)
                .collect::<Vec<_>>();
            ensure!(
                tracks.len() == 2 && audio::stream(tracks[0]) != audio::stream(tracks[1]),
                "Two linked streams expected"
            );
            app.e.focus.select(vec![tracks[0].id.clone()]);
            let follow = app
                .clip_entries()
                .audio
                .into_iter()
                .find(|item| item.name == "Show linked picture")
                .context("Missing picture link")?;
            app.dispatch(follow.action)?;
            ensure!(
                app.e.focus.primary() == vid,
                "Follow command selected the wrong picture"
            );
        }
        "undo extraction" => ensure!(
            app.e.current().is_some_and(|l| l.kind == "video"
                && audio::has_audio(&app.e.project, l)
                && audio::stream(l) == 1),
            "Undo lost original audio"
        ),
        "multi" => {
            app.clip_action(Command::Retime(MediaEdit::Ramp(serde_json::json!("rush"))))?;
            app.clip_action(Command::Extract(true, true))?;
            ensure!(app.e.focus.selected.len() == 2, "Failed to extract both tracks");
            app.e.save()?;
        }
        "reopen" => {
            let root = app.e.root.clone();
            app.e.open(&root)?;
            app.switched();
            let sc = app.e.scene()?;
            let items = sc.layers.iter().filter(|l| l.kind == "audio").collect::<Vec<_>>();
            ensure!(
                items.len() == 2
                    && items.iter().all(|r| r.ramp().is_some_and(|x| x.name == "rush")
                        && !s(audio::settings(r), "link").is_empty()),
                "Lost media edits"
            );
            ensure!(
                items
                    .iter()
                    .any(|l| audio::stream(l) == 1 && !s(audio::settings(l), "next").is_empty()),
                "Crossfade did not follow the selected stream"
            );
        }
        "nest" => {
            let parent = app.e.focus.source.clone();
            let file = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|v| v.kind == "video")
                .context("Missing video")?
                .asset
                .clone();
            // A detached video stream still belongs to a video asset.
            // Use a standalone audio asset, as required by the UI.
            let root = app.e.root.clone();
            let path = qa.root.join("Nested preview mix.wav");
            let job = audio::Sound::new(&app.e.project, &root, &parent, 0, app.e.scene()?.ticks.min(600));
            std::fs::write(&path, audio::wave_bytes(&job)?)?;
            let guide = app.e.edit("Add music guide", |p, _, lib| {
                let key = p.import_asset(&path, &root)?;
                p.set_soundtrack(lib, &key, false)
            })?;
            let child = app.e.add_source("Verse", false, 180)?;
            let inside = app.e.place_asset(&file, 0, false)?;
            app.e.edit("Trim footage", |p, f, _| {
                p.media_edit(&f.source, &inside, MediaEdit::Trim(0, 180))
            })?;
            app.e.open_source(&parent, None)?;
            let place = app.e.add("scene", "Verse", "", &child, 75)?;
            app.e.edit("Trim placement", |p, f, _| {
                p.media_edit(&f.source, &place, MediaEdit::Trim(90, 140))
            })?;
            app.e.seek(140);
            app.dispatch(Action::Enter)?;
            let (sound, offset) = audio::guide(&app.e.project, &app.e.focus).context("No music guide")?;
            ensure!(
                sound.id == guide
                    && app.e.focus.time == 65
                    && offset == 75
                    && audio::playback_origin(&app.e.project, &app.e.focus) == (parent, 140),
                "Guide/playback mapping failed"
            );
        }
        "row muted" | "row solo" | "row restored" => {
            let l = app.e.current().context("Music track lost selection")?;
            ensure!(
                b(audio::settings(l), "guide"),
                "Row button changed the selected track"
            );
            let silent = audio::gain(l, app.e.focus.time as f64) == [0., 0.];
            let solo = b(audio::settings(l), "solo");
            ensure!(
                silent == (test == "row muted") && solo == (test == "row solo"),
                "{test}: silent={silent} solo={solo}"
            );
        }
        "levels" => app.clip_action(Command::Measure(false))?,
        "ducker" => app.clip_action(Command::Measure(true))?,

        _ => bail!("Unknown mix step {test}"),
    }
    Ok(())
}
