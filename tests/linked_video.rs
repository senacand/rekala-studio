// SPDX-License-Identifier: MPL-2.0
//! Exercise the same live worker, project serialization, editor transactions and
//! export pipeline as the desktop. Each test creates its own disposable video.
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    audio,
    editor::Editor,
    export::{Job, Spec},
    gpu::Gpu,
    library::Imports,
    media::{self, MediaState, VideoImport, links},
    model::*,
    packages::{self, Bundle, Choice, Transfers},
};
use serde_json::Value;
use std::{
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn editor(parent: &Path) -> Result<Editor> {
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.create(parent, "Movie")?;
    Ok(e)
}

fn footage(file: &Path, sound: bool) -> Result<()> {
    let mut command = media::ffmpeg()?;
    let input = if sound {
        "color=c=blue:s=160x90:r=30:d=2"
    } else {
        "color=c=orange:s=96x54:r=25:d=1"
    };
    command.args(["-f", "lavfi", "-i", input]);
    if sound {
        command.args([
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=2",
            "-c:a",
            "aac",
        ]);
    }
    let out = command
        .args(["-threads", "1", "-c:v", "mpeg4", "-n"])
        .arg(file)
        .output()?;
    ensure!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    Ok(())
}

fn wait(mut task: impl FnMut() -> bool) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(50);
    while task() {
        ensure!(Instant::now() < deadline, "Media job timed out");
        std::thread::sleep(Duration::from_millis(8));
    }
    Ok(())
}

fn poll(q: &mut Imports, e: &mut Editor, state: &str) -> Result<()> {
    wait(|| {
        q.poll(e);
        q.active() && q.review().is_none()
    })?;
    ensure!(
        q.state == state,
        "Expected {state}, got {}. {}",
        q.state,
        q.failure
    );
    Ok(())
}

fn entry<'a>(e: &'a Editor, id: &str) -> Result<&'a Value> {
    e.project.asset(id).context("Missing video asset")
}
fn status(e: &Editor, id: &str) -> Result<MediaState> {
    Ok(e.project.media_state(&e.root, entry(e, id)?))
}

#[test]
#[ignore = "Uses FFmpeg and FFprobe"]
fn link_reopen_move_review_accept_and_collect() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let path = dir.join("take.mp4");
    footage(&path, true)?;
    let mut e = editor(dir)?;
    assert_eq!(e.video_import, VideoImport::Link);
    let mut q = Imports::default();
    q.start(&e, vec![path.clone(), path.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Expected video")?.clone();
    assert_eq!(q.ids, [id.clone(), id.clone()]);
    let asset = entry(&e, &id)?;
    assert!(links::external(asset));
    assert!(s(asset, "hash").is_empty());
    assert!(!asset.as_object().context("Video")?.contains_key("path"));
    assert_eq!(e.project.asset_file(&e.root, asset)?, path.canonicalize()?);
    let clip = e.insert_footage(&id, Some(36))?;
    let other = e.insert_footage(&id, Some(180))?;
    ensure!(e.scene()?.ticks >= 300, "The second drop was truncated");
    e.save()?;
    let root = e.root.clone();
    let saved = fs::read_to_string(e.file.as_ref().context("Project file")?)?;
    assert!(
        !saved.contains(
            dir.file_name()
                .context("Parent folder")?
                .to_str()
                .context("Test path")?
        )
    );
    assert!(!root.join("Assets/Video/take.mp4").exists());
    e.open(&root)?;
    assert_eq!(status(&e, &id)?, MediaState::Ready);
    let moved = dir.join("moved");
    fs::create_dir(&moved)?;
    let relocated = moved.join("take.mp4");
    fs::rename(&path, &relocated)?;
    assert_eq!(status(&e, &id)?, MediaState::Offline);
    q.find_missing(&e, moved)?;
    poll(&mut q, &mut e, "done")?;
    assert_eq!(status(&e, &id)?, MediaState::Ready);
    fs::rename(&relocated, &path)?;
    footage(&relocated, false)?;
    assert_eq!(status(&e, &id)?, MediaState::Changed);
    q.collect(&e, None)?;
    poll(&mut q, &mut e, "failed")?;
    let t = q.relink(&e, &id, relocated.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    let review = q.review().context("Review")?;
    assert_eq!((review.old.width, review.new.width, review.uses), (160, 96, 2));
    assert!(q.confirm("wrong-ticket").is_err());
    q.cancel(&t)?;
    assert_eq!(status(&e, &id)?, MediaState::Changed);
    let t = q.relink(&e, &id, relocated.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    q.confirm(&t)?;
    poll(&mut q, &mut e, "done")?;
    for (layer, start) in [(clip, 36), (other, 180)] {
        let row = e.scene()?.layer(&layer).context("Missing cut")?;
        assert_eq!((row.start, row.length), (start, 120));
        assert_eq!(row.asset, id);
        assert!(!audio::has_audio(&e.project, row));
        assert!(row.video_tick(start + 100, 60) < 60);
    }
    assert_eq!(status(&e, &id)?, MediaState::Ready);
    q.collect(&e, None)?;
    poll(&mut q, &mut e, "done")?;
    let file = e.project.asset_file(&root, entry(&e, &id)?)?;
    assert!(file.starts_with(root.canonicalize()?.join("Assets/Video")));
    assert_eq!(media::digest(&file)?, media::digest(&relocated)?);
    e.undo()?;
    assert_eq!(
        e.project.asset_file(&root, entry(&e, &id)?)?,
        relocated.canonicalize()?
    );
    e.redo()?;
    fs::remove_file(relocated)?;
    e.save()?;
    e.open(&root)?;
    assert_eq!(e.project.asset_file(&root, entry(&e, &id)?)?, file);
    assert!(!links::external(entry(&e, &id)?));
    Ok(())
}

#[test]
#[ignore = "Uses FFmpeg and FFprobe"]
fn review_is_bound_to_a_specific_replacement() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let mut e = editor(temp.path())?;
    let path = temp.path().join("before.mp4");
    let after = temp.path().join("after.mp4");
    footage(&path, true)?;
    footage(&after, false)?;
    let mut q = Imports::default();
    q.start(&e, vec![path.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Original asset")?.clone();
    e.save()?;
    let t = q.relink(&e, &id, path.clone())?;
    poll(&mut q, &mut e, "done")?;
    assert!(
        !e.dirty(),
        "Reloading the same video should leave the document untouched"
    );
    let review = q.relink(&e, &id, after.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    assert!(q.confirm(&t).is_err());
    fs::copy(&path, &after)?;
    q.confirm(&review)?;
    poll(&mut q, &mut e, "failed")?;
    assert!(!e.dirty());
    assert_eq!(
        e.project.asset_file(&e.root, entry(&e, &id)?)?,
        path.canonicalize()?
    );
    let fake = temp.path().join("bad.py");
    fs::write(&fake, b"# script\n")?;
    q.relink(&e, &id, fake)?;
    poll(&mut q, &mut e, "failed")?;
    assert!(!e.dirty());
    Ok(())
}

#[test]
#[ignore = "Uses FFmpeg and FFprobe"]
fn old_relative_copy_survives_moving_the_project() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let source = dir.join("original.mp4");
    footage(&source, true)?;
    let mut e = editor(dir)?;
    e.video_import = VideoImport::Copy;
    let mut q = Imports::default();
    q.start(&e, vec![source.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Managed video")?.clone();
    let rel = s(entry(&e, &id)?, "path").to_owned();
    assert!(rel.starts_with("Assets/Video/"));
    assert_eq!(s(entry(&e, &id)?, "hash"), media::digest(&source)?);
    fs::remove_file(&source)?;
    e.insert_footage(&id, Some(0))?;
    e.edit("Simulate an earlier import", |doc, _, _| {
        let asset = doc
            .assets
            .iter_mut()
            .find(|a| s(a, "id") == id)
            .context("Video")?;
        let fields = Arc::make_mut(asset).as_object_mut().context("Fields")?;
        fields.remove("videoSample");
        fields.remove("videoStamp");
        Ok(())
    })?;
    e.save()?;
    let moved = dir.join("Moved");
    fs::rename(&e.root, &moved)?;
    e.open(&moved)?;
    let asset = entry(&e, &id)?;
    e.project.verify_managed(&e.root, asset)?;
    assert_eq!(
        e.project.asset_file(&e.root, asset)?,
        moved.join(&rel).canonicalize()?
    );
    assert_eq!(status(&e, &id)?, MediaState::Ready);
    assert!(!e.dirty());
    fs::rename(moved.join(&rel), &source)?;
    footage(&moved.join(&rel), false)?;
    e.project.verify_managed(&e.root, asset)?;
    assert_eq!(status(&e, &id)?, MediaState::Changed);
    q.relink(&e, &id, source)?;
    poll(&mut q, &mut e, "done")?;
    assert_eq!(status(&e, &id)?, MediaState::Ready);
    Ok(())
}

#[test]
#[ignore = "Uses FFmpeg and FFprobe"]
fn collect_does_not_overwrite_or_merge_distinct_sources() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut e = editor(dir)?;
    fs::create_dir(dir.join("B"))?;
    let a = dir.join("shot.mp4");
    let b = dir.join("B/shot.mp4");
    footage(&a, true)?;
    footage(&b, false)?;
    let mut q = Imports::default();
    q.start(&e, vec![a.clone(), b.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let ids = q.ids.clone();
    assert_ne!(ids[0], ids[1]);
    let backup = dir.join("B/other.mp4");
    fs::rename(&b, &backup)?;
    q.collect(&e, None)?;
    poll(&mut q, &mut e, "failed")?;
    for id in &ids {
        assert!(links::external(entry(&e, id)?));
    }
    fs::rename(backup, &b)?;
    q.collect(&e, None)?;
    poll(&mut q, &mut e, "done")?;
    for (file, id) in [a, b].iter().zip(&ids) {
        let meta = entry(&e, id)?;
        let copy = e.project.asset_file(&e.root, meta)?;
        assert!(!links::external(meta));
        assert_ne!(copy, file.canonicalize()?);
        assert_eq!(media::digest(&copy)?, media::digest(file)?);
    }
    Ok(())
}

#[test]
#[ignore = "Uses FFmpeg and FFprobe"]
fn package_includes_linked_video_without_a_local_locator() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut e = editor(dir)?;
    let path = dir.join("scene.mp4");
    footage(&path, true)?;
    let hash = media::digest(&path)?;
    let mut q = Imports::default();
    q.start(&e, vec![path.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Linked video")?.clone();
    e.insert_footage(&id, Some(0))?;
    let selected = Choice {
        sources: vec![e.focus.source.clone()],
        assets: vec![],
    };
    let bundle = Bundle::from_project(&e.project, &e.root, &selected, &e.lib)?;
    let file = dir.join("Clips.rekalapackage");
    let mut jobs = Transfers::default();
    jobs.launch_export(&e, bundle, file.clone())?;
    wait(|| {
        jobs.poll(&mut e);
        jobs.active()
    })?;
    assert_eq!(jobs.result["state"], "done", "{}", jobs.result);
    assert!(links::external(entry(&e, &id)?));
    fs::remove_file(path)?;
    let mut dest = Editor::empty(e.lib.clone());
    dest.create(dir, "Imported")?;
    let index = packages::inspect(&file, &Choice::default(), &dest.lib)?;
    jobs.launch_import(&dest, index, file)?;
    wait(|| {
        jobs.poll(&mut dest);
        jobs.active()
    })?;
    assert_eq!(jobs.result["state"], "done", "{}", jobs.result);
    let new = jobs.result["assets"][&id]
        .as_str()
        .context("Missing video mapping")?;
    let media = entry(&dest, new)?;
    assert!(!links::external(media));
    assert_eq!(s(media, "hash"), hash);
    assert_eq!(media::digest(&dest.project.asset_file(&dest.root, media)?)?, hash);
    assert_eq!(status(&dest, new)?, MediaState::Ready);
    Ok(())
}

#[test]
#[ignore = "Uses FFmpeg, FFprobe and GPU"]
fn offline_video_blocks_only_exports_which_use_it() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut e = editor(dir)?;
    let path = dir.join("film.mp4");
    footage(&path, false)?;
    let mut q = Imports::default();
    q.start(&e, vec![path.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Linked video")?.clone();
    e.insert_footage(&id, Some(12))?;
    fs::rename(&path, dir.join("moved.mp4"))?;
    let gpu = Gpu::headless()?;
    let mut job = Job::default();
    for (first, image) in [(0, true), (24, true), (24, false)] {
        let out = dir.join(format!("output-{first}.{}", if image { "png" } else { "mp4" }));
        let spec = Spec {
            scene: e.focus.source.clone(),
            path: out.clone(),
            first,
            last: first + 2,
            size: [160, 90],
            rate: 30,
            encoder: "libx264".into(),
            audio: false,
            stems: false,
            audio_source: None,
            image,
            replacement: None,
            quality: 75,
        };
        job.launch(e.project.clone(), e.root.clone(), gpu.clone(), spec)?;
        wait(|| job.status().running)?;
        if first == 0 {
            ensure!(out.is_file(), "{}", job.status().error);
        } else {
            assert!(!out.exists());
            let error = job.status().error;
            ensure!(
                error.contains("film") && error.contains("Relink"),
                "Expected source diagnosis. Got {error}"
            );
        }
    }
    Ok(())
}

#[test]
fn missing_image_can_be_repaired_or_replaced_with_review() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let x = temp.path().join("graphic.png");
    let y = temp.path().join("new.png");
    image::RgbaImage::new(96, 64).save(&x)?;
    image::RgbaImage::new(64, 64).save(&y)?;
    let mut e = editor(temp.path())?;
    let mut q = Imports::default();
    q.start(&e, vec![x.clone()])?;
    poll(&mut q, &mut e, "done")?;
    let id = q.ids.first().context("Expected an image")?.clone();
    let old = e.project.asset_file(&e.root, entry(&e, &id)?)?;
    let clip = e.place_asset(&id, 0, false)?;
    e.save()?;
    fs::remove_file(&old)?;
    let ask = q.relink(&e, &id, y.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    assert_eq!(q.review().context("Review")?.kind, "image");
    assert!(!e.root.join("Assets/Images/new.png").exists());
    q.cancel(&ask)?;
    q.find_missing(&e, temp.path().to_owned())?;
    poll(&mut q, &mut e, "done")?;
    assert_eq!(media::digest(&old)?, media::digest(&x)?);
    let ticket = q.relink(&e, &id, y.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    q.confirm(&ticket)?;
    poll(&mut q, &mut e, "done")?;
    let file = e.project.asset_file(&e.root, entry(&e, &id)?)?;
    assert!(file.starts_with(e.root.canonicalize()?));
    assert_eq!(media::digest(&file)?, media::digest(&y)?);
    assert_eq!(s(entry(&e, &id)?, "name"), "graphic");
    assert_eq!(e.scene()?.layer(&clip).context("Same layer")?.asset, id);
    e.undo()?;
    assert_eq!(e.project.asset_file(&e.root, entry(&e, &id)?)?, old);
    Ok(())
}
#[test]
fn recovering_a_script_never_approves_new_code() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut e = editor(tmp.path())?;
    let root = e.root.clone();
    let code = tmp.path().join("Overlay.py");
    let body = "# rekala: {\"kind\":\"2d\",\"parameters\":[]}\n";
    fs::write(&code, body)?;
    let id = e.edit("Script", |p, _, _| p.import_asset(&code, &root))?;
    let before = entry(&e, &id)?.clone();
    let file = e.project.asset_file(&root, &before)?;
    e.project.grants.approve(&root, &before)?;
    fs::remove_file(&file)?;
    assert_eq!(e.project.media_state(&root, &before), MediaState::Offline);
    assert!(e.project.grants.withdraw_changed(&root, &before));
    fs::write(&code, format!("{body}# Updated controls\n"))?;
    let mut q = Imports::default();
    q.find_missing(&e, tmp.path().into())?;
    poll(&mut q, &mut e, "failed")?;
    assert!(!file.exists());
    let ticket = q.relink(&e, &id, code.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    assert!(!file.exists());
    q.confirm(&ticket)?;
    poll(&mut q, &mut e, "done")?;
    let current = entry(&e, &id)?;
    assert!(rekala_studio::extensions::scripted(current));
    assert_ne!(current["hash"], before["hash"]);
    assert_eq!(current["hash"], media::digest(&code)?);
    assert_eq!(e.project.asset_file(&root, current)?, file);
    assert!(!e.project.grants.allowed(&root, current));
    assert!(rekala_studio::extensions::check(&e.project, &root, current).is_err());
    assert_eq!(e.project.media_state(&root, current), MediaState::Ready);
    fs::write(file, body)?;
    assert_eq!(e.project.media_state(&root, current), MediaState::Changed);
    Ok(())
}
#[test]
fn a_managed_image_changed_in_place_can_be_reviewed_and_keeps_its_id() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let mut e = editor(temp.path())?;
    let root = e.root.clone();
    let image = temp.path().join("frame.png");
    image::RgbaImage::new(128, 96).save(&image)?;
    let id = e.edit("Image", |p, _, _| p.import_asset(&image, &root))?;
    let old = entry(&e, &id)?.clone();
    let file = e.project.asset_file(&root, &old)?;
    e.project.verify_managed(&root, &old)?;
    assert_eq!(e.project.media_state(&root, &old), MediaState::Ready);
    image::RgbaImage::new(64, 96).save(&file)?;
    e.project.verify_managed(&root, &old)?;
    assert_eq!(e.project.media_state(&root, &old), MediaState::Changed);
    assert!(e.project.asset_file(&root, &old).is_err());
    let mut q = Imports::default();
    let ticket = q.relink(&e, &id, file.clone())?;
    poll(&mut q, &mut e, "confirm")?;
    q.confirm(&ticket)?;
    poll(&mut q, &mut e, "done")?;
    let updated = entry(&e, &id)?;
    assert_eq!(e.project.media_state(&root, updated), MediaState::Ready);
    assert_eq!(e.project.asset_file(&root, updated)?, file);
    assert_eq!(updated["width"], 64);
    e.undo()?;
    assert_eq!(e.project.media_state(&root, entry(&e, &id)?), MediaState::Changed);
    Ok(())
}
