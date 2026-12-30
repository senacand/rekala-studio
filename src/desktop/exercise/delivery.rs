// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn export(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("delivery dialog", check),
        Wait,
        Shot("ready-replace"),
        Move(981., 727.),
        Press(981., 727., true),
        Press(981., 727., false),
        Wait,
        Run("replacement", check),
        Shot("overwrite"),
        simple(egui::Key::Escape),
        Wait,
        Run("retain original", check),
        Run("export open", check),
        Move(981., 727.),
        Press(981., 727., true),
        Press(981., 727., false),
        Wait,
        Run("replacement", check),
        Move(903., 515.),
        Press(903., 515., true),
        Press(903., 515., false),
        Wait,
        Run("delivery done", check),
        Wait,
        Shot("export-complete"),
        simple(egui::Key::Enter),
        Wait,
        Run("export dismissed", check),
        Run("dialog Keys", settings::check),
        Wait,
        Shot("keyboard"),
        Text("trim"),
        Wait,
        Shot("keyboard-trim"),
        simple(egui::Key::Escape),
        Wait,
        Run("duration form", settings::check),
        Wait,
        Shot("duration"),
        simple(egui::Key::Escape),
        Wait,
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "resolution selected" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Export(o)) if o.plan(&app.e, None)?.size == [540,960]),
            "Resolution choice did not update the open export plan"
        ),
        "fps unchanged" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Export(o)) if o.plan(&app.e, None)?.rate == app.e.project.rate),
            "Escape must leave the export rate unchanged"
        ),
        "child open" => ensure!(
            matches!(app.dialogs.last(),Some(Dialog::Export(o))if o.sub_menu()),
            "Scene list missing"
        ),
        "export open" => ensure!(
            matches!(app.dialogs.last(),Some(Dialog::Export(o))if !o.sub_menu()),
            "Esc dismissed both menus"
        ),
        "delivery dialog" => {
            app.e.volume = 0.;
            app.e.focus.range = Some([0, 11]);
            app.dispatch(Action::Export)?;
            let Some(Dialog::Export(o)) = app.dialogs.last_mut() else {
                bail!("Export menu missing")
            };
            o.file = qa.root.canonicalize()?.join("test-delivery.mp4");
            std::fs::write(&o.file, b"previous take")?;
        }
        "replacement" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::Overwrite(..))),
            "Missing replacement confirmation: {:?}",
            app.alert
        ),
        "retain original" => ensure!(
            std::fs::read(qa.root.join("test-delivery.mp4"))? == b"previous take",
            "Cancel changed the file"
        ),
        "delivery done" => {
            let status = app.job.status();
            if status.running || !app.user_export.is_empty() {
                ensure!(qa.wait_time() < Duration::from_secs(60), "Test export timed out");
                qa.queue.push_front(Step::Run("delivery done", check));
            } else {
                ensure!(
                    matches!(app.dialogs.last(), Some(Dialog::Done(_))),
                    "Completion missing: {} {:?}",
                    status.error,
                    app.alert
                );
                ensure!(
                    status.done == 6
                        && status.width == 1080
                        && status.height == 1920
                        && status.file.metadata()?.len() > 100,
                    "Incorrect range/video size {:?}",
                    status
                );
            }
        }
        "export dismissed" => {
            ensure!(app.dialogs.is_empty(), "Close export result");
            app.e.focus.range = None;
        }

        _ => bail!("Unknown delivery step {test}"),
    }
    Ok(())
}
