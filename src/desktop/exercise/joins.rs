// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::audio;

pub(super) fn transitions(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("fades", check),
        Shot("fades"),
        Move(360., 708.),
        Right(360., 708., true),
        Right(360., 708., false),
        Wait,
        Shot("sound-context"),
        Text("curve"),
        simple(egui::Key::Enter),
        Wait,
        Text("linear"),
        simple(egui::Key::Enter),
        Wait,
        Run("curve menu", check),
        cmd(egui::Key::Z),
        Wait,
        Run("select", check),
        Run("restore drop", check),
        Move(360., 679.),
        Right(360., 679., true),
        Right(360., 679., false),
        Wait,
        Shot("transition-context"),
        Text("quick duration"),
        simple(egui::Key::Enter),
        Wait,
        Shot("quick-duration"),
        Text("0.5 s"),
        simple(egui::Key::Enter),
        Wait,
        Run("quick length", check),
        cmd(egui::Key::Z),
        Wait,
        Run("select", check),
        Run("restore drop", check),
        Move(194., 74.),
        Press(194., 74., true),
        Press(194., 74., false),
        Move(166., 109.),
        Press(166., 109., true),
        Press(166., 109., false),
        Wait,
        Shot("sound-gallery"),
        Move(183., 232.),
        Press(183., 232., true),
        Move(235., 286.),
        Move(324., 708.),
        Move(329., 708.),
        Press(329., 708., false),
        Wait,
        Shot("sound-drop"),
        Run("curve drop", check),
        cmd(egui::Key::Z),
        Run("select", check),
        Run("restore drop", check),
        Move(414., 708.),
        Press(414., 708., true),
        Move(428., 708.),
        Move(476., 708.),
        Press(476., 708., false),
        Run("resized", check),
        Shot("dragged"),
        simple(egui::Key::Delete),
        Run("removed", check),
        cmd(egui::Key::Z),
        Run("restore", check),
        Move(414., 679.),
        Press(414., 679., true),
        Move(428., 679.),
        Move(461., 679.),
        Press(461., 679., false),
        Run("video", check),
        Shot("transition"),
        Move(1398., 146.),
        Press(1398., 146., true),
        Press(1398., 146., false),
        Wait,
        simple(egui::Key::ArrowDown),
        Wait,
        Shot("transition-choice"),
        Expect("choice menu open"),
        Run("choice open", check),
        simple(egui::Key::Escape),
        Wait,
        Expect("choice menu closed"),
        Run("choice cancelled", check),
        Run("swap", check),
        cmd(egui::Key::Z),
        Run("select", check),
        Run("split", check),
        Shot("cross"),
        Move(580., 729.),
        Right(580., 729., true),
        Right(580., 729., false),
        Wait,
        Text("transitions"),
        simple(egui::Key::Enter),
        Wait,
        Shot("transition-targets"),
        Text("to two"),
        simple(egui::Key::Enter),
        Wait,
        Shot("new-dissolve"),
        Text("cross dissolve"),
        simple(egui::Key::Enter),
        Wait,
        Run("pair target", check),
        Move(845., 729.),
        Right(845., 729., true),
        Right(845., 729., false),
        Wait,
        Shot("picture-pair"),
        Text("alignment"),
        simple(egui::Key::Enter),
        Wait,
        Text("start at cut"),
        simple(egui::Key::Enter),
        Wait,
        Run("pair align", check),
        cmd(egui::Key::Z),
        Wait,
        cmd(egui::Key::Z),
        Wait,
        Run("reset pair", check),
    ]);
}

pub(super) fn check(_qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    let id = app.e.focus.primary().to_owned();
    match test {
        "fades" => {
            app.e.edit("Stack both transitions", |p, f, lib| {
                p.sound_transition(
                    &f.source,
                    "",
                    &id,
                    rekala_studio::clips::Fade {
                        kind: "power",
                        ticks: 44,
                        align: 0,
                        overlap: false,
                    },
                )?;
                p.transition(
                    &f.source,
                    lib,
                    Cut {
                        incoming: id.clone(),
                        kind: "mix".into(),
                        ..Default::default()
                    },
                    44,
                )?;
                Ok(())
            })?;
        }
        "curve drop" | "restore drop" | "curve menu" | "quick length" => {
            let v = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("Missing picture")?;
            let m = audio::settings(v);
            let (ticks, curve) = match test {
                "curve drop" => (30, "linear"),
                "curve menu" => (44, "linear"),
                _ => (44, "power"),
            };
            ensure!(
                int(m, "fadeIn", 0) == ticks && s(m, "inCurve") == curve,
                "{test} expected {curve} {ticks} but got {m}"
            );
            ensure!(
                app.e.project.cuts().first().map(Cut::ticks)
                    == Some(if test == "quick length" { 30 } else { 44 })
                    && app.e.focus.time == 88,
                "{test} changed the wrong edge or moved the playhead"
            );
        }
        "resized" | "removed" | "restore" | "video" => {
            let v = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("Missing picture")?;
            let fade = int(audio::settings(v), "fadeIn", 0);
            let cuts = app.e.project.cuts();
            let length = cuts.first().map_or(0, |c| c.ticks());
            let valid = match test {
                "removed" => fade == 0 && length == 44,
                "video" => length > 49 && fade > 50,
                _ => fade > 50 && length == 44,
            };
            ensure!(
                valid,
                "{test} · audio {fade} · video {length} · join {} · gesture {}",
                app.active_join().is_some(),
                app.e.in_gesture()
            );
        }
        "select" => {
            let key = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "video")
                .context("Missing video")?
                .id
                .clone();
            app.e.focus.select(vec![key]);
        }
        "split" => {
            app.e.edit("Split", |p, f, _| {
                let ids = p.split(&f.source, std::slice::from_ref(&id), 180)?;
                let new = ids.first().context("Split had no result")?;
                p.sound_transition(
                    &f.source,
                    &id,
                    new,
                    rekala_studio::clips::Fade {
                        kind: "power",
                        ticks: 36,
                        align: 0,
                        overlap: false,
                    },
                )?;
                f.select(vec![id]);
                Ok(())
            })?;
            app.fields.tab = InspectorPage::Audio;
        }
        "pair target" | "pair align" | "reset pair" => {
            let sc = app.e.scene()?;
            let first = sc
                .layers
                .iter()
                .find(|l| l.kind == "video" && l.start == 0)
                .context("First clip")?;
            let second = sc
                .layers
                .iter()
                .find(|l| l.kind == "video" && l.start == 180)
                .context("Second clip")?;
            let mix = audio::settings(first);
            ensure!(
                s(mix, "next") == second.id
                    && int(mix, "duration", 0) == 36
                    && int(mix, "align", 0) == 0
                    && app.e.focus.time == 88,
                "{test} affected sound or time"
            );
            let transitions = app.e.project.cuts();
            let pair = transitions
                .iter()
                .find(|c| c.outgoing == first.id && c.incoming == second.id);
            if test == "reset pair" {
                ensure!(pair.is_none(), "Undo left the new transition behind");
                app.e.focus.select(vec![first.id.clone()]);
                app.fields.tab = InspectorPage::Audio;
            } else {
                let cut =
                    pair.context("The clip menu did not create a dissolve between the selected edges")?;
                ensure!(
                    cut.kind == "mix"
                        && cut.ticks() == app.browser.transition_ticks
                        && cut.align == i32::from(test == "pair align"),
                    "Incorrect alignment or duration {cut:?}"
                );
            }
        }
        "choice open" | "choice cancelled" => {
            let (_, cut) = app.active_join().context("Picker lost the edited transition")?;
            ensure!(
                cut.kind == "mix" && cut.ticks() > 49,
                "Choice navigation changed the transition"
            );
        }
        "swap" => {
            let (_, prev) = app.active_join().context("No transition selected")?;
            let new = app
                .e
                .lib
                .all("transitions")
                .iter()
                .map(|v| s(v, "id"))
                .find(|&id| id != "cut" && id != prev.kind)
                .context("Missing transition")?
                .to_string();
            app.dispatch(Action::AddTransition(new.clone()))?;
            let (_, current) = app.active_join().context("Transition selection was lost")?;
            ensure!(
                current.kind == new && prev.ticks() == current.ticks(),
                "Replacing the transition changed the duration"
            );
        }

        _ => bail!("Unknown joins step {test}"),
    }
    Ok(())
}
