// SPDX-License-Identifier: MPL-2.0
//! Exercise the real picker completion, watcher, Asset Inspector and confirmation
//! controls with a disposable source. Never change the provided test movie.
use super::*;
use rekala_studio::media::MediaState;

pub(super) fn exercise(q: &mut VecDeque<Step>) {
    use Step::*;
    q.extend([
        Run("link original", check),
        Run("linked", check),
        Move(106., 194.),
        Press(106., 194., true),
        Press(106., 194., false),
        Wait,
        Shot("linked-video"),
        Run("move source", check),
        Run("offline badge", check),
        Wait,
        Shot("video-offline"),
        Run("restore source", check),
        Run("online again", check),
        Run("change file", check),
        Run("changed badge", check),
        Wait,
        Shot("video-changed"),
        Move(1281., 264.),
        Press(1281., 264., true),
        Press(1281., 264., false),
        Run("review", check),
        Wait,
        Shot("video-review"),
        simple(egui::Key::Escape),
        Wait,
        Run("decline", check),
        Move(1281., 264.),
        Press(1281., 264., true),
        Press(1281., 264., false),
        Run("review", check),
        Wait,
        Move(873., 562.),
        Press(873., 562., true),
        Press(873., 562., false),
        Run("replacement", check),
        Wait,
        Shot("video-replaced"),
        Run("collect", check),
        Wait,
        Shot("video-collect"),
        Move(874., 500.),
        Press(874., 500., true),
        Press(874., 500., false),
        Run("collected", check),
        Wait,
        Shot("video-collected"),
    ]);
    super::recovery::exercise(q);
}
fn check(qa: &mut Exercise, app: &mut App, test: &'static str) -> Result<()> {
    let original = qa.root.join("Camera video.mp4");
    let moved = qa.root.join("Moved video.mp4");
    let transfer = &app.connection.session.imports;
    ensure!(transfer.state != "failed", "{}", transfer.failure);
    let id = app
        .e
        .project
        .assets
        .iter()
        .find(|v| s(v, "kind") == "video")
        .map(|v| s(v, "id").to_owned())
        .unwrap_or_default();
    let status = app.watcher.state(&id);
    let control = || matches!(app.dialogs.last(), Some(Dialog::ReplaceFile(..)));
    let wait = match test {
        "linked" | "replacement" | "collected" => transfer.active(),
        "offline badge" => status != MediaState::Offline,
        "changed badge" => status != MediaState::Changed,
        "online again" => status != MediaState::Ready,
        "review" => {
            !control()
                || transfer
                    .review()
                    .is_some_and(|review| app.tiles.replacement(&transfer.ticket, review).is_none())
        }
        _ => false,
    };
    if wait {
        ensure!(
            qa.wait_time() < Duration::from_secs(15),
            "Timed out at {test}: {} / {status:?}",
            transfer.state
        );
        qa.queue.push_front(Step::Run(test, check));
        return Ok(());
    }
    if matches!(test, "move source" | "change file")
        && let Err(err) = std::fs::rename(&original, &moved)
    {
        if err.raw_os_error() == Some(32) && qa.wait_time() < Duration::from_secs(10) {
            qa.queue.push_front(Step::Run(test, check));
            return Ok(());
        }
        return Err(err.into());
    }
    match test {
        "link original" => {
            let movie = app.launch.exercise_media.as_ref().context("Need a video")?;
            std::fs::copy(movie, &original)?;
            app.e.create(&qa.root, "Linked video")?;
            app.switched();
            app.e.video_import = media::VideoImport::Link;
            app.import_files(vec![original])?;
        }
        "linked" => {
            ensure!(
                app.e.project.asset(&id).is_some_and(media::links::external),
                "Expected a link"
            );
            app.e.insert_footage(&id, Some(0))?;
            app.e.save()?;
            app.dispatch(Action::Browse(Tab::Assets))?;
        }
        "move source" => {
            ensure!(app.fields.asset.is_some(), "Select the source for review");
        }
        "restore source" => std::fs::rename(moved, original)?,
        "change file" => {
            let new = qa.root.join("Replacement.mp4");
            let output = media::ffmpeg()?
                .args([
                    "-f",
                    "lavfi",
                    "-i",
                    "color=c=blue:s=320x240:d=1:r=25",
                    "-an",
                    "-c:v",
                    "mpeg4",
                    "-n",
                ])
                .arg(&new)
                .output()?;
            ensure!(output.status.success(), "Create the replacement movie");

            std::fs::rename(new, &original)?;
        }
        "review" => ensure!(
            transfer
                .review()
                .is_some_and(|r| r.new.frames == 60 && r.old.frames == 360 && r.missing_streams > 0),
            "Show duration and stream warnings"
        ),
        "decline" => ensure!(
            !control() && !app.e.dirty() && transfer.state == "cancelled",
            "Escape must keep the original link"
        ),
        "replacement" => ensure!(
            app.e
                .project
                .asset(&id)
                .is_some_and(|v| int(v, "frames", 0) == 60)
                && app
                    .e
                    .scene()?
                    .layers
                    .iter()
                    .any(|l| l.asset == id && l.length == 360),
            "Keep clip length when replacing footage"
        ),
        "collect" => app.dispatch(Action::CollectVideos)?,
        "collected" => {
            let a = app.e.project.asset(&id).context("Missing collected video")?;
            ensure!(
                !media::links::external(a)
                    && app
                        .e
                        .project
                        .asset_file(&app.e.root, a)?
                        .starts_with(app.e.root.canonicalize()?)
                    && original.is_file(),
                "Collect keeps the original and uses project media"
            );
            app.e.save()?;
        }
        "changed badge" | "offline badge" | "online again" => (),
        _ => bail!("Unknown link test"),
    }
    Ok(())
}
