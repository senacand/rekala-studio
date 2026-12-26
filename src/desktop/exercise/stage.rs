// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn rig(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("arm setup", check),
        Run("viewer ready", viewer_ready),
        Shot("rig"),
        // The inspector starts on the root. B below must still find the
        // animated child without a duplicate pose button in the toolbar.
        Move(1341., 116.),
        Press(1341., 116., true),
        Press(1341., 116., false),
        Run("arm base", check),
        Shot("joints"),
        simple(egui::Key::B),
        Run("close pose", check),
        simple(egui::Key::B),
        Run("arm active", check),
        Move(706., 314.),
        Press(706., 314., true),
        Press(706., 314., false),
        Run("arm base", check),
        Move(706., 201.),
        Press(706., 201., true),
        Press(706., 201., false),
        Run("arm tip", check),
        simple(egui::Key::W),
        Wait,
        Move(748., 201.),
        Press(748., 201., true),
        Move(756., 201.),
        Move(780., 201.),
        Press(780., 201., false),
        Run("arm side", check),
        Run("viewer ready", viewer_ready),
        Shot("arm-side"),
        cmd(egui::Key::Z),
        Run("arm back", check),
        Run("viewer ready", viewer_ready),
        simple(egui::Key::E),
        Wait,
        Move(761., 146.),
        Press(761., 146., true),
        Move(773., 162.),
        Move(788., 177.),
        Press(788., 177., false),
        Run("arm turn", check),
        Run("viewer ready", viewer_ready),
        Shot("arm-turn"),
        cmd(egui::Key::Z),
        Run("arm back", check),
        simple(egui::Key::R),
        Run("arm whole", check),
        Run("custom setup", check),
        simple(egui::Key::T),
        Wait,
        Run("viewer ready", viewer_ready),
        Shot("handles"),
        Move(819., 314.),
        Press(819., 314., true),
        Move(825., 314.),
        Move(849., 314.),
        Press(849., 314., false),
        Run("custom changed", check),
        Run("viewer ready", viewer_ready),
        Shot("adjusted"),
        cmd(egui::Key::Z),
        Run("custom undo", check),
    ]);
}

pub(super) fn objects(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("screen menu", check),
        Wait,
        Text("Scene texture"),
        simple(egui::Key::Enter),
        Wait,
        Shot("screen-menu"),
        Text("Pointer"),
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Run("mapped screen", check),
        Shot("screen-model"),
        Run("layer menu", check),
        Wait,
        Text("Layer timing"),
        simple(egui::Key::Enter),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Shot("layer-time"),
        cmd(egui::Key::A),
        Text("5"),
        simple(egui::Key::Tab),
        Wait,
        cmd(egui::Key::A),
        Text("55"),
        simple(egui::Key::Enter),
        Wait,
        Run("screen timed", check),
        simple(egui::Key::Enter),
        Wait,
        Run("screen entered", check),
        Shot("screen-open"),
        Run("lamp setup", check),
        Wait,
        Wait,
        Shot("point-ready"),
        Move(732., 72.),
        Press(732., 72., true),
        Press(732., 72., false),
        Wait,
        Shot("spot-target"),
        Text("Pedestal"),
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Run("lamp aimed", check),
        Shot("spot-aimed"),
        cmd(egui::Key::Z),
        Wait,
        Run("lamp undo", check),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "close pose" => ensure!(app.e.focus.channel == "x", "B did not exit pose editing"),
        "arm setup" => arm::setup(&qa.root, app)?,
        "arm active" | "arm tip" | "arm base" => {
            let channel = if test == "arm base" { "j0rx" } else { "j1rx" };
            ensure!(
                app.e.focus.channel == channel,
                "{test}: expected {channel}, got {}",
                app.e.focus.channel
            );
        }
        "arm back" => ensure!(!app.e.dirty(), "One undo did not revert the bone drag"),
        "arm side" | "arm turn" => {
            let l = app.e.current().context("Lost model")?;
            ensure!(
                l.v("x", 20, 0.).abs() < 1e-6 && l.v("rx", 20, 0.).abs() < 1e-6,
                "Bone moved object"
            );
            if test == "arm side" {
                ensure!(
                    (l.v("j1x", 20, 0.) - 0.164).abs() < 0.01
                        && l.prop("j1x").is_some_and(|p| p.track.keys.len() == 2),
                    "Expected keyed X translation, got {}",
                    l.v("j1x", 20, 0.)
                );
            } else {
                ensure!(
                    l.v("j1rz", 20, 0.).abs() > 17.
                        && l.prop("j1rz").is_some_and(|p| p.track.keys.is_empty()),
                    "Static rotation changed incorrectly"
                );
            }
        }
        "screen menu" => {
            app.e.add_source("Display", false, 120)?;
            let mesh = app.e.add("cube", "Television", "", "", 0)?;
            app.e.add("camera", "Camera", "", "", 0)?;
            app.dispatch(Action::Canvas)?;
            app.dispatch(Action::Select(mesh))?;
            app.object_menu(pos2(631., 179.));
        }
        "mapped screen" => {
            let item = app.e.current().context("Screen missing")?;
            ensure!(
                item.displays_scene()
                    && item.prop("textureSlot").is_some()
                    && item.prop("surfaceFit").is_some()
                    && item.length == 120,
                "Scene texture or material controls missing"
            );
        }
        "layer menu" => app.object_menu(pos2(631., 179.)),
        "screen timed" => {
            ensure!(
                app.e.current().is_some_and(|l| l.start == 5 && l.length == 55),
                "Layer timing did not update the display"
            );
            app.e.seek(10);
        }
        "screen entered" => {
            ensure!(
                app.e.scene()?.name == "Pointer" && app.e.focus.time == 5,
                "Enter did not open the displayed Scene at its source frame"
            );
            ensure!(
                app.e.project.ancestors(&app.e.focus.source).len() >= 2,
                "Reverse texture link missing"
            );
        }
        "lamp setup" => {
            app.e.add_source("Lighting", false, 120)?;
            app.e.add("cube", "Pedestal", "", "", 0)?;
            let lamp = app.e.add("point", "Studio light", "", "", 0)?;
            app.e.edit("Place light", |p, f, _| {
                let l = p.source_mut(&f.source)?.layer_mut(&lamp)?;
                l.set("x", 0, 2.)?;
                l.set("y", 0, 2.)?;
                l.set("z", 0, -1.)?;
                Ok(())
            })?;
            app.dispatch(Action::World)?;
            app.dispatch(Action::Select(lamp))?;
        }
        "lamp aimed" => {
            let row = app.e.current().context("Lamp missing")?;
            let cube = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|r| r.name == "Pedestal")
                .context("Target missing")?;
            let direction = rekala_studio::geometry::rotation(row, 0) * glam::Vec3::Z;
            ensure!(
                app.canvas.mode == Transform::Direction
                    && !row.point_light(0)
                    && direction.dot((cube.xyz(0) - row.xyz(0)).normalize()) > 0.9999,
                "Spot light missed target"
            );
        }
        "lamp undo" => ensure!(
            app.e.current().is_some_and(|r| r.point_light(0)),
            "Undo did not restore point light"
        ),
        "custom setup" => {
            app.e.edit("Declare object handles",|p,f,_|{
                            let row=p.source_mut(&f.source)?.layer_mut(f.primary())?;
                            for (k,handle,label,value) in [("reach","radius","Radius",0.6),("lift","y","Height",0.45),("along","z","Depth",0.8),("mix","slider","Amount",0.3)]{
                                row.add_control(k,&serde_json::json!({"label":label,"start":value,"min":0.,"max":1.,"kind":"number","handle":handle}),None);
                            }
                            row.prop_mut("reach")?.set(0,0.6,true)?;
                            Ok(())
                        })?;
        }
        "custom changed" | "custom undo" => {
            let l = app.e.current().context("Missing object")?;
            let value = l.v("reach", 20, -1.);
            let undo = test == "custom undo";
            ensure!(
                (value - if undo { 0.6 } else { 0.76 }).abs() < 0.01
                    && l.prop("reach")
                        .is_some_and(|p| p.track.keys.len() == if undo { 1 } else { 2 }),
                "Grip {test} was {value}"
            );
            ensure!(
                (l.v("along", 20, 0.) - 0.8).abs() < 0.001,
                "Adjusted another handle"
            );
        }
        "arm whole" => ensure!(app.e.focus.channel == "scale", "Scale did not exit pose"),

        _ => bail!("Unknown stage step {test}"),
    }
    Ok(())
}
