// SPDX-License-Identifier: MPL-2.0
//! Drive the real media recovery sheet. Native file pickers stop at the same
//! asynchronous boundary as the production action, using only QA files.
use super::*;
use std::fs;

pub(super) fn exercise(q: &mut VecDeque<Step>) {
    use Step::*;
    let click = |x, y| [Move(x, y), Press(x, y, true), Press(x, y, false), Wait];
    q.extend([
        Run("open missing project", check),
        Run("three issues", check),
        Wait,
        Shot("media-issues"),
    ]);
    q.extend(click(877., 350.));
    q.extend([
        Run("replacement thumbnail", check),
        Wait,
        Shot("media-compare"),
        simple(egui::Key::Escape),
        Wait,
        Run("back to list", check),
    ]);
    q.extend(click(877., 350.));
    q.extend([Run("replacement thumbnail", check), Wait]);
    q.extend(click(861., 563.));
    q.extend([
        Run("two issues", check),
        Wait,
        Shot("media-remaining"),
        simple(egui::Key::Escape),
        Wait,
        Run("dismissed", check),
        Shot("media-indicator"),
    ]);
    q.extend(click(1053., 26.));
    q.extend([Run("back to list", check)]);
    q.extend(click(485., 295.));
    q.extend([
        Text("overlay.png"),
        Wait,
        Shot("media-search"),
        Key(egui::Key::A, ctrl()),
        simple(egui::Key::Backspace),
        Wait,
        Run("choose folder", check),
        Run("one issue", check),
        Wait,
        Shot("media-partial"),
        Run("choose image", check),
        Run("all fixed", check),
        Wait,
        Shot("media-restored"),
    ]);
    q.extend(click(1000., 654.));
    // The film exercise runs at 1440 × 900. Preferences has a different
    // height on Windows, where it contains the updates row.
    let height = dialogs::settings::Settings::height(900.);
    let top = (900. - height) * 0.46;
    let copy = top + 124.;
    let apply = top + height - 35.;
    q.extend([Run("settings", check), Wait]);
    q.extend(click(950., copy));
    q.extend([
        simple(egui::Key::Escape),
        Wait,
        Run("setting unchanged", check),
        Run("settings", check),
        Wait,
    ]);
    q.extend(click(950., copy));
    q.extend([Shot("input-copy")]);
    q.extend(click(952., apply));
    q.extend([
        Run("use copy", check),
        Run("copy completed", check),
        Run("saved image changed", check),
        Run("image changed on open", check),
        Wait,
        Shot("media-changed-still"),
        simple(egui::Key::Escape),
        Wait,
        Run("large project", check),
        Run("scrollable", check),
        Wait,
        Shot("media-long"),
        Wheel(651., 449., 0., -5., Modifiers::NONE),
        Wait,
        Wait,
        Shot("media-scrolled"),
        simple(egui::Key::Escape),
        Wait,
        Run("recovered session", check),
    ]);
}

fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    let q = &app.connection.session.imports;
    ensure!(q.state != "failed", "{} · {}", test, q.failure);
    let count = app.watcher.count();
    let list = matches!(app.dialogs.last(), Some(Dialog::MediaIssues(_)));
    let waiting = match test {
        "image changed on open" => !list || count != 1,
        "scrollable" => !list || count != 12,
        "three issues" => !list || count != 3,
        "two issues" => q.active() || !list || count != 2,
        "one issue" => q.active() || !list || count != 1,
        "all fixed" => q.active() || !list || count != 0,
        "replacement thumbnail" => {
            !matches!(app.dialogs.last(), Some(Dialog::ReplaceFile(..)))
                || q.review()
                    .is_none_or(|change| app.tiles.replacement(&q.ticket, change).is_none())
        }
        "copy completed" => q.active(),
        _ => false,
    };
    if waiting {
        ensure!(
            qa.wait_time() < Duration::from_secs(6),
            "At {test} got {count} issues, list={list}, transfer={}",
            q.state
        );
        qa.queue.push_front(Step::Run(test, check));
        return Ok(());
    }
    let folder = qa.root.join("Originals");
    let art = qa.root.join("Overlay.png");
    match test {
        "saved image changed" => {
            app.e.create(&qa.root, "Changed image")?;
            let root = app.e.root.clone();
            let id = app
                .e
                .edit("Import artwork", |p, _, _| p.import_asset(&art, &root))?;
            app.e.save()?;
            let image = app.e.project.asset(&id).context("Expected imported artwork")?;
            let path = app.e.project.asset_file(&root, image)?;
            image::RgbaImage::new(116, 92).save(&path)?;
            app.e.open(&root)?;
            app.switched();
        }
        "large project" => {
            app.e.create(&qa.root, "Moved art")?;
            let root = app.e.root.clone();
            app.e.edit("Set up long list", |p, _, _| {
                for i in 1..=12 {
                    let file = qa.root.join(format!("Backdrop {i:02}.png"));
                    image::RgbaImage::from_pixel(64, 64, image::Rgba([i, 14, 41, 255])).save(&file)?;
                    p.import_asset(&file, &root)?;
                }
                Ok(())
            })?;
            app.e.save()?;
            fs::rename(root.join("Assets/Images"), root.join("Moved"))?;
            app.e.open(&root)?;
            app.switched();
        }
        "recovered session" => {
            ensure!(
                app.dialogs.is_empty() && count == 12,
                "Expected twelve pending files"
            );
            app.e.open(&qa.root.join("Reconnect"))?;
            app.switched();
        }
        "open missing project" => {
            let video = qa.root.join("Camera video.mp4");
            let folder_image = folder.join("Title.png");
            fs::create_dir(&folder)?;
            image::RgbaImage::from_pixel(96, 64, image::Rgba([200, 40, 10, 255])).save(&folder_image)?;
            image::RgbaImage::from_pixel(64, 96, image::Rgba([10, 40, 200, 255])).save(&art)?;
            app.e.create(&qa.root, "Reconnect")?;
            let root = app.e.root.clone();
            let clip = app.e.edit("Set up recovery", |p, _, _| {
                let id = p.import_media(&video, &root, media::VideoImport::Link)?;
                p.import_asset(&folder_image, &root)?;
                p.import_asset(&art, &root)?;
                Ok(id)
            })?;
            app.e.insert_footage(&clip, Some(0))?;
            app.e.save()?;
            for name in ["Title.png", "Overlay.png"] {
                fs::rename(
                    root.join("Assets/Images").join(name),
                    qa.root.join(format!("offline-{name}")),
                )?;
            }
            fs::rename(&video, qa.root.join("original-short.mp4"))?;
            fs::copy(
                app.launch.exercise_media.as_ref().context("Expected movie")?,
                &video,
            )?;
            app.e.open(&root)?;
            app.switched();
        }
        "back to list" => ensure!(list, "Expected media list"),
        "dismissed" => ensure!(app.dialogs.is_empty() && count == 2, "Expected badge only"),
        "choose folder" => {
            app.connection.session.imports.find_missing(&app.e, folder)?;
        }
        "choose image" => {
            let asset = app
                .e
                .project
                .assets
                .iter()
                .find(|v| s(v, "name") == "Overlay")
                .context("Missing overlay")?;
            app.connection
                .session
                .imports
                .relink(&app.e, s(asset, "id"), art)?;
        }
        "all fixed" => {
            ensure!(list && app.e.dirty(), "Save the repairs");
            app.e.save()?;
        }
        "settings" => {
            ensure!(app.dialogs.is_empty(), "Close the recovery sheet");
            app.dispatch(Action::Prefs)?;
        }
        "setting unchanged" => ensure!(
            app.e.video_import == media::VideoImport::Link,
            "Cancel changed preference"
        ),
        "use copy" => {
            ensure!(
                app.prefs.copy_videos && app.e.video_import == media::VideoImport::Copy,
                "Apply Copy"
            );
            app.import_files(vec![qa.root.join("original-short.mp4")])?;
        }
        "copy completed" => {
            let copy = app.e.project.assets.last().context("New video")?;
            ensure!(
                s(copy, "kind") == "video"
                    && s(copy, "path").starts_with("Assets/Video/")
                    && app.e.project.assets.iter().any(|v| media::links::external(v)),
                "Changing the preference should affect new imports only"
            );
            app.e.save()?;
        }
        _ => (),
    }
    Ok(())
}
