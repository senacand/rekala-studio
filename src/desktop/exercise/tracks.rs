// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn tree(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("tree setup", check),
        Wait,
        Shot("tree"),
        Move(74., 227.),
        Press(74., 227., true),
        Move(74., 217.),
        Move(74., 201.),
        Press(74., 201., false),
        Wait,
        Shot("tree-group"),
        Run("tree group", check),
        Move(74., 331.),
        Press(74., 331., true),
        Move(74., 321.),
        Move(74., 201.),
        Press(74., 201., false),
        Wait,
        Shot("tree-add"),
        Run("tree add", check),
        Move(74., 678.),
        Press(74., 678., true),
        Move(74., 688.),
        Move(74., 810.),
        Press(74., 810., false),
        Wait,
        Shot("tree-order"),
        Run("tree order", check),
        cmd(egui::Key::Z),
        Wait,
        Run("tree add", check),
        cmd(egui::Key::Z),
        Wait,
        Run("tree group", check),
        cmd(egui::Key::Z),
        Wait,
        Run("tree clean", check),
        Move(281., 888.),
        Press(281., 888., true),
        Move(294., 888.),
        Move(610., 888.),
        Press(610., 888., false),
        Wait,
        Shot("rail"),
        Run("rail", check),
        simple(egui::Key::Backslash),
        Wait,
        Run("fit", check),
        Wheel(805., 625., 0., 3., Modifiers::NONE),
        Wait,
        Shot("nav"),
        Run("zoom ruler", check),
        Wheel(805., 698., 0., -2., Modifiers::SHIFT),
        Wait,
        Run("pan row", check),
        simple(egui::Key::Backslash),
        Wait,
        Run("fit", check),
    ]);
}

pub(super) fn filter(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Move(218., 25.),
        Press(218., 25., true),
        Press(218., 25., false),
        Wait,
        Shot("file"),
        simple(egui::Key::ArrowRight),
        Wait,
        Shot("edit-menu"),
        simple(egui::Key::ArrowRight),
        Wait,
        Shot("add-menu"),
        simple(egui::Key::ArrowRight),
        Wait,
        Shot("timeline-menu"),
        simple(egui::Key::ArrowRight),
        Wait,
        Shot("view-menu"),
        simple(egui::Key::ArrowRight),
        Wait,
        Shot("help-menu"),
        simple(egui::Key::Escape),
        Wait,
        Key(
            egui::Key::F10,
            Modifiers {
                shift: true,
                ..Default::default()
            },
        ),
        Wait,
        Expect("context"),
        Shot("selection-menu"),
        simple(egui::Key::Escape),
        Wait,
        Move(220., 662.),
        Press(220., 662., true),
        Press(220., 662., false),
        Wait,
        Expect("track filter"),
        Shot("track-filter"),
        simple(egui::Key::Escape),
        Wait,
        cmd(egui::Key::F),
        Wait,
        Text("First line"),
        Wait,
        Expect("find track"),
        Shot("find-track"),
        simple(egui::Key::Escape),
        Wait,
        Move(142., 660.),
        Press(142., 660., true),
        Press(142., 660., false),
        Wait,
        Expect("animated mode"),
        Shot("track-animated"),
        simple(egui::Key::U),
        Wait,
        Expect("compact mode"),
        Key(egui::Key::P, shift()),
        Wait,
        Shot("finder"),
        Text("rectangle"),
        Wait,
        Shot("finder-query"),
        simple(egui::Key::Escape),
        Wait,
        Key(
            egui::Key::A,
            Modifiers {
                shift: true,
                ..Default::default()
            },
        ),
        Wait,
        Shot("add"),
        simple(egui::Key::Escape),
        Wait,
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "snap" => ensure!(!app.tracks.snap, "Snapping was not toggled"),
        "animated" | "modified" => ensure!(
            app.tracks.mode.code() == test,
            "Property filter {}, expected {test}",
            app.tracks.mode.code()
        ),
        "tree setup" => {
            app.e.create(&qa.root, "Object tree")?;
            app.switched();
            for (kind, name) in [
                ("cube", "Base"),
                ("point", "Spotlight"),
                ("camera", "Camera"),
                ("ellipse", "Sticker"),
                ("text", "Title"),
            ] {
                app.e.add(kind, name, "", "", 0)?;
            }
            app.action(Action::Browse(Tab::Layers));
            app.e.save()?;
        }
        "tree group" | "tree add" | "tree order" => {
            let sc = app.e.scene()?;
            let g = sc.folders.first().context("Drop did not create a folder")?;
            let names = g
                .members
                .iter()
                .filter_map(|k| sc.layer(k))
                .map(|l| l.name.as_str())
                .collect::<Vec<_>>();
            ensure!(
                sc.folders.len() == 1
                    && names
                        == if test == "tree group" {
                            vec!["Sticker", "Title"]
                        } else {
                            vec!["Sticker", "Title", "Base"]
                        },
                "{test}: unexpected folder {names:?}"
            );
            let first = sc
                .layers
                .iter()
                .find(|l| l.kind != "output")
                .context("No layers")?;
            ensure!(
                first.name == if test == "tree order" { "Camera" } else { "Sticker" },
                "{test}: top layer {}",
                first.name
            );
        }
        "rail" | "fit" | "zoom ruler" | "pan row" => {
            let mut j = serde_json::json!({});
            app.tracks.report(&mut j, 600, 0);
            let start = j["timelineFirst"].as_i64();
            let end = j["timelineLast"].as_i64();
            let ok = match test {
                "rail" => matches!(start, Some(168..=178)) && end == Some(599),
                "fit" => start == Some(0) && end == Some(599),
                "zoom ruler" => matches!(start, Some(120..=131)) && matches!(end, Some(450..=462)),
                _ => matches!(start, Some(179..=190)) && matches!(end, Some(509..=521)),
            };
            ensure!(ok && !app.e.dirty(), "Timeline {test} reported {j}");
        }
        "tree clean" => ensure!(
            app.e.scene()?.folders.is_empty() && !app.e.dirty(),
            "Undo left the project dirty or retained a folder"
        ),

        _ => bail!("Unknown tracks step {test}"),
    }
    Ok(())
}
