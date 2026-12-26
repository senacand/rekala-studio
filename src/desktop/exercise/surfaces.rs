// SPDX-License-Identifier: MPL-2.0
//! Run on a fresh copy of the public material example from surface_check.py.
//! Input travels through the real menu, the Asset library, and both Inspectors.
use super::*;
pub(super) fn input() -> impl Iterator<Item = Step> {
    use Step::*;
    let key = |k| Key(k, Modifiers::NONE);
    let click = |x, y| [Move(x, y), Press(x, y, true), Press(x, y, false), Wait];
    let mut steps = vec![
        Wait,
        Run("surface setup", check),
        Run("surface ready", check),
        Wait,
        Shot("instance"),
    ];
    steps.extend(click(1309., 236.));
    steps.extend([
        Move(502., 180.),
        Wait,
        Shot("shared"),
        Run("surface shared", check),
    ]);
    steps.extend([
        Move(1430., 425.),
        Press(1430., 425., true),
        Move(1442., 425.),
        Move(1466., 425.),
        Press(1466., 425., false),
        Wait,
        Run("surface scrubbed", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("surface reset", check),
    ]);
    steps.extend(click(1434., 425.));
    steps.extend([
        Key(egui::Key::A, ctrl()),
        Text("0.69"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface typed", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("surface reset", check),
    ]);
    steps.extend(click(1437., 517.));
    steps.extend([
        Wait,
        Shot("light-color"),
        Run("surface palette", check),
        key(egui::Key::Escape),
        Wait,
    ]);
    steps.extend(click(1438., 194.));
    steps.extend([
        Wait,
        Shot("shaders"),
        Text("Unlit"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface ready", check),
        Shot("unlit"),
        Run("surface swapped", check),
    ]);
    steps.extend(click(1438., 194.));
    steps.extend([
        Text("Signal"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface ready", check),
        Run("surface restored", check),
    ]);
    steps.extend(click(1470., 74.));
    steps.extend([
        Wait,
        Move(234., 302.),
        Wait,
        Shot("returned"),
        Run("surface slot", check),
    ]);
    steps.extend([
        Move(51., 333.),
        Press(51., 333., true),
        Move(79., 330.),
        Move(670., 310.),
        Move(1435., 302.),
        Press(1435., 302., false),
        Wait,
        Run("surface ready", check),
        Shot("fabric"),
        Run("surface drop", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("surface ready", check),
        Run("surface restored", check),
    ]);
    steps.extend(click(1386., 366.));
    steps.extend([
        Wait,
        Shot("inputs"),
        Text("edge light"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Move(392., 447.),
        Wait,
        Shot("overrides"),
        Run("surface added", check),
    ]);
    steps.extend(click(1477., 395.));
    steps.extend([
        Wait,
        Run("surface keyed", check),
        Shot("keyed"),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("surface added", check),
    ]);
    steps.extend(click(1451., 236.));
    steps.extend([Wait, Run("surface independent", check), Shot("copy")]);
    steps.extend(click(132., 116.));
    steps.extend([
        Wait,
        Shot("create"),
        Text("material"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Shot("name"),
        Key(egui::Key::A, ctrl()),
        Text("Lime vinyl"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Shot("created"),
        Run("surface created", check),
    ]);
    steps.extend(click(1382., 169.));
    steps.extend([
        Wait,
        Text("Clothing"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface assigned", check),
        Shot("assigned"),
    ]);
    steps.extend(click(1398., 150.));
    steps.extend([
        Wait,
        Shot("slots"),
        Text("Display"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface original", check),
        Shot("original"),
    ]);
    steps.extend(click(1508., 73.));
    steps.extend([
        Wait,
        Text("Find 2 uses"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Shot("uses"),
        Text("Right performer"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("surface right", check),
        Run("surface property menu", check),
        Wait,
        Text("Find 2 uses"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Text("Left performer"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Wait,
        Run("surface property found", check),
        Shot("property-found"),
    ]);
    steps.into_iter()
}
pub(super) fn check(qa: &mut Exercise, app: &mut App, case: &str) -> Result<()> {
    if case == "surface setup" {
        let path = std::env::var_os("REKALA_STUDIO_TEST_SURFACES")
            .map(PathBuf::from)
            .context("Set the example path")?;
        app.e.open(&path)?;
        app.opened_document();
        let doc = &app.e.project;
        let sc = doc
            .sources
            .iter()
            .find(|sc| sc.is_set && sc.name == "Performers")
            .context("Missing Performers")?;
        let source = sc.id.clone();
        let id = sc
            .layers
            .iter()
            .find(|l| l.name == "Left performer")
            .context("Missing performer")?
            .id
            .clone();
        app.e.open_source(&source, None)?;
        app.e.focus.select(vec![id.clone()]);
        app.e.seek(22);
        app.e.focus.workspace = Workspace::World;
        app.e.focus.inspect.eye = glam::vec3(2., 1.6, -4.5);
        app.e.focus.inspect.target = glam::vec3(0., 1., 0.);
        app.fields.tab = InspectorPage::Materials;
        app.tracks.expanded.insert(id);
        return Ok(());
    }
    if case == "surface ready" {
        if !app.preview.valid(&app.e) {
            ensure!(
                qa.wait_time() < Duration::from_secs(15),
                "Material preview stalled · {:?}",
                app.alert
            );
            qa.queue.push_front(Step::Run("surface ready", check));
        }
        return Ok(());
    }
    if case == "surface property menu" {
        app.e.focus.channel = "x".into();
        app.property_menu(pos2(1260., 221.));
        return Ok(());
    }
    if case == "surface right" || case == "surface property found" {
        let expected = if case == "surface right" {
            "Right performer"
        } else {
            "Left performer"
        };
        let name = &app.e.current().context("Selected performer")?.name;
        ensure!(
            name == expected
                && app.e.focus.time == 22
                && (case == "surface right" || app.e.focus.channel == "x"),
            "{case}: {name} at {}, property {}, menu {:?}, alert {:?}",
            app.e.focus.time,
            app.e.focus.channel,
            app.menu.as_ref().map(|m| (&m.title, &m.query)),
            app.alert
        );
        return Ok(());
    }
    let p = &app.e.project;
    let first = app.e.current().context("No performer selected")?;
    let second = app
        .e
        .scene()?
        .layers
        .iter()
        .find(|l| l.name == "Right performer")
        .context("Missing right performer")?;
    let slot = p.slot(first, "Clothing")?;
    let id = first.slot_material(&slot.id);
    let other = second.slot_material(&slot.id);
    let asset = app.fields.asset.as_ref().map(|v| v.2.as_str());
    let mat = p.material(id)?;
    let fabric = first
        .binding(&slot.id)?
        .context("Unbound")?
        .textures
        .get("fabric")
        .and_then(|id| p.asset(id))
        .map(|a| s(a, "name"));
    let keys = first
        .prop(&slot.channel("emission"))
        .map_or(0, |c| c.track.keys.len());
    let rim = mat
        .values
        .get("rimStrength")
        .and_then(|x| x.as_f64())
        .unwrap_or_default();
    let ok = match case {
        "surface scrubbed" => rim > 0.26 && id == other,
        "surface reset" => (rim - 0.26).abs() < 0.0001,
        "surface typed" => (rim - 0.69).abs() < 0.0001,
        "surface palette" => matches!(app.dialogs.last(), Some(Dialog::Palette(_))),
        "surface keyed" => first
            .prop(&slot.channel("rimStrength"))
            .is_some_and(|p| p.track.keys.len() == 1 && p.track.keys[0].frame == 22),
        "surface assigned" => {
            p.asset(id).is_some_and(|a| s(a, "name") == "Lime vinyl")
                && app.fields.tab == InspectorPage::Materials
                && app.fields.asset.is_none()
        }
        "surface original" => {
            app.fields.slot == p.slot(first, "Display")?.id
                && first.slot_material(&app.fields.slot).is_empty()
        }
        "surface shared" => asset == Some(id) && id == other && p.material_usage(id).len() == 2,
        "surface swapped" => mat.shader == "unlit" && id == other && keys == 0,
        "surface restored" => p.surface_name(&mat.shader) == "Signal" && keys == 6 && fabric == Some("Coral"),
        "surface slot" => {
            asset.is_none() && app.fields.tab == InspectorPage::Materials && app.fields.slot == slot.id
        }
        "surface drop" => {
            fabric == Some("Turquoise") && second.binding(&slot.id)?.is_some_and(|b| b.textures.is_empty())
        }
        "surface added" => {
            first.prop(&slot.channel("rimStrength")).is_some()
                && second.prop(&slot.channel("rimStrength")).is_none()
        }
        "surface independent" => {
            id != other
                && keys == 6
                && asset == Some(id)
                && p.material_usage(id).len() == 1
                && p.material_usage(other).len() == 1
                && fabric == Some("Coral")
        }
        "surface created" => asset
            .and_then(|key| p.asset(key))
            .is_some_and(|v| s(v, "kind") == "material" && s(v, "name") == "Lime vinyl"),
        _ => false,
    };
    ensure!(
        ok,
        "{case}: rim {rim}, {:?} · {:?}, shader {}, {keys} keys, map {fabric:?}, {} dialogs, menu {:?}, {:?}",
        asset,
        app.fields.tab,
        p.surface_name(&mat.shader),
        app.dialogs.len(),
        app.menu.as_ref().map(|m| &m.title),
        app.alert
    );
    Ok(())
}
