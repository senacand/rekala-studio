// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn proposal(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("make proposal", check),
        Wait,
        Run("proposal ready", check),
        Shot("review"),
        Move(1238., 188.),
        Press(1238., 188., true),
        Press(1238., 188., false),
        Wait,
        Shot("review-wide"),
        simple(egui::Key::Escape),
        Wait,
        Run("pending comparison", check),
        Wait,
        Run("proposal ready", check),
        Move(1230., 807.),
        Press(1230., 807., true),
        Press(1230., 807., false),
        Wait,
        Run("draft applied", check),
        Shot("review-applied"),
        cmd(egui::Key::Z),
        Wait,
        Run("undo draft", check),
    ]);
}

pub(super) fn scripts(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("show assets", gallery::check),
        Wait,
        Run("new script", check),
        Wait,
        Wait,
        Shot("create-look"),
        Move(946., 374.),
        Press(946., 374., true),
        Press(946., 374., false),
        Move(730., 478.),
        Press(730., 478., true),
        Press(730., 478., false),
        Text("Studio Sample"),
        Wait,
        Shot("create-script"),
        simple(egui::Key::Enter),
        Wait,
        Run("review sample", check),
        Wait,
        Shot("python"),
        Move(1005., 483.),
        Press(1005., 483., true),
        Press(1005., 483., false),
        Wait,
        Shot("code"),
        Run("view sample", check),
        simple(egui::Key::Escape),
        Wait,
        Run("sample pending", check),
        simple(egui::Key::Enter),
        Wait,
        Run("sample pending", check),
        // The first review starts unchecked. Focus it without enabling it.
        simple(egui::Key::ArrowDown),
        Wait,
        Shot("python-off"),
        Move(957., 560.),
        Press(957., 560., true),
        Press(957., 560., false),
        Wait,
        Run("sample pending", check),
        simple(egui::Key::Space),
        Move(954., 562.),
        Press(954., 562., true),
        Press(954., 562., false),
        Wait,
        Run("sample allowed", check),
        Run("review sample", check),
        Wait,
        Shot("scripts-manage"),
        simple(egui::Key::ArrowDown),
        simple(egui::Key::Space),
        Move(964., 560.),
        Press(964., 560., true),
        Press(964., 560., false),
        Wait,
        Run("sample off", check),
    ]);
}

pub(super) fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    match test {
        "new script" => app.dispatch(Action::NewScript)?,
        "review sample" => {
            ensure!(
                app.dialogs.is_empty()
                    && app
                        .e
                        .project
                        .assets
                        .iter()
                        .any(|a| s(a, "path") == "Assets/Scripts/Studio Sample.py"),
                "New Python source is missing"
            );
            app.dispatch(Action::ReviewScripts)?;
        }
        "view sample" => ensure!(
            matches!(app.dialogs.last(), Some(Dialog::SourceCode(..))),
            "Missing script source"
        ),
        "sample pending" | "sample allowed" | "sample off" => {
            let doc = &app.e.project;
            let sample = doc
                .assets
                .iter()
                .find(|a| s(a, "path") == "Assets/Scripts/Studio Sample.py")
                .context("Missing sample")?;
            ensure!(
                doc.grants.allowed(&app.e.root, sample) == (test == "sample allowed"),
                "{test} wrong script permissions"
            );
            ensure!(
                matches!(app.dialogs.last(), Some(Dialog::Scripts(_))) == (test == "sample pending"),
                "{test} wrong permission sheet state"
            );
        }
        "make proposal" => {
            let gpu = app.preview.gpu();
            app.connection.session.call(
                &mut app.e,
                &serde_json::json!({"op":"get_context"}),
                &gpu,
                &mut app.job,
            )?;
            let read = app.connection.session.call(
                &mut app.e,
                &serde_json::json!({"op":"read_scene","mode":"compact"}),
                &gpu,
                &mut app.job,
            )?;
            let doc = &read["document"];
            let layer = app
                .e
                .scene()?
                .layers
                .iter()
                .find(|q| q.kind == "text")
                .context("Missing title")?;
            let change = serde_json::json!({"op":"propose_scene","title":"Animate the title","revision":app.e.revision,
                            "document":{"base":doc["base"],"source":doc["source"],"version":doc["version"],
                            "output":{"values":{"r":0.104,"g":0.153,"b":0.322}},
                            "layers":[{"id":layer.id,"text":"JULI","values":{"width":1.25,"height":0.31,"weight":900},
                                "keys":{"y":[[0,-0.4,"back"],[48,0.05],[149,0.05]]}},
                                {"new":"line","kind":"solid","name":"Underline","values":{"y":-0.12,"width":0.76,"height":0.021,"r":1.0,"g":0.42,"b":0.28},"keys":{"width":[[0,0.01],[32,0.01,"smooth"],[55,0.76]]}}]}});
            app.connection
                .session
                .call(&mut app.e, &change, &gpu, &mut app.job)?;
            app.dispatch(Action::ReviewProposal)?;
        }
        "proposal ready" => {
            let Some(Dialog::Review(draft)) = app.dialogs.last() else {
                bail!("No draft to review")
            };
            if !draft.status()? {
                ensure!(qa.wait_time() < Duration::from_secs(15), "Review timed out");
                qa.queue.push_front(Step::Run("proposal ready", check));
            }
        }
        "pending comparison" => {
            ensure!(
                app.dialogs.is_empty() && app.e.proposal.is_some(),
                "Escape should leave changes pending"
            );
            app.dispatch(Action::ReviewProposal)?;
        }
        "draft applied" | "undo draft" => {
            let applied = test == "draft applied";
            let sc = app.e.scene()?;
            ensure!(
                app.dialogs.is_empty()
                    && app.e.proposal.is_none()
                    && sc.layers.iter().any(|l| l.caption() == "JULI") == applied
                    && sc.layers.iter().any(|l| l.name == "Underline") == applied,
                "{test}: wrong proposal or history state"
            );
        }

        _ => bail!("Unknown review step {test}"),
    }
    Ok(())
}
