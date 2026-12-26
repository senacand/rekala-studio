// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use rekala_studio::{
    animation::Key,
    audio::{mix_mut, settings},
    editor::Editor,
    keyframes::KeyEdit,
    model::*,
    timeline::KeyRef,
};
use serde_json::json;
use std::{collections::BTreeSet, sync::Arc};

#[test]
fn copied_clip_keeps_its_own_sound_and_fx() -> Result<()> {
    let mut p = Project::blank("Test");
    let lib = Catalog::load()?;
    let from = p.add_source(&lib, "First", false, 600)?;
    let to = p.add_source(&lib, "Second", false, 600)?;
    let mut l = lib.create("video", "Picture", 120)?;
    let mut a = lib.create("audio", "Sound", 120)?;
    let v_id = l.id.clone();
    let a_id = a.id.clone();
    mix_mut(&mut a)["link"] = json!(v_id);
    mix_mut(&mut l)["link"] = json!(a_id);
    let fx = lib.effect(
        s(lib.all("effects").first().context("Effects")?, "id"),
        &l.id,
        600,
    )?;
    {
        let scene = p.source_mut(&from)?;
        scene.insert(a);
        scene.insert(l);
        scene.insert(fx);
    }
    let clip = p.copy_rows(&from, std::slice::from_ref(&v_id))?;
    assert_eq!(clip.layers.len(), 3);
    let remapped = p.paste_rows(&to, &clip, Some(25), false)?;
    let a = remapped.get(&a_id).context("Audio was not copied")?;
    let v = remapped.get(&v_id).context("Picture was not copied")?;
    let sc = p.source(&to).context("Scene")?;
    assert_eq!(s(settings(sc.layer(a).context("Audio")?), "link"), v);
    assert_eq!(sc.layer(a).context("Audio")?.start, 25);
    assert!(sc.layers.iter().any(|l| l.effect() && l.owner == *v));
    let tails = p.split(&to, std::slice::from_ref(v), 75)?;
    assert_eq!(tails.len(), 2);
    for k in &tails {
        let (_, row) = p.find(k).context("Missing right half")?;
        assert!(tails.iter().any(|id| id == s(settings(row), "link")));
        if row.kind == "video" {
            assert!(
                p.source(&to)
                    .context("Scene")?
                    .layers
                    .iter()
                    .any(|fx| fx.effect() && fx.owner == *k)
            );
        }
    }
    p.source_mut(&to)?.remove_layers(std::slice::from_ref(v))?;
    assert!(p.find(a).is_none());
    assert!(p.find(&v_id).is_some());
    p.validate()
}
#[test]
fn shared_set_and_independent_copy() -> Result<()> {
    let mut p = Project::blank("Test");
    let lib = Catalog::load()?;
    let root = p.add_source(&lib, "First", false, 180)?;
    let mut r = lib.create("cube", "Block", 120)?;
    let id = r.id.clone();
    r.prop_mut("x")?.track.put(Key::new(15, 1.))?;
    r.shift(25)?;
    p.source_mut(&root)?.insert(r);
    let (sid, layer) = p.extract(&lib, &root, std::slice::from_ref(&id), "Reusable", true, false)?;
    assert_eq!(p.find(&id).context("Missing cube")?.1.v("x", 15, 0.), 1.);
    let clip = p.copy_rows(&root, std::slice::from_ref(&layer))?;
    // 75 + 120 extends past the fixed out point. The same paste must
    // succeed once the destination follows its content.
    let prior = p.clone();
    assert!(p.paste_rows(&root, &clip, Some(75), true).is_err());
    assert_eq!(p, prior);
    std::sync::Arc::make_mut(&mut p.source_mut(&root)?.meta)["autoDuration"] = serde_json::json!(true);
    let second = p.paste_rows(&root, &clip, Some(75), true)?;
    assert_eq!(p.source(&root).context("destination")?.ticks, 195);
    assert_eq!(
        p.find(second.get(&layer).context("Placement")?)
            .context("Missing Set")?
            .1
            .source,
        sid
    );
    assert!(p.remove_source(&sid).is_err());
    let independent = p.duplicate_source(&sid, "Other")?;
    assert!(p.source(&independent).is_some_and(|sc| sc.layer(&id).is_none()));
    p.validate()
}
#[test]
fn key_multiedit_rolls_back_conflicts_and_preserves_easing() -> Result<()> {
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.file = Some("test.rekala".into());
    e.add_source("Animated", false, 180)?;
    let id = e.add("cube", "Block", "", "", 0)?;
    e.edit("Keys", |p, f, _| {
        let l = p.source_mut(&f.source)?.layer_mut(&id)?;
        for (t, v) in [(0, 1.), (10, 3.), (20, 5.)] {
            l.prop_mut("x")?.set(t, v, true)?;
        }
        Ok(())
    })?;
    let keys = [0, 10]
        .into_iter()
        .map(|time| KeyRef {
            layer: id.clone(),
            property: "x".into(),
            time,
        })
        .collect::<BTreeSet<_>>();
    let old = e.project.clone();
    assert!(e.edit_keys(keys.clone(), KeyEdit::Move(10)).is_err());
    assert_eq!(old, e.project);
    e.edit_keys(keys.clone(), KeyEdit::Offset(2.))?;
    e.edit_keys(keys.clone(), KeyEdit::Ease("bezier(0.23,0,0.26,1)".into()))?;
    let l = e.current().context("Layer")?;
    assert_eq!((l.v("x", 0, 0.), l.v("x", 10, 0.)), (3., 5.));
    e.seek(6);
    let current = e.current().context("Layer")?.v("x", 6, 0.);
    e.edit("Freeze", |p, f, _| {
        p.source_mut(&f.source)?.layer_mut(&id)?.freeze("x", f.time)
    })?;
    assert_eq!(e.current().context("Layer")?.v("x", 24, 0.), current);
    e.undo()?;
    assert_eq!(
        e.current()
            .and_then(|l| l.prop("x"))
            .context("Track")?
            .track
            .keys
            .len(),
        3
    );
    Ok(())
}

#[test]
fn picture_audio_and_back_share_the_trimmed_placement_clock() -> Result<()> {
    use rekala_studio::{
        audio::playback_origin,
        scope::{Scope, outer_frame},
    };
    let lib = Arc::new(Catalog::load()?);
    let mut e = Editor::empty(lib.clone());
    e.file = Some("nested.rekala".into());
    let mut p = Project::blank("Preview");
    let parent = p.add_source(&lib, "Program", false, 480)?;
    let child = p.add_source(&lib, "Product", false, 300)?;
    let inner = p.add_source(&lib, "Screen", false, 240)?;
    let mut clip = lib.create("scene", "Nested", 480)?;
    clip.source = child.clone();
    clip.start = 110;
    clip.length = 80;
    clip.offset = 20.;
    let clip_id = clip.id.clone();
    p.source_mut(&parent)?.insert(clip);
    let mut screen = lib.create("cube", "Monitor", 300)?;
    screen.source = inner.clone();
    screen.offset = 10.;
    screen.start = 18;
    screen.length = 240;
    screen.meta_mut()["sceneTexture"] = json!(true);
    screen.meta_mut()["textureStart"] = json!(35);
    screen.meta_mut()["textureDuration"] = json!(120);
    let screen_id = screen.id.clone();
    p.source_mut(&child)?.insert(screen);
    e.project = Arc::new(p);
    e.open_source(&parent, None)?;
    e.seek(140);
    e.open_source(&child, Some(&clip_id))?;
    assert_eq!(e.focus.time, 50);
    e.open_source(&inner, Some(&screen_id))?;
    assert_eq!(e.focus.time, 25);
    let resolve = |e: &Editor| {
        let (scene, tick) = outer_frame(&e.project, &e.focus.source, e.focus.time, &e.focus.parents);
        let result = playback_origin(&e.project, &e.focus);
        assert_eq!((scene, tick), (result.0.as_str(), result.1));
        result
    };
    assert_eq!(resolve(&e), (parent.clone(), 140));
    let q = Scope::current(&e)?;
    assert_eq!((q.first, q.last, q.local(140)), (125, 189, 25));
    let mut song = lib.create("audio", "Music", 480)?;
    song.asset = "song".into();
    mix_mut(&mut song)["guide"] = json!(true);
    Arc::make_mut(&mut e.project).source_mut(&parent)?.insert(song);
    let (_, origin) =
        rekala_studio::audio::guide(&e.project, &e.focus).context("Guide missing from mapped Scene")?;
    assert_eq!(origin, 115);
    e.seek(9);
    assert_eq!(resolve(&e), (inner.clone(), 9));
    e.seek(74);
    assert_eq!(resolve(&e), (parent, 189));
    e.seek(75);
    assert_eq!(resolve(&e), (child, 100));
    e.seek(130);
    assert_eq!(resolve(&e), (inner, 130));
    e.seek(20);
    e.back()?;
    assert_eq!(e.focus.time, 45);
    e.back()?;
    assert_eq!(e.focus.time, 135);
    Ok(())
}

#[test]
fn fit_duration_uses_source_time_and_keeps_review_notes() -> Result<()> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Durations");
    let main = p.add_source(&lib, "Parent", false, 600)?;
    let child = p.add_source(&lib, "Source", false, 240)?;
    let mut placement = lib.create("scene", "Window", 240)?;
    placement.length = 45;
    placement.start = 390;
    placement.offset = 30.;
    placement.source = child.clone();
    placement.repeat = false;
    p.source_mut(&main)?.insert(placement);
    Arc::make_mut(&mut p.meta)["marks"] = json!([{"frame":510,"timeline":""},{"frame":50,"timeline":child}]);
    assert_eq!(p.fit_source(&main)?, 511);
    assert_eq!(p.fit_source(&child)?, 75);
    p.set_duration(&main, 550, false)?;
    p.auto_lengths()?;
    assert_eq!(p.source(&main).context("parent")?.ticks, 550);
    p.set_duration(&main, 550, true)?;
    p.auto_lengths()?;
    assert_eq!(p.source(&main).context("parent")?.ticks, 511);
    Ok(())
}

#[test]
fn reverse_slow_motion_and_linked_in_points() -> Result<()> {
    use rekala_studio::clips::MediaEdit;
    let mut p = Project::blank("Retiming");
    let lib = Catalog::load()?;
    let sid = p.add_source(&lib, "Picture", false, 600)?;
    for (id, n) in [("picture", 120), ("sound", 480)] {
        p.assets.push(Arc::new(
            json!({"id":id,"frames":n,"path":format!("Assets/{id}.mov")}),
        ));
    }
    let mut video = lib.create("video", "A", 120)?;
    video.asset = "picture".into();
    let id = video.id.clone();
    p.source_mut(&sid)?.insert(video);
    p.media_edit(&sid, &id, MediaEdit::Reverse)?;
    for speed in [-0.5, -2., -0.25, 1., -1., -0.4, 1.] {
        p.media_edit(&sid, &id, MediaEdit::Speed(speed))?;
        let r = p.find(&id).context("clip")?.1;
        assert_eq!(r.length, (120. / speed.abs()).round() as i32);
        for t in 0..r.length {
            let source = if speed < 0. { r.length - 1 - t } else { t };
            assert!((r.layer_time(t) - f64::from(source) * speed.abs()).abs() < 1e-5);
        }
    }
    let mut sound = lib.create("audio", "External audio", 154)?;
    sound.asset = "sound".into();
    sound.offset = 71.;
    sound.start = 20;
    let a = sound.id.clone();
    mix_mut(&mut sound)["link"] = json!(id);
    p.source_mut(&sid)?.insert(sound);
    p.media_edit(
        &sid,
        &id,
        MediaEdit::Timing {
            first: 6,
            duration: 100,
            media_in: 4.,
            speed: 1.,
            repeat: false,
        },
    )?;
    let r = p.find(&a).context("Linked audio")?.1;
    assert_eq!((r.start, r.length, r.offset), (26, 134, 75.));
    Ok(())
}

#[test]
fn loop_button_and_explicit_trim_have_distinct_endpoints() -> Result<()> {
    use rekala_studio::clips::MediaEdit;
    let mut p = Project::blank("Clip timing");
    let lib = Catalog::load()?;
    let sid = p.add_source(&lib, "Scene", false, 600)?;
    for (kind, speed, offset, playable) in [("audio", 1., 17., 103), ("video", -0.5, 27., 55)] {
        let mut l = lib.create(kind, kind, 30)?;
        let id = l.id.clone();
        l.start = 200;
        l.offset = offset;
        l.speed = speed;
        l.asset = format!("source-{kind}");
        p.assets
            .push(Arc::new(json!({"id":l.asset,"kind":kind,"frames":120})));
        p.source_mut(&sid)?.insert(l);
        let get = |p: &Project| -> Result<(i32, i32, bool)> {
            let r = p
                .source(&sid)
                .and_then(|sc| sc.layer(&id))
                .context("Timeline clip")?;
            Ok((r.start, r.length, r.repeat))
        };
        p.media_edit(&sid, &id, MediaEdit::RepeatWithinTrim(true))?;
        assert_eq!(get(&p)?, (200, 30, true));
        p.media_edit(&sid, &id, MediaEdit::Repeat(true))?;
        assert_eq!(get(&p)?, (200, 400, true));
        p.media_edit(&sid, &id, MediaEdit::Repeat(false))?;
        assert_eq!(get(&p)?, (200, playable, false));
        p.media_edit(&sid, &id, MediaEdit::Reset)?;
        assert_eq!(get(&p)?, (200, 120, false));
        p.source_mut(&sid)?.layer_mut(&id)?.start = 567;
        p.media_edit(&sid, &id, MediaEdit::Reset)?;
        assert_eq!(get(&p)?, (567, 33, false));
    }
    Ok(())
}

#[test]
fn starting_a_scene_claims_one_timeline_and_survives_reopen() -> Result<()> {
    use rekala_studio::documents::pristine;
    let temp = tempfile::tempdir()?;
    let mut editor = Editor::empty(Arc::new(Catalog::load()?));
    editor.create(temp.path(), "Blank")?;
    ensure_pristine(&editor)?;
    let initial = editor.scene()?.id.clone();
    assert!(editor.start_scene("   ", None).is_err());
    let id = editor.start_scene("Main scene", None)?;
    assert_eq!(initial, id);
    assert_eq!(editor.scene()?.ticks, 300);
    assert!(b(&editor.scene()?.meta, "autoDuration"));
    assert!(!pristine(&editor.project));
    assert!(editor.start_scene("Another", Some(70)).is_err());
    editor.undo()?;
    ensure_pristine(&editor)?;
    editor.redo()?;
    editor.undo()?;
    editor.start_scene("Main scene", Some(600))?;
    editor.save()?;
    editor.open(&temp.path().join("Blank"))?;
    assert!(!pristine(&editor.project));
    assert!(!b(&editor.scene()?.meta, "autoDuration"));
    editor.create_scene("Another", 180, [720, 1280], None)?;
    assert_eq!(editor.project.sources.len(), 2);
    assert_eq!(editor.scene()?.dimensions(&editor.project), [720, 1280]);
    Ok(())
}
fn ensure_pristine(editor: &Editor) -> Result<()> {
    assert!(rekala_studio::documents::pristine(&editor.project));
    assert_eq!(editor.project.sources.len(), 1);
    assert_eq!(editor.scene()?.layers.len(), 1);
    Ok(())
}
