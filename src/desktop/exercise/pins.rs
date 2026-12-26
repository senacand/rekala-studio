// SPDX-License-Identifier: MPL-2.0
//! Reproduce the anchor, bend and mesh inspection workflow with real input events.
use super::*;
pub(super) fn input() -> impl Iterator<Item = Step> {
    use Step::*;
    let key = |k| Key(k, Modifiers::NONE);
    let click = |x, y| [Move(x, y), Press(x, y, true), Press(x, y, false), Wait];
    let mut steps = vec![
        Wait,
        Run("pose setup", check),
        Run("pose ready", check),
        Wait,
        Shot("pin-add"),
    ];
    for (x, y) in [(754., 461.15), (689.67, 227.97), (830.39, 264.15)] {
        steps.extend(click(x, y));
        steps.push(Run("pose ready", check));
    }
    steps.extend([
        Run("pose three", check),
        Wait,
        Run("pose ready", check),
        Move(689.67, 227.97),
        Press(689.67, 227.97, true),
        Move(676., 234.),
        Move(633.35, 260.13),
        Press(633.35, 260.13, false),
        Move(36., 358.),
        Wait,
        Run("pose ready", check),
        Shot("pin-pose"),
        Run("pose moved", check),
    ]);
    steps.extend(click(1107., 72.));
    steps.extend([Move(37., 358.), Wait, Shot("pin-grid"), Run("pose grid", check)]);
    steps.extend(click(1500., 144.));
    steps.extend([Wait, Shot("pin-options"), key(egui::Key::Escape), Wait]);
    steps.extend(click(1362., 146.));
    steps.extend([
        Wait,
        Shot("pin-picker"),
        key(egui::Key::Home),
        key(egui::Key::Enter),
        Wait,
    ]);
    steps.extend(click(1323., 179.));
    steps.extend([
        Wait,
        Run("pose keyed", check),
        key(egui::Key::Delete),
        Wait,
        Run("pose deleted", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("pose restored", check),
    ]);
    steps.extend(click(1500., 144.));
    steps.extend([
        Text("remove all"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("pose ask", check),
        Shot("pin-confirm"),
        Move(925., 518.),
        Press(925., 518., true),
        Press(925., 518., false),
        Wait,
        Run("pose removed", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("pose restored", check),
    ]);
    steps.extend([
        Run("pose plane", check),
        Wait,
        Run("pose surface", check),
        Wait,
        Shot("pin-plane"),
    ]);
    steps.extend([
        key(egui::Key::Enter),
        Wait,
        Run("pose crop", check),
        Wait,
        Run("pose ready", check),
        Move(336., 344.),
        Press(336., 344., true),
        Move(346., 344.),
        Move(416., 344.),
        Press(416., 344., false),
        Move(23., 418.),
        Wait,
        Run("pose ready", check),
        Wait,
        Shot("plane-crop"),
        Run("pose cropped", check),
    ]);
    steps.extend(click(1114., 73.));
    steps.extend([
        Run("pose ready", check),
        key(egui::Key::Enter),
        Wait,
        Run("pose finished", check),
        Wait,
        Shot("plane-done"),
    ]);
    steps.into_iter()
}
pub(super) fn check(qa: &mut Exercise, app: &mut App, case: &str) -> Result<()> {
    match case {
        "pose setup" => {
            let input =
                std::env::var_os("REKALA_STUDIO_TEST_PINS").context("Supply a pin test illustration")?;
            let path = PathBuf::from(input);
            app.e.start_scene("Garden", Some(180))?;
            let root = app.e.root.clone();
            let id = app
                .e
                .edit("Import image", |p, _, _| p.import_asset(&path, &root))?;
            app.e.place_asset(&id, 0, false)?;
            app.e.edit("Size", |p, f, _| {
                let l = p.source_mut(&f.source)?.layer_mut(f.primary())?;
                l.set("width", 0, 1.84)?;
                l.set("height", 0, 1.84)
            })?;
            app.dispatch(Action::Puppet("toggle"))?;
        }
        "pose ready" => {
            if !app.preview.valid(&app.e) {
                ensure!(
                    qa.wait_time() < Duration::from_secs(15),
                    "Waited for a preview, {:?}",
                    app.alert
                );
                qa.queue.push_front(Step::Run("pose ready", check));
            }
        }
        "pose plane" => {
            if !app.canvas.pin_layer.is_empty() {
                app.dispatch(Action::Puppet("toggle"))?;
            }
            app.dispatch(Action::SetPlacement(true))?;
            app.dispatch(Action::World)?;
            app.dispatch(Action::Puppet("toggle"))?;
        }
        "pose surface" => {
            let l = app.e.current().context("Missing 3D plane")?;
            ensure!(
                l.world() && app.posing(l),
                "Artwork should be in the 3D scene and poseable"
            );
            if !app.preview.valid(&app.e) || !app.shot.as_ref().is_some_and(|s| s.valid(&app.e)) {
                ensure!(
                    qa.wait_time() < Duration::from_secs(15),
                    "Waited for a surface, {:?}, {:?}",
                    app.preview.fault,
                    app.shot.as_ref().and_then(|s| s.fault.as_ref())
                );
                qa.queue.push_front(Step::Run("pose surface", check));
            } else {
                ensure!(
                    app.preview
                        .frame()
                        .is_some_and(|f| f.items.iter().any(|i| i.id == l.id && {
                            let mut drawn = false;
                            i.trace_pose(|_, _| drawn = true);
                            drawn
                        })),
                    "3D source needs pin deformation"
                );
                ensure!(
                    app.shot
                        .as_ref()
                        .and_then(|s| s.frame())
                        .is_some_and(|f| f.triangles > 0),
                    "Missing 3D surface geometry"
                );
            }
        }
        "pose crop" => app.dispatch(Action::Crop)?,
        "pose cropped" => {
            let l = app.e.current().context("No cropped layer")?;
            let left = l.f("clipLeft", app.e.focus.time, 0.);
            ensure!(
                (0.16..0.22).contains(&left) && l.world() && app.canvas.cropping == l.id,
                "3D crop gesture failed, left={left}, {:?}",
                app.alert
            )
        }
        "pose finished" => {
            let l = app.e.current().context("No selected layer")?;
            ensure!(
                l.world()
                    && app.canvas.cropping.is_empty()
                    && l.f("clipLeft", app.e.focus.time, 0.) == 0.
                    && l.pins().len() == 3,
                "Reset restores full source without losing the pins"
            )
        }
        "pose ask" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::RemovePins(_))),
            "Confirm removal of pins before applying"
        ),
        "pose grid" => ensure!(app.canvas.mesh, "Mesh button missing"),
        _ => {
            let layer = app.e.current().context("No artwork selected")?;
            let pins = layer.pins();
            match case {
                "pose three" => {
                    ensure!(
                        pins.len() == 3,
                        "Wanted 3 pins, found {}. {:?}",
                        pins.len(),
                        app.alert
                    );
                    app.e.seek(45);
                }
                "pose moved" => {
                    let pin = pins.get(1).context("No second pin")?;
                    let x = layer.prop(&pin.key("x")).context("Missing X")?;
                    ensure!(
                        x.track.key(0) && x.track.key(45) && (x.at(45) - 0.2).abs() < 0.006,
                        "Dragging must bind at frame 0 and pose at 45"
                    );
                    let item = app
                        .preview
                        .frame()
                        .and_then(|f| f.items.iter().find(|i| i.id == layer.id))
                        .context("Pin target unavailable")?;
                    let mut n = 0;
                    item.trace_pose(|a, b| {
                        if a.is_finite() && b.is_finite() {
                            n += 1;
                        }
                    });
                    ensure!(n > 3, "The editor must show the pose mesh");
                }
                "pose keyed" => {
                    let pin = pins.first().context("No first pin")?;
                    ensure!(
                        pin.id == app.canvas.pin
                            && ["x", "y"]
                                .iter()
                                .all(|k| layer.prop(&pin.key(k)).is_some_and(|p| p.track.key(45))),
                        "The pin picker or Key position did not select the first pin"
                    )
                }
                "pose deleted" => ensure!(pins.len() == 2, "Delete must remove just the selected pin"),
                "pose restored" => ensure!(pins.len() == 3, "Undo must restore the pins"),
                "pose removed" => ensure!(
                    pins.is_empty() && app.canvas.pin_layer.is_empty(),
                    "Remove all pins should end posing"
                ),
                _ => bail!("Unexpected test {case}"),
            }
        }
    }
    Ok(())
}
