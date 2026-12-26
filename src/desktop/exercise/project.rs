// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn lifecycle(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Wait,
        Wait,
        Shot("start"),
        Press(208., 26., true),
        Press(208., 26., false),
        Expect("file"),
        simple(egui::Key::ArrowRight),
        Expect("edit"),
        simple(egui::Key::Escape),
        Expect("no menu"),
        cmd(egui::Key::T),
        Expect("title"),
        cmd(egui::Key::A),
        Text("Summer"),
        simple(egui::Key::Enter),
        Text("Drive"),
        Expect("multiline"),
        simple(egui::Key::Escape),
        Wait,
        cmd(egui::Key::J),
        Expect("jump"),
        cmd(egui::Key::A),
        Text("00:02:10"),
        simple(egui::Key::Enter),
        Expect("time"),
        simple(egui::Key::B),
        Expect("beat"),
        Key(egui::Key::P, shift()),
        Text("beat markers"),
        simple(egui::Key::Enter),
        Expect("beats dialog"),
        Shot("beats"),
        Press(600., 398., true),
        Press(600., 398., false),
        Wait,
        Expect("beat source"),
        Shot("beat-audio"),
        simple(egui::Key::Escape),
        Wait,
        Expect("beats dialog"),
        Press(720., 339., true),
        Press(720., 339., false),
        Wait,
        Shot("beat-grid"),
        simple(egui::Key::Escape),
        Wait,
        cmd(egui::Key::S),
        Expect("saved"),
        Key(egui::Key::P, shift()),
        Text("rectangle"),
        simple(egui::Key::Enter),
        Expect("added"),
        Checkpoint,
        Shot("title"),
        Fault,
        Wait,
        Expect("interrupted"),
        Shot("recovery"),
        Press(554., 493., true),
        Press(554., 493., false),
        Wait,
        Shot("recovery-details"),
        simple(egui::Key::Escape),
        Wait,
        Expect("returned"),
        Key(egui::Key::P, shift()),
        Text("last error"),
        simple(egui::Key::Enter),
        Wait,
        Expect("last error"),
        Shot("last-error"),
        simple(egui::Key::Escape),
        Wait,
        Close,
        Expect("unsaved"),
        Shot("warning"),
        simple(egui::Key::Escape),
        Expect("cancelled"),
        cmd(egui::Key::Z),
        Expect("undo"),
        cmd(egui::Key::Y),
        Expect("redo"),
        Checkpoint,
        cmd(egui::Key::S),
        Expect("saved"),
        Keys,
        Key(egui::Key::P, shift()),
        Text("keyframe easing"),
        simple(egui::Key::Enter),
        Expect("easing"),
        Shot("easing"),
        simple(egui::Key::Escape),
        Expect("escape easing"),
        Key(egui::Key::P, shift()),
        Text("keyframe easing"),
        simple(egui::Key::Enter),
        Expect("easing"),
        Move(751., 437.),
        Press(751., 437., true),
        Move(711., 391.),
        Move(657., 354.),
        Press(657., 354., false),
        Shot("custom"),
        Press(1030., 675., true),
        Press(1030., 675., false),
        Expect("applied"),
        cmd(egui::Key::Z),
        Expect("undo curve"),
        cmd(egui::Key::W),
        Expect("closed"),
        Shot("welcome"),
        Run("project folder", check),
        cmd(egui::Key::N),
        Wait,
        Text("Occupied"),
        Wait,
        Shot("occupied"),
        simple(egui::Key::Enter),
        Run("occupied blocked", check),
        cmd(egui::Key::A),
        Text("Daybreak"),
        Wait,
        Shot("new-project"),
        simple(egui::Key::Enter),
        Wait,
        Run("new project", check),
        Key(egui::Key::P, shift()),
        Text("daybreak example"),
        simple(egui::Key::Enter),
        Wait,
        Wait,
        Run("demo scene", check),
        Shot("daybreak"),
        cmd(egui::Key::Z),
        Wait,
        Run("demo undone", check),
        Run("project choice", check),
        Wait,
        Shot("chooser"),
        Text("second"),
        Wait,
        simple(egui::Key::Enter),
        Wait,
        Run("opened second", check),
        cmd(egui::Key::W),
        Wait,
        Expect("closed"),
    ]);
}

pub(super) fn first_clip(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Wait,
        Run("empty overview", check),
        Shot("project-empty"),
        Move(672., 406.),
        Press(672., 406., true),
        Press(672., 406., false),
        Wait,
        Shot("first-scene"),
        simple(egui::Key::Enter),
        Wait,
        Run("started", check),
        Shot("first-auto"),
        cmd(egui::Key::Z),
        Wait,
        Run("empty overview", check),
        Run("make drop", check),
        Move(755., 742.),
        Wait,
        DropClip,
        Wait,
        Run("dropped", check),
        Shot("dropped-clip"),
        Run("undo first drop", check),
        Wait,
        Run("empty overview", check),
        Run("blank", check),
        Wait,
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "empty overview" => {
            ensure!(app.at_overview(), "The empty project shows an editable source")
        }
        "started" => {
            let first = app.e.scene()?;
            ensure!(
                !app.at_overview()
                    && first.ticks == 300
                    && b(&first.meta, "autoDuration")
                    && app.e.project.sources.len() == 1
                    && first.name == "Main scene",
                "New scene should claim the initial timeline and follow edits"
            );
        }
        "make drop" => {
            let ok = mv_studio_2::media::ffmpeg()?
                .args([
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=320x180:duration=1.5:rate=30",
                    "-c:v",
                    "mpeg4",
                    "-q:v",
                    "4",
                ])
                .arg(qa.root.join("source.mp4"))
                .status()?;
            ensure!(ok.success(), "Could not write the test clip");
        }
        "dropped" => {
            let import = &app.connection.session.imports;
            if import.active() {
                ensure!(qa.wait_time() < Duration::from_secs(15), "Import stalled");
                qa.queue.push_front(Step::Run("dropped", check));
            } else {
                let sc = app.e.scene()?;
                ensure!(
                    sc.ticks == 90
                        && sc
                            .layers
                            .iter()
                            .any(|l| l.kind == "video" && l.length == 90 && l.start == 0),
                    "Video drop should start editing and fit the timeline to its 90 ticks. Got {} / {} / {}",
                    sc.ticks,
                    sc.layers.len(),
                    import.failure
                );
            }
        }
        "undo first drop" => {
            app.e.undo()?;
            app.e.undo()?;
            app.fields.asset = None;
            app.e.note.clear();
        }
        "pause monitor" => app.dispatch(Action::ToggleLive)?,
        "window edit" => {
            app.dispatch(Action::Add(kinds::SOLID))?;
            app.e.edit("Rename", |p, f, _| {
                p.source_mut(&f.source)?.layer_mut(f.primary())?.name = "Kept changes".into();
                Ok(())
            })?;
            app.recovery.checkpoint(&app.e)?;
        }
        "discard blocked" => {
            ensure!(
                !app.quit && app.e.dirty() && app.recovery.path().is_some_and(Path::exists),
                "A locked journal lost edits"
            );
            ensure!(
                app.alert
                    .as_ref()
                    .is_some_and(|(m, error, _)| *error && m.contains("recovery")),
                "The locked recovery error was not shown"
            );
        }
        "window folders" => {
            app.prefs.projects = app.e.root.clone();
        }
        "picked folder" => {
            let Some(Dialog::New(create)) = app.dialogs.last() else {
                bail!("Lost the new project dialog")
            };
            ensure!(
                create.parent.canonicalize()? == app.e.root.canonicalize()?,
                "Location changed after cancellation"
            );
        }
        "return to folder" => {
            app.dispatch(Action::Close)?;
            app.prefs.projects = qa.root.join("Desktop check").canonicalize()?;
        }
        "opened native folder" => ensure!(
            app.e.is_open() && app.e.root.canonicalize()? == qa.root.join("Desktop check").canonicalize()?,
            "Folder picker did not open the requested project"
        ),
        "project folder" => {
            app.prefs.projects = qa.root.canonicalize()?;
            let occupied = app.prefs.projects.join("Occupied");
            std::fs::create_dir(&occupied)?;
            std::fs::write(occupied.join("keep.txt"), "existing file")?;
            std::fs::create_dir(app.prefs.projects.join("Daybreak"))?;
            app.tracks.snap = false;
        }
        "occupied blocked" => ensure!(
            !app.e.is_open() && matches!(app.dialogs.last(), Some(Dialog::New(_))),
            "Creation was not blocked"
        ),
        "new project" => ensure!(
            app.e.project.title == "Daybreak" && app.e.root.ends_with("Daybreak") && !app.tracks.snap,
            "Failed to create or retain preferences, title {} root {:?} snap {}",
            app.e.project.title,
            app.e.root,
            app.tracks.snap
        ),
        "project choice" => {
            let path = app.e.file.as_ref().context("Project missing")?;
            std::fs::copy(path, path.with_file_name("Second take.mvstudio"))?;
            app.pending(Pending::Open(app.e.root.clone()))?;
        }
        "opened second" => {
            ensure!(
                app.e
                    .file
                    .as_ref()
                    .is_some_and(|p| p.ends_with("Second take.mvstudio")),
                "Filter did not open the chosen project"
            );
            app.tracks.snap = true;
        }
        "demo scene" => ensure!(
            app.e
                .project
                .sources
                .iter()
                .any(|s| s.name == "At sunrise" && s.ticks == 360 && s.layers.len() > 6),
            "No editable example"
        ),
        "demo undone" => ensure!(
            app.e.project.sources.iter().all(|s| s.name != "At sunrise") && !app.e.dirty(),
            "Undo left part of the example behind"
        ),
        "blank" => {
            app.e.edit("Format", |p, f, _| {
                p.width = 1080;
                p.height = 1920;
                p.rate = 29970;
                let sc = p.source_mut(&f.source)?;
                sc.name = "First scene".into();
                sc.resize(150)?;
                Ok(())
            })?;
            app.e.save()?;
        }

        _ => bail!("Unknown project step {test}"),
    }
    Ok(())
}
