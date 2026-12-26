// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn grade(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("grade", check),
        Wait,
        Shot("color"),
        Move(1254., 150.),
        Press(1254., 150., true),
        Press(1254., 150., false),
        Move(1239., 179.),
        Press(1239., 179., true),
        Press(1239., 179., false),
        Wait,
        Shot("hsl"),
        Move(1327., 150.),
        Press(1327., 150., true),
        Press(1327., 150., false),
        Wait,
        Shot("wheels"),
        Move(1295., 276.),
        Press(1295., 276., true),
        Move(1304., 266.),
        Move(1324., 256.),
        Press(1324., 256., false),
        Run("wheel", check),
        Shot("wheel"),
        cmd(egui::Key::Z),
        Run("wheel reverted", check),
        Move(1396., 150.),
        Press(1396., 150., true),
        Press(1396., 150., false),
        Wait,
        Shot("tone"),
        Move(1294., 287.),
        Press(1294., 287., true),
        Move(1294., 274.),
        Move(1294., 247.),
        Press(1294., 247., false),
        Run("chart", check),
        Shot("chart"),
        Move(1413., 184.),
        Press(1413., 184., true),
        Press(1413., 184., false),
        Run("chart reset", check),
        Run("materials", check),
        Wait,
        Shot("replace-look"),
        simple(egui::Key::Escape),
        Run("material cancel", check),
        Run("material replace", check),
        cmd(egui::Key::Z),
        Run("material undo", check),
    ]);
}

pub(super) fn shelves(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("layout world", check),
        Wait,
        Shot("world"),
        Run("show camera", canvas::check),
        Wait,
        Shot("camera-rows"),
        Run("show effects", check),
        Wait,
        Wait,
        Wait,
        Shot("effects"),
        Move(61., 221.),
        Right(61., 221., true),
        Right(61., 221., false),
        Wait,
        Shot("effect-context"),
        Text("Scene Output"),
        simple(egui::Key::Enter),
        Wait,
        Run("effect target", check),
        cmd(egui::Key::Z),
        Wait,
        Run("show packs", check),
        Wait,
        Wait,
        Wait,
        Shot("packs"),
        Move(184., 224.),
        Press(184., 224., true),
        Press(184., 224., false),
        Move(631., 174.),
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Shot("glass"),
        Run("show presets", check),
        Wait,
        Wait,
        Shot("text-presets"),
        Run("show scripts", check),
        Wait,
        Shot("scripts"),
        Run("show scenes", check),
        Wait,
        Shot("scenes"),
        Run("show effect stack", check),
        Wait,
        Move(1427., 72.),
        Press(1427., 72., true),
        Press(1427., 72., false),
        Wait,
        Wait,
        Shot("effect-stack"),
        Run("stack visible", canvas::check),
        Move(631., 174.),
        Wait,
        Shot("layer-details"),
        Move(1482., 271.),
        Press(1482., 271., true),
        Press(1482., 271., false),
        Wait,
    ]);
}

pub(super) fn check(_qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    let id = app.e.focus.primary().to_owned();
    match test {
        "grade" => {
            app.e.seek(87);
            let key = app.e.add_effect("", "colorGrade")?;
            app.dispatch(Action::Grade(key.clone(), "amber".into()))?;
            let l = app.e.current().context("Color grade not selected")?;
            ensure!(
                (l.v("temperature", 87, 0.) - 0.34).abs() < 1e-6,
                "Honey light was not applied"
            );
            app.e.toggle(&key, "lowX")?;
            app.e.seek(92);
        }
        "wheel" | "wheel reverted" => {
            let l = app.e.current().context("Color grade missing")?;
            let p = l.prop("lowX").context("Missing tint")?;
            let x = p.at(92);
            let y = l.v("lowY", 92, 0.);
            if test == "wheel" {
                ensure!(
                    x > 0.2 && y > 0.05 && p.track.keys.len() == 2,
                    "Wheel drag lost its key or position {x} {y}"
                );
            } else {
                ensure!(
                    (x + 0.14).abs() < 1e-6 && y.abs() < 1e-6 && p.track.keys.len() == 1,
                    "Wheel drag required more than one undo"
                );
            }
        }
        "chart" | "chart reset" => {
            let y = app
                .e
                .current()
                .context("Missing grade")?
                .v("curveMaster2", 92, 0.);
            if test == "chart" {
                ensure!(y > 0.64, "Curve drag lost {y}");
            } else {
                ensure!((y - 0.5).abs() < 1e-6, "Reset curve is no longer neutral");
            }
        }
        "materials" => {
            let id = app.e.add("cube", "Fixture", "", "", 0)?;
            app.dispatch(Action::Material(id.clone(), "pack_vellum".into()))?;
            app.e.toggle(&id, "materialOn")?;
            app.dispatch(Action::Material(id, "pack_petalSheen".into()))?;
            ensure!(
                matches!(app.dialogs.last(), Some(Dialog::ReplacePack(..))),
                "Missing material replacement warning"
            );
        }
        "material cancel" | "material undo" => {
            let l = app.e.current().context("Missing model")?;
            ensure!(
                app.dialogs.is_empty()
                    && s(&l.meta, "lookId") == "pack_vellum"
                    && l.prop("materialOn")
                        .is_some_and(|p| p.track.key(app.e.focus.time)),
                "Lost previous material or key"
            );
        }
        "material replace" => {
            app.change_material(&id, "pack_petalSheen", true)?;
            ensure!(
                app.e
                    .current()
                    .is_some_and(|l| s(&l.meta, "lookId") == "pack_petalSheen"),
                "Material did not change"
            );
        }
        "effect target" => {
            let sc = app.e.scene()?;
            let fx = app
                .e
                .current()
                .filter(|l| l.effect())
                .context("No effect was applied")?;
            ensure!(
                sc.output()
                    .is_some_and(|l| l.id == sc.effect_owner(fx, app.e.focus.time)),
                "Applied to the selected title instead of the Scene"
            );
        }
        "show effects" | "show effect stack" => {
            let id = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "text")
                .context("Missing title")?
                .id
                .clone();
            if test == "show effect stack" {
                for code in ["grade", "vignette", "blur", "grain", "lens", "fade", "glow"] {
                    app.e.add_effect(&id, code)?;
                }
            }
            app.dispatch(Action::Select(id))?;
            app.dispatch(Action::Canvas)?;
            app.dispatch(Action::Effects)?;
        }
        "show packs" => app.browser.show_packs(),
        "show presets" => app.dispatch(Action::Browse(Tab::Text))?,
        "show scripts" => app.dispatch(Action::Browse(Tab::Scripts))?,
        "show scenes" => app.dispatch(Action::Browse(Tab::Scenes))?,
        "show assets" => app.dispatch(Action::Browse(Tab::Assets))?,
        "layout world" => {
            app.e.add("directional", "Directional light", "", "", 0)?;
            app.e.add("cube", "Cube", "", "", 0)?;
            app.e.add("camera", "Camera", "", "", 0)?;
            app.e.save()?;
            app.dispatch(Action::World)?;
        }

        _ => bail!("Unknown gallery step {test}"),
    }
    Ok(())
}
