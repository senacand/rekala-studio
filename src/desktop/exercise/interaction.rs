// SPDX-License-Identifier: MPL-2.0
//! Exercise uninterrupted pointer moves. A wait between input events would hide
//! starvation when the preview worker takes more than one UI frame.
use super::*;

#[derive(Default)]
pub(super) struct Progress {
    samples: Vec<(Instant, u64)>,
    presented: Vec<(Instant, u64)>,
    world_positions: Vec<(u64, f32)>,
    mismatched_handle: bool,
}
impl Progress {
    pub(super) fn observe(&mut self, app: &App) {
        let now = Instant::now();
        self.samples.push((now, app.e.epoch));
        if app.e.focus.workspace == Workspace::World
            && let Some(row) = app.e.current()
        {
            let tick = app.e.focus.time;
            self.world_positions.push((app.e.epoch, row.xyz(tick).x));
            if let Some(shown) = app.preview.presented_epoch
                && let Some((_, x)) = self.world_positions.iter().find(|(seq, _)| *seq == shown)
                && app
                    .preview
                    .shown_world
                    .as_ref()
                    .and_then(|sc| sc.layer(&row.id))
                    .is_none_or(|l| (l.xyz(tick).x - x).abs() > 1e-5)
            {
                self.mismatched_handle = true;
            }
        }
        if let Some(epoch) = app.preview.presented_epoch
            && self.presented.last().is_none_or(|(_, prev)| epoch != *prev)
        {
            self.presented.push((now, epoch));
        }
    }
    fn finish(&mut self, root: &Path, app: &App, label: &str) -> Result<()> {
        self.observe(app);
        let (start, first) = *self.samples.first().context("No drag samples")?;
        let runtime = start.elapsed().as_secs_f64() * 1000.;
        let mut delay = vec![];
        for (at, epoch) in &self.presented {
            if *epoch != first
                && let Some((submitted, _)) = self.samples.iter().find(|(_, seq)| seq == epoch)
            {
                delay.push(at.duration_since(*submitted).as_secs_f64() * 1000.);
            }
        }
        let changes = self.samples.windows(2).filter(|w| w[0].1 != w[1].1).count();
        delay.sort_by(f64::total_cmp);
        let line = format!(
            "{label} · {changes} changes in {runtime:.0} ms, {} previews during drag, median {:.1} ms, p95 {:.1} ms · {}",
            delay.len(),
            delay.get(delay.len() / 2).copied().unwrap_or_default(),
            delay.get(delay.len() * 95 / 100).copied().unwrap_or_default(),
            app.preview.name
        );
        eprintln!("{line}");
        std::fs::write(root.join(format!("{label}.txt")), &line)?;
        ensure!(app.e.in_gesture() && changes > 15, "No continuous drag: {line}");
        ensure!(
            delay.len() >= 2,
            "The preview stopped during continuous input: {line}"
        );
        ensure!(
            !self.mismatched_handle,
            "The 3D handles detached from the displayed object"
        );
        *self = Self::default();
        Ok(())
    }
}
pub(super) fn input() -> impl Iterator<Item = Step> {
    use Step::*;
    let mut steps = vec![
        Wait,
        Run("interaction setup", check),
        Run("interaction title", check),
        Run("viewer ready", viewer_ready),
        Wait,
        Shot("canvas"),
        Move(730., 331.),
        Expect("canvas object cursor"),
        Move(820., 362.),
        Expect("canvas corner cursor"),
        Move(820., 717.),
        Expect("timeline object cursor"),
        Move(1510., 717.),
        Expect("timeline edge cursor"),
    ];
    for (label, x, y, dx, dy) in [
        ("move", 754., 329., 2., 0.4),
        ("size", 820., 362., 1., 0.5),
        ("world", 790., 330., 2., 0.),
        ("inspector", 1405., 386., 1., 0.),
    ] {
        if label == "world" {
            steps.extend([
                Run("interaction world", check),
                Run("viewer ready", viewer_ready),
                Wait,
                Shot("world-start"),
            ]);
        }
        steps.extend([Move(x, y), Press(x, y, true)]);
        for i in 1..=64 {
            steps.push(Sample(x + dx * i as f32, y + dy * i as f32));
        }
        steps.extend([
            Run(label_for(label), check),
            Press(x + dx * 64., y + dy * 64., false),
            Wait,
            Run("viewer ready", viewer_ready),
            Shot(label),
            Key(egui::Key::Z, ctrl()),
            Wait,
            Run("viewer ready", viewer_ready),
        ]);
    }
    // Cancel a moving drag while a worker might still be drawing its samples.
    steps.extend([
        Move(790., 330.),
        Press(790., 330., true),
        Move(815., 330.),
        Move(838., 330.),
        Run("interaction dragging", check),
        Key(egui::Key::Escape, Modifiers::NONE),
        Move(854., 330.),
        Press(854., 330., false),
        Wait,
        Run("viewer ready", viewer_ready),
        Run("interaction cancelled", check),
    ]);
    // Only the release event contains the final pointer position.
    steps.extend([
        Move(790., 330.),
        Press(790., 330., true),
        Move(808., 330.),
        Press(912., 330., false),
        Wait,
        Run("viewer ready", viewer_ready),
        Run("interaction final", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("viewer ready", viewer_ready),
        Run("interaction cancelled", check),
    ]);
    if std::env::var_os("REKALA_STUDIO_TEST_DRAG_PROJECT").is_none() {
        menus(&mut steps);
        scrub(&mut steps);
    }
    steps.into_iter()
}
fn label_for(label: &str) -> &'static str {
    match label {
        "move" => "interaction move",
        "size" => "interaction size",
        "inspector" => "interaction inspector",
        _ => "interaction axis",
    }
}
fn scrub(steps: &mut Vec<Step>) {
    use Step::*;
    steps.extend([
        Run("scrub setup", check),
        Wait,
        Move(825., 661.),
        Press(825., 661., true),
        Move(890., 661.),
        Run("scrub marker", check),
        Shot("marker-snap"),
        Move(923., 661.),
        Move(899., 661.),
        Press(899., 661., false),
        Run("scrub marker", check),
        // Start on the marker diamond while it sits under the playhead.
        Move(895., 665.),
        Press(895., 665., true),
        Move(815., 661.),
        Move(775., 661.),
        Press(775., 661., false),
        Run("scrub beat", check),
        Move(630., 661.),
        Press(630., 661., true),
        Move(684., 661.),
        Press(684., 661., false),
        Run("scrub edge", check),
        Move(825., 661.),
        AltPress(825., 661., true),
        Move(890., 661.),
        AltPress(890., 661., false),
        Run("scrub free", check),
        Press(825., 661., true),
        Press(825., 661., false),
        Key(egui::Key::N, Modifiers::NONE),
        Wait,
        Move(825., 661.),
        Press(825., 661., true),
        Move(890., 661.),
        Press(890., 661., false),
        Run("scrub free", check),
    ]);
}

fn menus(steps: &mut Vec<Step>) {
    use Step::*;
    let key = |key| Key(key, Modifiers::NONE);
    let click = |x, y| [Move(x, y), Press(x, y, true), Press(x, y, false), Wait];
    steps.extend([
        Run("interaction canvas", check),
        Run("viewer ready", viewer_ready),
    ]);
    for (x, y, target) in [
        (180., 26., "interaction File"),
        (686., 73., "interaction Canvas guides"),
        (1164., 620., "interaction Playback range"),
        (1164., 583., "interaction Preview quality"),
    ] {
        steps.extend(click(x, y));
        steps.push(Run(target, check));
        steps.extend(click(x + 3., y));
        steps.push(Run("interaction closed", check));
    }
    for (x, shot) in [(926., "ruler"), (1480., "ruler-right")] {
        steps.extend([
            Move(x, 659.),
            Right(x, 659., true),
            Right(x, 659., false),
            Wait,
            Run(
                if x < 1000. {
                    "interaction ruler"
                } else {
                    "interaction edge"
                },
                check,
            ),
            Shot(shot),
            key(egui::Key::Escape),
            Wait,
            Run("interaction closed", check),
        ]);
    }
    steps.extend(click(276., 26.));
    steps.extend([
        Run("interaction Add", check),
        Shot("add-menu"),
        Move(438., 157.),
        Wait,
        Run("interaction hover 3D object", check),
        Wait,
        Shot("add-3d"),
    ]);
    // Cross two sibling rows on a diagonal and remain over the open child.
    steps.extend([
        Move(510., 175.),
        Move(550., 209.),
        Move(620., 230.),
        Move(686., 269.),
        Wait,
        Run("interaction 3D object", check),
        // Come back from the child. A normal command should respond to the
        // first pointer sample, well before a new hover delay has elapsed.
        Move(488., 186.),
        Run("interaction row Add/Studio packs", check),
        Shot("back-to-parent"),
        Text("3D object"),
        Wait,
        Run("interaction filtered root", check),
        key(egui::Key::Escape),
        Wait,
        Run("interaction closed", check),
    ]);
    steps.extend(click(276., 26.));
    steps.extend([
        Move(438., 157.),
        Run("interaction hover 3D object", check),
        Wait,
        // Vertical travel over a different arrow closes the old child. The
        // new branch must open without another move or any clicks.
        Move(438., 215.),
        Run("interaction hover 2D layer", check),
        Wait,
        Shot("add-2d"),
    ]);
    steps.extend([
        Text("ellipse"),
        Wait,
        Run("interaction filtered", check),
        key(egui::Key::Escape),
        Wait,
        Run("interaction Add", check),
    ]);
    steps.extend([
        key(egui::Key::ArrowRight),
        Wait,
        Run("interaction Timeline", check),
        key(egui::Key::ArrowLeft),
        Wait,
        Run("interaction Add", check),
    ]);
    steps.extend(click(276., 26.));
    steps.push(Run("interaction closed", check));
    steps.extend(click(276., 26.));
    steps.extend([
        Text("3D object"),
        Wait,
        key(egui::Key::Enter),
        Wait,
        Run("interaction 3D object", check),
        key(egui::Key::Escape),
        Wait,
        Run("interaction filtered root", check),
    ]);
    // A click on the opener dismisses the whole stack.
    steps.extend([key(egui::Key::Enter), Wait, Run("interaction 3D object", check)]);
    steps.extend(click(276., 26.));
    steps.push(Run("interaction closed", check));
    steps.extend(click(276., 26.));
    steps.extend(click(431., 157.));
    steps.extend([
        Run("interaction 3D object", check),
        key(egui::Key::ArrowLeft),
        Wait,
        Run("interaction Add", check),
    ]);
    steps.extend(click(431., 215.));
    steps.push(Run("interaction 2D layer", check));
    steps.extend(click(681., 331.));
    steps.extend([Run("interaction added", check), Key(egui::Key::Z, ctrl()), Wait]);
    steps.extend(click(406., 26.));
    steps.extend([
        Move(556., 186.),
        Run("interaction hover Preview quality", check),
        Wait,
        Move(751., 193.),
        Move(857., 415.),
        Run("interaction hover Preview storage", check),
        Wait,
        Shot("three-levels"),
        // A return to level two keeps level one open. Jumping directly
        // to a different row at level one dismisses both descendants.
        Move(1193., 445.),
        Run("interaction row Preview storage/4 GB", check),
        Move(871., 301.),
        Run("interaction row Preview quality/Full", check),
        Shot("back-one-level"),
        Move(857., 415.),
        Run("interaction hover Preview storage", check),
        Wait,
        Move(1193., 445.),
        Move(538., 213.),
        Run("interaction row View/Live preview", check),
        Shot("back-two-levels"),
        Move(556., 186.),
        Run("interaction hover Preview quality", check),
        Wait,
        Move(857., 415.),
        Run("interaction hover Preview storage", check),
        Wait,
        key(egui::Key::Escape),
        Wait,
        Run("interaction Preview quality", check),
        key(egui::Key::Escape),
        Wait,
        Run("interaction View", check),
        key(egui::Key::Escape),
        Wait,
        Run("interaction closed", check),
    ]);
    steps.extend(click(1164., 583.));
    steps.extend([
        Run("interaction Preview quality", check),
        Move(1207., 486.),
        Run("interaction hover Preview storage", check),
        Wait,
        Shot("storage-left"),
        // The left-facing triangle crosses an ordinary command. Enter
        // the child, return to a different command, then try stopping
        // inside that triangle without issuing another pointer event.
        Move(1154., 517.),
        Run("interaction Preview storage", check),
        Move(976., 571.),
        Run("interaction row Preview storage/24 GB", check),
        Move(1213., 456.),
        Run("interaction row Preview quality/Cache while idle", check),
        Shot("left-return"),
        Move(1207., 486.),
        Run("interaction hover Preview storage", check),
        Wait,
        Move(1154., 517.),
        Run("interaction Preview storage", check),
        Run("interaction hover Preview quality", check),
        Run("interaction row Preview quality/Clear cached frames", check),
        Shot("left-pause"),
        key(egui::Key::Escape),
        Wait,
        Run("interaction closed", check),
    ]);
    // A genuine layer context menu, with an editable command in its child.
    steps.extend([
        Move(488., 767.),
        Right(488., 767., true),
        Right(488., 767., false),
        Wait,
        Run("interaction Block", check),
        Run("interaction point to timing", check),
        Run("interaction hover Layer timing", check),
        Wait,
        Shot("layer-timing"),
        Move(984., 420.),
        Move(600., 395.),
        Run("interaction row Block/Split at playhead", check),
        Shot("layer-parent"),
        Run("interaction point to timing", check),
        Run("interaction hover Layer timing", check),
        Wait,
        Run("interaction trim start", check),
        Wait,
        Run("interaction trimmed", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("interaction restored", check),
    ]);
    // The triangle only protects hover. A deliberate click on a command
    // underneath it must still work before the pause timer expires.
    steps.extend([
        Move(488., 767.),
        Right(488., 767., true),
        Right(488., 767., false),
        Wait,
        Run("interaction point to timing", check),
        Run("interaction hover Layer timing", check),
        Wait,
        Move(760., 424.),
        Run("interaction Layer timing", check),
        Press(760., 424., true),
        Press(760., 424., false),
        Wait,
        Run("interaction trimmed", check),
        Key(egui::Key::Z, ctrl()),
        Wait,
        Run("interaction restored", check),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, case: &'static str) -> Result<()> {
    match case {
        "interaction setup" => {
            if let Some(path) = std::env::var_os("REKALA_STUDIO_TEST_DRAG_PROJECT") {
                app.e.open(Path::new(&path))?;
                app.opened_document();
                if let Ok(source) = std::env::var("REKALA_STUDIO_TEST_DRAG_SCENE") {
                    app.e.open_source(&source, None)?;
                    app.e.seek(0);
                    eprintln!(
                        "Testing {} with {} layers",
                        app.e.scene()?.name,
                        app.e.scene()?.layers.len()
                    );
                } else {
                    app.e.add_source("Interaction", false, 600)?;
                }
            } else {
                app.e.create(&qa.root, "Interaction")?;
                app.switched();
            }
            app.e.add("cube", "Block", "", "", 0)?;
            if !app.e.scene()?.layers.iter().any(|l| l.kind == "camera") {
                app.e.add("camera", "Camera", "", "", 0)?;
            }
        }
        "scrub setup" => {
            app.tracks.snap = true;
            app.e.seek(300);
            app.e.mark("add", "", "Ruler", None)?;
            app.e.edit("Beat", |p, f, _| {
                let sc = p.source_mut(&f.source)?;
                let mut grid = sc.beats();
                grid.ticks = vec![240];
                sc.put_beats(grid)
            })?;
            app.e.add("cube", "Cut", "", "", 200)?;
            app.e.seek(0);
        }
        "scrub marker" | "scrub free" | "scrub beat" | "scrub edge" => {
            let target = match case {
                "scrub marker" => 300,
                "scrub beat" => 240,
                "scrub edge" => 200,
                _ => 298,
            };
            ensure!(
                app.e.focus.time == target && !app.e.focus.playing,
                "{case}: expected {target}, got {}",
                app.e.focus.time
            );
        }
        "interaction title" => {
            if std::env::var_os("REKALA_STUDIO_TEST_FULL_FX").is_some() {
                app.e.quality = MonitorQuality::Full;
                app.preview.idle = false;
                for effect in ["glow", "rainGlass", "smoke", "zoomBlur", "streak", "blur"] {
                    app.e.add_effect("", effect)?;
                }
            }
            app.e.add("text", "First line", "", "", 0)?;
            app.dispatch(Action::SetCaption("Juni".into()))?;
            app.dispatch(Action::Canvas)?;
        }
        "interaction world" => {
            let cube = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|l| l.kind == "cube" && l.name == "Block")
                .context("Block missing")?;
            let id = cube.id.clone();
            let center = cube.xyz(0);
            app.dispatch(Action::World)?;
            app.dispatch(Action::Select(id))?;
            app.e.focus.inspect.target = center;
            app.e.focus.inspect.eye = center + glam::vec3(0., 0., -5.);
        }
        "interaction move" | "interaction size" | "interaction axis" | "interaction inspector" => {
            qa.progress.finish(&qa.root, app, case)?
        }
        "interaction dragging" => ensure!(
            app.e.in_gesture() && app.e.current().is_some_and(|row| row.xyz(0).x.abs() > 0.05),
            "Expected a 3D move"
        ),
        "interaction cancelled" | "interaction final" => {
            let row = app.e.current().context("Lost the selected cube")?;
            let x = row.xyz(0).x;
            let final_move = case == "interaction final";
            ensure!(
                !app.e.in_gesture()
                    && row.kind == "cube"
                    && if final_move { x.abs() > 0.5 } else { x.abs() < 1e-5 },
                "{case}: cube position {x}"
            );
        }
        "interaction canvas" => {
            app.dispatch(Action::Canvas)?;
            app.e.seek(47);
        }
        "interaction point to timing" | "interaction trim start" => {
            let menu = app.menu.as_ref().context("No layer context menu")?;
            let trim = case == "interaction trim start";
            let label = if trim {
                "Trim start to playhead"
            } else {
                "Layer timing"
            };
            let i = menu
                .rows
                .iter()
                .position(|r| r.name == label)
                .with_context(|| format!("Missing {label} on {}", menu.title))?;
            let x = menu.origin.x + 123.;
            let y = menu.origin.y + 53. + i as f32 * 29.;
            if trim {
                ensure!(
                    menu.origin.x > 820.
                        && app.e.current().is_some_and(|l| l.start == 0)
                        && app.e.focus.time == 47,
                    "Hovering a submenu should preserve the selection and playhead"
                );
                qa.queue.push_front(Step::Press(x, y, false));
                qa.queue.push_front(Step::Press(x, y, true));
            }
            qa.queue.push_front(Step::Move(x, y));
        }
        "interaction trimmed" | "interaction restored" => {
            let expected = if case == "interaction trimmed" { 47 } else { 0 };
            ensure!(
                app.menu.is_none()
                    && app
                        .e
                        .current()
                        .is_some_and(|l| l.kind == "cube" && l.start == expected),
                "Expected Block to start at frame {expected}"
            );
        }
        "interaction closed" => ensure!(
            app.menu.is_none(),
            "Still open at step {}: {:?}",
            qa.counter,
            app.menu.as_ref().map(|m| &m.title)
        ),
        "interaction added" => ensure!(
            app.menu.is_none() && app.e.current().is_some_and(|l| l.kind == "ellipse"),
            "Click in submenu didn't add an ellipse"
        ),
        _ => {
            let menu = app
                .menu
                .as_ref()
                .with_context(|| format!("Menu missing for {case} at step {}", qa.counter))?;
            if matches!(case, "interaction ruler" | "interaction edge") {
                let click = if case == "interaction ruler" {
                    926.
                } else {
                    1480. - 342.
                };
                ensure!(
                    menu.title == "Playback range"
                        && (menu.origin.x - click).abs() < 2.
                        && app.e.focus.time == 47,
                    "{case} anchored at {:?}, tick {}",
                    menu.origin,
                    app.e.focus.time
                );
            } else if case == "interaction filtered root" {
                ensure!(
                    menu.title == "Add" && menu.query == "3D object",
                    "Parent query changed on return"
                );
            } else if case == "interaction filtered" {
                ensure!(
                    menu.title == "2D layer" && menu.query == "ellipse",
                    "Wrong search field: {}, {:?}",
                    menu.title,
                    menu.query
                );
            } else if let Some(expected) = case.strip_prefix("interaction row ") {
                let (title, row) = expected.split_once('/').context("Expected menu and row")?;
                let actual = menu.rows.get(menu.selected).map(|entry| entry.name.as_str());
                ensure!(
                    menu.title == title && actual == Some(row),
                    "Expected {expected} immediately, got {} / {actual:?}",
                    menu.title
                );
            } else if let Some(expected) = case.strip_prefix("interaction hover ") {
                if menu.title != expected {
                    ensure!(
                        qa.wait_time() < Duration::from_secs(15),
                        "Hover {expected} failed from {} at {:?}",
                        menu.title,
                        menu.origin
                    );
                    qa.queue.push_front(Step::Run(case, check));
                }
            } else {
                ensure!(
                    case.strip_prefix("interaction ") == Some(&menu.title),
                    "{case}: unexpected {} at {:?}",
                    menu.title,
                    menu.origin
                );
            }
        }
    }
    Ok(())
}
