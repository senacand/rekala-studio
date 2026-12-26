// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::audio;

pub(super) fn effects(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("beat effect", check),
        Wait,
        Wait,
        Shot("beat-effect"),
        Move(1350., 146.),
        Press(1350., 146., true),
        Press(1350., 146., false),
        Wait,
        Shot("beat-options"),
        Text("Create Hit keys"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("beat-confirm"),
        Move(920., 518.),
        Press(920., 518., true),
        Press(920., 518., false),
        Wait,
        Wait,
        Shot("beat-result"),
        Run("beat result", check),
        cmd(egui::Key::Z),
        Wait,
        Run("undo beat effect", check),
        simple(egui::Key::M),
        Wait,
        Run("pinned now", settings::check),
        Key(
            egui::Key::M,
            Modifiers {
                shift: true,
                ..Modifiers::NONE
            },
        ),
        Wait,
        Shot("pins-menu"),
        Text("Resolve pin"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("pin resolved", settings::check),
        cmd(egui::Key::Z),
        Wait,
        Run("pinned now", settings::check),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "music menu" => {
            let row = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|v| !v.asset.is_empty() && v.prop("x").is_some())
                .context("No X property")?
                .id
                .clone();
            app.e.focus.select(vec![row]);
            app.e.focus.channel = "x".into();
            app.property_menu(pos2(832., 254.));
        }
        "music dialog" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Music(_))),
            "Missing music dialog"
        ),
        "music keys" => {
            if !app.dialogs.is_empty() {
                ensure!(qa.wait_time() < Duration::from_secs(15), "Sound analysis timeout");
                qa.queue.push_front(Step::Run("music keys", check))
            } else {
                ensure!(
                    app.e
                        .current()
                        .and_then(|r| r.prop("x"))
                        .is_some_and(|v| v.track.keys.len() > 1),
                    "Sound didn't create keys"
                );
            }
        }
        "all keys" => {
            app.dispatch(Action::Property(properties::Item::AllKeys))?;
            let first = app.e.focus.keys.first().context("No selected keys")?;
            app.selected_keys_menu(pos2(600., 536.), first.time);
        }
        "freeze music" => {
            let read = |e: &Editor| -> Result<(f64, usize)> {
                let p = e.current().and_then(|r| r.prop("x")).context("X property")?;
                Ok((p.at(e.focus.time), p.track.keys.len()))
            };
            let (value, n) = read(&app.e)?;
            ensure!(
                n > 0 && app.e.focus.keys.len() == n,
                "Key context lost its selection"
            );
            app.dispatch(Action::Property(properties::Item::FreezeSelection))?;
            ensure!(read(&app.e)? == (value, 0), "Freeze changed the visible X value");
        }
        "revert animation" => {
            app.dispatch(Action::Undo)?;
            app.dispatch(Action::Undo)?;
        }
        "scrub" => ensure!(
            (57..=62).contains(&app.e.focus.time),
            "Guide scrub at {}",
            app.e.focus.time
        ),
        "music" => ensure!(
            app.e.focus.parents.is_empty()
                && (132..=137).contains(&app.e.focus.time)
                && app.e.current().is_some_and(|l| b(audio::settings(l), "guide")
                    && app
                        .e
                        .active()
                        .is_some_and(|sc| audio::guide_eligible(&app.e.project, sc, l))),
            "Failed to return to guide"
        ),
        "beat effect" => {
            app.e.add_source("Beat timing", false, 180)?;
            app.e.edit("Grid", |p, f, _| {
                p.source_mut(&f.source)?
                    .put_beats(rekala_studio::rhythm::BeatGrid {
                        ticks: vec![8, 38, 68, 98, 128, 158],
                        anchor: 8,
                        bpm: 120.,
                    })
            })?;
            app.e.seek(41);
            app.e.add_effect("", "jjBass")?;
            ensure!(
                app.e.current().context("No beat effect")?.v("origin", 41, 0.) == 38.,
                "Use the nearest beat marker"
            );
        }
        "beat result" | "undo beat effect" => {
            let l = app.e.current().context("Select beat effect")?;
            let expected = test == "beat result";
            ensure!(
                app.dialogs.is_empty()
                    && (l.v("timing", 41, 0.) == 2.) == expected
                    && (l.v("hit", 38, 0.) == -1.) == expected,
                "Hit keys or undo failed: {test}"
            );
        }

        _ => bail!("Unknown guide step {test}"),
    }
    Ok(())
}
