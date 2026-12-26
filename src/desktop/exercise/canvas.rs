// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn transforms(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("layout title", check),
        Wait,
        Wait,
        Shot("canvas"),
        Move(686., 73.),
        Press(686., 73., true),
        Press(686., 73., false),
        Wait,
        Expect("guide dropdown"),
        Shot("guide-options"),
        Text("TikTok"),
        simple(egui::Key::Enter),
        Wait,
        Expect("vertical overlay"),
        Shot("guide-portrait"),
        Move(638., 73.),
        Press(638., 73., true),
        Press(638., 73., false),
        Wait,
        Expect("remember guide"),
        Move(638., 73.),
        Press(638., 73., true),
        Press(638., 73., false),
        Wait,
        Expect("vertical overlay"),
        Move(638., 73.),
        Press(638., 73., true),
        Press(638., 73., false),
        Wait,
        Expect("remember guide"),
        Move(820., 362.),
        Press(820., 362., true),
        Move(838., 370.),
        Move(853., 377.),
        Wait,
        Press(853., 377., false),
        Wait,
        Wait,
        Expect("canvas scale"),
        Shot("canvas-scale"),
        cmd(egui::Key::Z),
        Wait,
        Wait,
        Move(754., 279.),
        Press(754., 279., true),
        Move(788., 298.),
        Move(807., 333.),
        Wait,
        Press(807., 333., false),
        Wait,
        Wait,
        Expect("canvas rotation"),
        Shot("canvas-rotate"),
        cmd(egui::Key::Z),
        Wait,
        Wait,
        Expect("canvas untouched"),
        simple(egui::Key::F),
        Wait,
        Wait,
        Expect("canvas framed"),
        Shot("canvas-framed"),
        simple(egui::Key::Home),
        Wait,
        Expect("canvas home"),
        Move(583., 73.),
        Press(583., 73., true),
        Press(583., 73., false),
        Wait,
        Expect("canvas zoom options"),
        Shot("zoom-options"),
        Text("800"),
        simple(egui::Key::Enter),
        Wait,
        Expect("canvas 800"),
        simple(egui::Key::Home),
        Wait,
        Expect("canvas home"),
        simple(egui::Key::Tab),
        Wait,
        Wait,
        Expect("preview open"),
        Move(740., 306.),
        ShiftPress(740., 306., true),
        ShiftPress(740., 306., false),
        Wait,
        Expect("preview point"),
        Shot("preview-pin"),
        cmd(egui::Key::Z),
        Wait,
        Expect("unpin"),
        Move(1195., 72.),
        Press(1195., 72., true),
        Press(1195., 72., false),
        Wait,
        Expect("preview canvas"),
        Shot("preview-return"),
        Run("pause monitor", project::check),
        Wait,
        Expect("paused view"),
        Shot("monitor-off"),
        Move(754., 406.),
        Press(754., 406., true),
        Press(754., 406., false),
        Wait,
        Wait,
        Expect("resumed view"),
    ]);
}

pub(super) fn text(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Move(1411., 214.),
        Press(1411., 214., true),
        Press(1411., 214., false),
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Wait,
        Shot("font"),
        Text("Jakarta"),
        Wait,
        Wait,
        Shot("font-query"),
        simple(egui::Key::Enter),
        Wait,
        Run("chosen family", check),
        cmd(egui::Key::Z),
        Wait,
        Move(1374., 182.),
        Press(1374., 182., true),
        Press(1374., 182., false),
        Wait,
        Run("caption draft", check),
        cmd(egui::Key::A),
        Text("First line"),
        simple(egui::Key::Enter),
        Text("Another line"),
        simple(egui::Key::Enter),
        Text("A third line"),
        Wait,
        Shot("caption-form"),
        cmd(egui::Key::Space),
        Text("B"),
        cmd(egui::Key::Enter),
        Wait,
        Run("caption committed", check),
        cmd(egui::Key::Z),
        Wait,
    ]);
}

pub(super) fn picker(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Move(1354., 146.),
        Press(1354., 146., true),
        Press(1354., 146., false),
        Wait,
        Shot("style"),
        Move(1500., 214.),
        Press(1500., 214., true),
        Press(1500., 214., false),
        Wait,
        Wait,
        Shot("picker"),
        Run("picker open", check),
        Move(1013., 342.),
        Press(1013., 342., true),
        Press(1013., 342., false),
        Wait,
        Shot("picker-sample"),
        simple(egui::Key::Escape),
        Wait,
        Run("picker canceled", check),
        Move(1500., 214.),
        Press(1500., 214., true),
        Press(1500., 214., false),
        Wait,
        Run("picker open", check),
        cmd(egui::Key::A),
        Text("#5374E2"),
        Wait,
        Shot("picker-hex"),
        Move(684., 699.),
        Press(684., 699., true),
        Press(684., 699., false),
        Wait,
        Run("picked", check),
        Shot("picked"),
        cmd(egui::Key::Z),
        Wait,
        Run("picker canceled", check),
    ]);
}

pub(super) fn crop(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("crop handles", check),
        Shot("crop"),
        Move(687., 333.),
        Press(687., 333., true),
        Move(697., 333.),
        Move(710., 333.),
        Press(710., 333., false),
        Wait,
        Run("cropped", check),
        Shot("cropped"),
        Move(747., 333.),
        Press(747., 333., true),
        Move(739., 333.),
        Move(735., 333.),
        Press(735., 333., false),
        Wait,
        Run("slide crop", check),
        Move(699., 333.),
        Press(699., 333., true),
        ShiftMove(707., 333.),
        ShiftMove(719., 333.),
        ShiftPress(719., 333., false),
        Wait,
        Run("fine crop", check),
        simple(egui::Key::Enter),
        Wait,
        Run("crop finished", check),
        cmd(egui::Key::Z),
        Wait,
        Run("slide crop", check),
        cmd(egui::Key::Z),
        Wait,
        Run("cropped", check),
        Wait,
        cmd(egui::Key::Z),
        Wait,
        Run("undo crop", check),
        Move(1460., 301.),
        Press(1460., 301., true),
        Press(1460., 301., false),
        Wait,
        Shot("place-behind"),
        Text("Behind Cube"),
        Wait,
        Shot("behind-cube"),
        simple(egui::Key::Enter),
        Wait,
        Run("placed behind", check),
        Shot("composited"),
        cmd(egui::Key::Z),
        Wait,
        Run("canvas order", check),
        Run("show output", check),
        Wait,
        Shot("output-stack"),
        Run("show assets", gallery::check),
        Wait,
        Shot("live-assets"),
    ]);
}

pub(super) fn stacking(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("overlay stack", check),
        Wait,
        Wait,
        Move(737., 317.),
        Press(737., 317., true),
        Press(737., 317., false),
        Run("top hit", check),
        Press(737., 317., true),
        Press(737., 317., false),
        Run("back hit", check),
        Right(737., 317., true),
        Right(737., 317., false),
        Run("right behind", check),
        Wait,
        Shot("behind-menu"),
        simple(egui::Key::Enter),
        Wait,
        Run("stack menu", check),
        Shot("pick-menu"),
        simple(egui::Key::Escape),
        Wait,
        Run("right behind", check),
        simple(egui::Key::Escape),
        Wait,
        Run("words layer", check),
        Wait,
        Shot("text-context"),
        Text("word timing"),
        simple(egui::Key::Enter),
        Wait,
        Shot("word-timing"),
        Text("Karaoke evenly"),
        simple(egui::Key::Enter),
        Wait,
        Run("word cues", check),
        Shot("word-keys"),
        Run("empty here", check),
        Wait,
        Shot("empty-context"),
        Text("Add text here"),
        simple(egui::Key::Enter),
        Wait,
        Run("here added", check),
    ]);
}

pub(super) fn check(_qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "layout title" => {
            app.e.add("text", "First line", "", "", 0)?;
            app.dispatch(Action::SetCaption("Juni".into()))?;
            app.e.save()?;
            app.dispatch(Action::Canvas)?;
        }
        "picked" => {
            let l = app.e.current().context("Expected color target")?;
            let value = ["r", "g", "b"].map(|k| (l.f(k, app.e.focus.time, 0.) * 255.).round() as u8);
            ensure!(
                value == [0x53, 0x74, 0xe2] && app.dialogs.is_empty(),
                "Apply all RGB values from the text field, got {value:?}"
            );
        }
        "chosen family" => ensure!(
            app.dialogs.is_empty()
                && app
                    .e
                    .current()
                    .is_some_and(|l| s(&l.meta, "fontFamily").contains("Jakarta")),
            "Choose a font from the search results"
        ),
        "picker open" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Palette(_))),
            "Color swatch should open a picker"
        ),
        "picker canceled" => ensure!(
            app.dialogs.is_empty() && !app.e.dirty(),
            "Cancel the color without a revision"
        ),
        "overlay stack" => {
            app.e.add_source("Pointer", false, 180)?;
            app.e.add("solid", "Under", "", "", 0)?;
            app.e.add("solid", "Above", "", "", 0)?;
            app.dispatch(Action::Canvas)?;
            app.dispatch(Action::Home)?;
            app.e.focus.select(Vec::new());
        }
        "top hit" | "back hit" | "right behind" => {
            let name = if test == "top hit" { "Above" } else { "Under" };
            ensure!(
                app.e.current().is_some_and(|l| l.name == name),
                "{test}: expected {name}, got {:?}",
                app.e.current().map(|l| &l.name)
            );
            if test == "right behind" {
                ensure!(
                    app.menu.as_ref().is_some_and(|m| m.title == "Under"),
                    "Context menu switched the layer"
                );
            }
        }
        "stack menu" => ensure!(
            app.menu
                .as_ref()
                .is_some_and(|m| m.rows.len() == 2 && m.rows[0].name == "Above" && m.rows[1].name == "Under"),
            "Hit order changed"
        ),
        "words layer" => {
            let title = app.e.add("text", "One two three", "", "", 0)?;
            app.e.seek(30);
            app.dispatch(Action::Select(title))?;
            app.object_menu(pos2(857., 105.));
        }
        "word cues" => {
            let keys = &app
                .e
                .current()
                .and_then(|l| l.prop("highlight"))
                .context("Karaoke")?
                .track
                .keys;
            ensure!(
                keys.iter()
                    .filter(|k| k.value > 0.)
                    .map(|k| k.frame)
                    .collect::<Vec<_>>()
                    == [30, 80, 130],
                "Expected word cues at 30, 80 and 130, got {keys:?}"
            );
        }
        "empty here" => {
            app.timeline_menu(pos2(630., 562.), Some(87));
            ensure!(
                app.e.focus.time == 30,
                "Opening the context menu moved the playhead"
            );
        }
        "here added" => ensure!(
            app.e.current().is_some_and(|l| l.kind == "text" && l.start == 87),
            "Add text here ignored the requested time"
        ),
        "crop handles" => ensure!(
            !app.canvas.cropping.is_empty() && app.canvas.cropping == app.e.focus.primary(),
            "Enter crop mode"
        ),
        "slide crop" | "fine crop" | "crop finished" => {
            let l = app.e.current().context("No crop target")?;
            let at = app.e.focus.time;
            let left = l.v("clipLeft", at, 0.);
            let right = l.v("clipRight", at, 1.);
            let expected = if test == "slide crop" {
                11. / 12.
            } else {
                16. / 12.
            };
            ensure!(
                right < 0.97 && (left / (1. - right) - expected).abs() < 0.06,
                "{test} changed [{left}, {right}]"
            );
            if test == "crop finished" {
                ensure!(app.canvas.cropping.is_empty(), "Enter did not finish crop");
            }
        }
        "cropped" | "undo crop" => {
            let l = app.e.current().context("No crop target")?;
            let left = l.v("clipLeft", app.e.focus.time, 0.);
            ensure!(
                if test == "cropped" {
                    left > 0.1 && left < 0.4
                } else {
                    left == 0. && app.canvas.cropping.is_empty()
                },
                "{test} at {left} / {}",
                app.canvas.cropping
            );
        }
        "placed behind" | "canvas order" => {
            let l = app.e.current().context("No layer")?;
            let sc = app.e.scene()?;
            let layer = sc
                .layers
                .iter()
                .find(|o| o.kind == "cube")
                .context("Missing cube")?
                .v("renderLayer", 0, 0.);
            let attached = sc.camera_for(l, app.e.focus.time).is_some();
            ensure!(
                if test == "placed behind" {
                    attached && layer > l.v("afterLayer", 0, 0.)
                } else {
                    !attached && layer == 0.
                },
                "{test} attached {attached}, cube layer {layer}"
            );
        }
        "stack visible" => ensure!(
            app.fields.tab == InspectorPage::Layer
                && app.e.scene()?.effect_stack(app.e.focus.primary(), 0).len() == 7,
            "Effects stack hidden"
        ),
        "show output" => {
            let id = app.e.scene()?.output().context("No Scene Output")?.id.clone();
            app.dispatch(Action::Select(id))?;
        }
        "show camera" => {
            let camera = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "camera")
                .context("No camera")?
                .id
                .clone();
            app.tracks.expanded.insert(camera.clone());
            app.dispatch(Action::Select(camera))?;
        }
        "caption draft" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Name(Naming::Caption, _))),
            "Text preview did not open editor"
        ),
        "caption committed" => ensure!(
            app.dialogs.is_empty()
                && app
                    .e
                    .current()
                    .is_some_and(|l| l.caption() == "First line\nAnother line\nA third line\u{200b}B"),
            "Edited text / timing mark mismatch: {:?}",
            app.e.current().map(|l| l.caption())
        ),

        _ => bail!("Unknown canvas step {test}"),
    }
    Ok(())
}
