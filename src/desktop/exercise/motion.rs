// SPDX-License-Identifier: MPL-2.0
//! Real Inspector controls, the embedded example and an idle MCP connection.
use super::*;

pub(super) fn input(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("motion controls", check),
        Wait,
        Wait,
        Wait,
        Run("ready", viewer_ready),
        Wait,
        Shot("motion"),
        Move(1383., 213.),
        Press(1383., 213., true),
        Move(1388., 213.),
        Move(1404., 213.),
        Run("live", check),
        Press(1404., 213., false),
        Wait,
        Run("released", check),
        cmd(egui::Key::Z),
        Wait,
        Run("restored", check),
        Move(1383., 213.),
        Press(1383., 213., true),
        Move(1361., 213.),
        Move(1356., 213.),
        simple(egui::Key::Escape),
        Move(1347., 213.),
        Press(1347., 213., false),
        Wait,
        Run("restored", check),
        Move(1454., 213.),
        Press(1454., 213., true),
        Press(1454., 213., false),
        Wait,
        Wait,
        Shot("select-all"),
        Text("75"),
        simple(egui::Key::Enter),
        Wait,
        Run("typed", check),
        Move(1459., 277.),
        Press(1459., 277., true),
        Press(1459., 277., false),
        Wait,
        Shot("direction"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Enter),
        Wait,
        Run("direction", check),
        Move(1459., 309.),
        Press(1459., 309., true),
        Press(1459., 309., false),
        Wait,
        Shot("quality"),
        simple(egui::Key::End),
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Shot("custom"),
        Text("21"),
        simple(egui::Key::Enter),
        Wait,
        Run("custom", check),
        Shot("result"),
        Move(1459., 309.),
        Press(1459., 309., true),
        Press(1459., 309., false),
        Wait,
        simple(egui::Key::Home),
        simple(egui::Key::Enter),
        Wait,
        Run("fast", check),
        Move(1504., 213.),
        Press(1504., 213., true),
        Press(1504., 213., false),
        Wait,
        Move(1369., 213.),
        Press(1369., 213., true),
        Press(1369., 213., false),
        Wait,
        Run("keyed", check),
        Shot("keyed"),
        Run("amount", check),
        Wait,
        Wait,
        Shot("amount"),
        Move(1383., 213.),
        Press(1383., 213., true),
        Press(1383., 213., false),
        Wait,
        Run("amount clicked", check),
        Move(1454., 213.),
        Press(1454., 213., true),
        Press(1454., 213., false),
        Wait,
        Wait,
        Text("0.375"),
        simple(egui::Key::Enter),
        Wait,
        Run("amount typed", check),
        Shot("amount-typed"),
        Run("reveal", check),
        Wait,
        Wait,
        Move(1424., 149.),
        Press(1424., 149., true),
        Press(1424., 149., false),
        Wait,
        Wait,
        Run("motion tab", check),
        Shot("reveal"),
        Move(1492., 149.),
        Press(1492., 149., true),
        Press(1492., 149., false),
        Wait,
        Wait,
        Run("layer tab", check),
        Shot("opacity"),
    ]);
}

fn check(_: &mut Exercise, app: &mut App, label: &'static str) -> Result<()> {
    match label {
        "motion controls" => {
            app.dispatch(Action::Daybreak)?;
            app.e.seek(122);
            app.enable_link()?;
            let title = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.name == "Headline")
                .context("Daybreak headline")?
                .id
                .clone();
            app.e.add_effect(&title, "motionBlur")?;
            app.alert = None;
        }
        "amount" | "reveal" => {
            let id = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.name == "Headline")
                .context("Headline layer")?
                .id
                .clone();
            if label == "amount" {
                app.e.add_effect(&id, "vignette")?;
            } else {
                app.e.focus.select(vec![id]);
            }
        }
        "motion tab" => ensure!(app.fields.tab == InspectorPage::Motion, "Text motion tab"),
        "layer tab" => ensure!(app.fields.tab == InspectorPage::Layer, "Text layer tab"),
        "amount clicked" | "amount typed" => {
            let value = app.e.current().context("Vignette")?.f("strength", 122, -1.);
            let expected = if label == "amount clicked" { 0.5 } else { 0.375 };
            ensure!(
                (value - expected).abs() < 1e-6,
                "Expected {expected}, got {value}"
            );
        }
        "live" | "released" => {
            let raw = app.e.current().context("Motion blur")?.f("shutter", 122, 0.);
            ensure!((raw - 284.4).abs() < 1., "Unexpected shutter {raw}");
            ensure!(app.e.in_gesture() == (label == "live"), "Gesture state");
        }
        "keyed" => {
            let blur = app
                .e
                .current()
                .and_then(|l| l.prop("shutter"))
                .context("Blur track")?;
            ensure!(
                blur.track.key(122) && blur.track.keys.len() == 1 && (blur.at(122) - 111.6).abs() < 1.,
                "Slider didn't edit the selected key"
            );
        }
        "fast" => ensure!(
            app.e.current().is_some_and(|row| row.f("samples", 122, 0.) == 8.),
            "Fast preset"
        ),
        "restored" | "typed" | "direction" | "custom" => {
            let row = app.e.current().context("Effect")?;
            let raw = row.f("shutter", 122, -1.);
            ensure!(
                raw == if label == "restored" { 180. } else { 270. },
                "Unexpected angle {raw}"
            );
            ensure!(!app.e.in_gesture(), "Gesture remained open");
            if matches!(label, "direction" | "custom") {
                ensure!(row.f("direction", 122, -1.) == 1., "Wrong direction");
            }
            if label == "custom" {
                ensure!(row.f("samples", 122, -1.) == 21., "Custom value not applied");
            }
        }
        _ => bail!("Unexpected motion blur step"),
    }
    Ok(())
}
