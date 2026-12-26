// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::timeline::KeyRef;
fn setup() -> Result<Editor> {
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.file = Some("test.rekala".into());
    e.add_source("Main", false, 320)?;
    e.saved = e.project.clone();
    Ok(e)
}
#[test]
fn atomic_undo_and_cancel() -> Result<()> {
    let mut e = setup()?;
    let rev = e.revision;
    let fail: Result<()> = e.edit("Fail", |p, _, _| {
        p.title.clear();
        anyhow::bail!("Test failure")
    });
    assert!(fail.is_err());
    assert!(!e.dirty());
    assert_eq!(e.revision, rev);
    let k = e.add("cube", "", "", "", 0)?;
    assert!(e.dirty());
    e.undo()?;
    assert!(!e.dirty());
    e.redo()?;
    e.begin_gesture("Drag");
    for dx in [2., 3.] {
        e.gesture(|p, f| edit_value(p, f, &k, "x", dx, true, false))?;
    }
    e.finish_gesture()?;
    assert_eq!(e.current().context("cube")?.v("x", 0, 0.), 3.);
    e.undo()?;
    assert_eq!(e.current().context("cube")?.v("x", 0, 0.), 0.);
    Ok(())
}

#[test]
fn gesture_only_presents_samples_from_this_drag() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("cube", "", "", "", 0)?;
    let original = e.project.clone();
    let rev = e.revision;
    let update = |e: &mut Editor, x| e.gesture(|p, f| edit_value(p, f, &id, "x", x, true, false));
    e.epoch = u64::MAX - 1;
    let base = e.epoch;
    e.begin_gesture("Move");
    update(&mut e, 1.)?;
    let a = e.epoch;
    update(&mut e, 1.)?;
    assert_eq!(
        e.epoch, a,
        "Resting on a snapped position should not discard frames"
    );
    update(&mut e, 2.)?;
    assert_eq!(e.epoch, 0);
    assert!(e.gesture_contains(a) && e.gesture_contains(0));
    assert!(!e.gesture_contains(base) && !e.gesture_contains(1));
    e.cancel_gesture();
    assert!(!e.gesture_contains(a));
    assert!(Arc::ptr_eq(&e.project, &original));
    e.begin_gesture("Move");
    update(&mut e, 3.)?;
    assert!(!e.gesture_contains(a));
    e.finish_gesture()?;
    assert!(!e.gesture_contains(e.epoch));
    assert_eq!(e.revision, rev + 1);
    e.undo()?;
    assert!(e.project.same_snapshot(&original));
    Ok(())
}
#[test]
fn drag_checks_invalid_tracks_and_topology_before_display() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("cube", "", "", "", 0)?;
    let old = e.project.clone();
    e.begin_gesture("Transform");
    assert!(
        e.gesture(|p, f| {
            p.source_mut(&f.source)?
                .layer_mut(&id)?
                .prop_mut("x")?
                .track
                .initial = f64::NAN;
            Ok(())
        })
        .is_err()
    );
    assert!(
        e.gesture(|p, f| {
            let layer = p.source_mut(&f.source)?.layer_mut(&id)?;
            layer.kind = "scene".into();
            layer.source = f.source.clone();
            Ok(())
        })
        .is_err()
    );
    assert!(
        e.gesture(|p, f| {
            p.source_mut(&f.source)?.layer_mut(&id)?.length = 0;
            Ok(())
        })
        .is_err()
    );
    assert!(Arc::ptr_eq(&e.project, &old));
    e.finish_gesture()?;
    Ok(())
}

#[test]
fn selected_keys_keep_spacing_at_both_limits() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("solid", "", "", "", 0)?;
    e.edit("Animate", |p, f, _| {
        let l = p.source_mut(&f.source)?.layer_mut(&id)?;
        for (time, value) in [(0, 0.2), (10, 0.8)] {
            l.prop_mut("opacity")?.set(time, value, true)?;
            f.keys.insert(crate::timeline::KeyRef {
                layer: id.clone(),
                property: "opacity".into(),
                time,
            });
        }
        f.time = 5;
        Ok(())
    })?;
    for (relative, delta, a, b) in [
        (true, 0.8, 0.4, 1.),
        (true, -0.8, 0., 0.6),
        (false, 0.45, 0.45, 0.45),
    ] {
        e.edit("Move selected keys", |p, f, _| {
            edit_value(p, f, &id, "opacity", delta, relative, false)
        })?;
        let prop = e
            .scene()?
            .layer(&id)
            .context("Layer")?
            .prop("opacity")
            .context("Opacity")?;
        assert_eq!(prop.track.keys.len(), 2);
        assert!((prop.at(0) - a).abs() < 0.0001 && (prop.at(10) - b).abs() < 0.0001);
    }
    Ok(())
}
#[test]
fn key_copies_preserve_timing_and_never_overwrite() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("cube", "Test", "", "", 0)?;
    for t in [3, 8, 46] {
        e.seek(t);
        e.set_value(&id, "x", t as f64 / 100., true)?;
    }
    e.focus.keys = [3, 8]
        .map(|time| KeyRef {
            layer: id.clone(),
            property: "x".into(),
            time,
        })
        .into_iter()
        .collect();
    e.copy()?;
    e.seek(8);
    e.paste(true)?;
    let frames = |e: &Editor| -> Result<Vec<i32>> {
        Ok(e.scene()?
            .layer(&id)
            .and_then(|l| l.prop("x"))
            .context("Missing property")?
            .track
            .keys
            .iter()
            .map(|k| k.frame)
            .collect())
    };
    assert_eq!(frames(&e)?, [3, 8, 9, 14, 46]);
    let snapshot = e.project.clone();
    let rev = e.revision;
    for t in [41, 319] {
        e.seek(t);
        assert!(e.paste(false).is_err());
        assert_eq!(e.revision, rev);
        assert!(Arc::ptr_eq(&e.project, &snapshot));
    }
    e.seek(210);
    e.paste(false)?;
    assert_eq!(frames(&e)?, [3, 8, 9, 14, 46, 210, 215]);
    Ok(())
}
#[test]
fn effects_target_scene_without_allowing_output_removal() -> Result<()> {
    let mut e = setup()?;
    let id = e.scene()?.output().context("Scene Output")?.id.clone();
    let fx = e.add_effect(&id, "blur")?;
    let sc = e.scene()?;
    assert_eq!(sc.effect_owner(sc.layer(&fx).context("Missing blur")?, 0), id);
    assert!(e.add_effect("deleted-target", "blur").is_err());
    e.focus.select(vec![id]);
    assert!(e.delete().is_err());
    Ok(())
}
#[test]
fn aim_light_preserves_turns_and_pole_heading() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("point", "Lamp", "", "", 0)?;
    e.edit("Aim", |p, f, _| {
        let l = p.source_mut(&f.source)?.layer_mut(&id)?;
        let start = l.xyz(0);
        l.set("ry", 0, 179.)?;
        l.aim_at(0, start + glam::Vec3::new(-0.01, 0., -1.))?;
        assert!((180.0..181.0).contains(&l.v("ry", 0, 0.)));
        assert!(!l.point_light(0));
        let h = l.v("ry", 0, 0.);
        l.aim_at(0, start + glam::Vec3::Y)?;
        assert!((h - l.v("ry", 0, 0.)).abs() < 0.001);
        assert!((l.v("rx", 0, 0.) + 90.).abs() < 0.001);
        assert!(l.aim_at(0, start).is_err());
        Ok(())
    })
}
#[test]
fn mapped_display_cannot_recurse_or_outlast_source() -> Result<()> {
    use crate::screens::ScreenTime;
    let mut e = setup()?;
    let parent = e.focus.source.clone();
    let a = e.add("cube", "Mesh A", "", "", 0)?;
    let child = e.add_source("Child", false, 64)?;
    let b = e.add("cube", "Mesh B", "", "", 0)?;
    e.edit("Display", |p, _, _| {
        p.scene_texture(&parent, &a, Some(&child), Default::default())
    })?;
    assert_eq!(
        e.project
            .source(&parent)
            .and_then(|s| s.layer(&a))
            .context("Screen A")?
            .length,
        64
    );
    let rev = e.revision;
    assert!(
        e.edit("Circular", |p, _, _| p.scene_texture(
            &child,
            &b,
            Some(&parent),
            Default::default()
        ))
        .is_err()
    );
    assert!(
        e.edit("Long", |p, _, _| p.scene_texture(
            &parent,
            &a,
            Some(&child),
            ScreenTime {
                start: 0,
                source_in: 2,
                length: 63
            }
        ))
        .is_err()
    );
    assert_eq!(rev, e.revision);
    e.edit("Remove scene", |p, _, _| {
        p.scene_texture(&parent, &a, None, Default::default())
    })?;
    let row = e
        .project
        .source(&parent)
        .and_then(|s| s.layer(&a))
        .context("Screen A")?;
    assert!(!row.displays_scene() && row.prop("screenUnlit").is_none());
    Ok(())
}
#[test]
fn paste_cross_scene() -> Result<()> {
    let mut e = setup()?;
    e.add("text", "Title", "", "", 0)?;
    e.copy()?;
    e.add_source("Other", false, 100)?;
    e.paste(false)?;
    assert_eq!(e.current().context("title")?.caption(), "Title");
    e.project.validate()
}

#[test]
fn switching_a_source_and_freezing_it_tracks_the_displayed_camera() -> Result<()> {
    let mut e = setup()?;
    let a = e.add("camera", "A", "", "", 0)?;
    let b = e.add("camera", "B", "", "", 0)?;
    let feed = e.add("feed", "Feed", "", &b, 0)?;
    let fx = e.add_effect(&b, "vignette")?;
    let view = |e: &Editor, time: i32, id: &str| -> Result<()> {
        let sc = e.scene()?;
        assert_eq!(
            sc.camera_for(sc.layer(&feed).context("Feed missing")?, time),
            Some(id)
        );
        assert_eq!(
            sc.effect_owner(sc.layer(&fx).context("Effect missing")?, time),
            id
        );
        Ok(())
    };
    view(&e, 0, &b)?;
    for (layer, channel, field) in [(&feed, "source", "feeds"), (&fx, "scope", "targets")] {
        let slot = |e: &Editor, id: &str| -> Result<f64> {
            Ok(arr(&e.scene()?.meta, field)
                .iter()
                .position(|x| x == id)
                .context("Missing destination")? as f64)
        };
        assert_eq!(
            e.scene()?
                .layer(layer)
                .context("Missing layer")?
                .v(channel, 0, -1.),
            slot(&e, &b)?
        );
        e.set_value(layer, channel, slot(&e, &a)?, false)?;
    }
    view(&e, 0, &a)?;
    for (layer, channel, field) in [(&feed, "source", "feeds"), (&fx, "scope", "targets")] {
        e.focus.select(vec![layer.clone()]);
        e.seek(0);
        e.toggle(layer, channel)?;
        e.seek(60);
        let slot = arr(&e.scene()?.meta, field)
            .iter()
            .position(|x| x == &b)
            .context("Missing slot")? as f64;
        e.set_value(layer, channel, slot, false)?;
    }
    view(&e, 0, &a)?;
    view(&e, 60, &b)?;
    e.edit("Freeze current routes", |p, f, _| {
        let sc = p.source_mut(&f.source)?;
        for (layer, k) in [(&feed, "source"), (&fx, "scope")] {
            sc.layer_mut(layer)?.freeze(k, 60)?;
        }
        Ok(())
    })?;
    view(&e, 0, &b)?;
    let (doc, _) = Project::decode(e.project.encode(8)?)?;
    e.project = Arc::new(doc);
    view(&e, 0, &b)?;
    Ok(())
}
#[test]
fn deleting_a_different_camera_preserves_animated_routes() -> Result<()> {
    let mut e = setup()?;
    let a = e.add("camera", "A", "", "", 0)?;
    let b = e.add("camera", "B", "", "", 0)?;
    let c = e.add("camera", "C", "", "", 0)?;
    let feed = e.add("feed", "Feed", "", &b, 0)?;
    let graphic = e.add("solid", "Tag", "", "", 0)?;
    let fx = e.add_effect(&b, "vignette")?;
    e.edit("Switch sources", |p, f, _| {
        let sc = p.source_mut(&f.source)?;
        sc.stack(&graphic, &b, "", 0, 0)?;
        sc.camera_choices();
        sc.layer_mut(&fx)?.owner.clear();
        for (id, key, slots) in [
            (&feed, "source", "feeds"),
            (&graphic, "inCamera", "feeds"),
            (&fx, "scope", "targets"),
        ] {
            for (frame, target) in [(0, &b), (70, &c)] {
                let idx = arr(&sc.meta, slots)
                    .iter()
                    .position(|v| v == target)
                    .context("Missing slot")?;
                sc.layer_mut(id)?.prop_mut(key)?.set(frame, idx as f64, true)?;
            }
        }
        Ok(())
    })?;
    let verify = |p: &Project, src: &str| -> Result<()> {
        let sc = p.source(src).context("Scene")?;
        for (t, want) in [(0, b.as_str()), (70, c.as_str())] {
            for key in [&feed, &graphic] {
                assert_eq!(sc.camera_for(sc.layer(key).context("Layer")?, t), Some(want));
            }
            assert_eq!(sc.effect_owner(sc.layer(&fx).context("Effect")?, t), want);
        }
        Ok(())
    };
    e.focus.select(vec![b.clone()]);
    assert!(e.delete().is_err());
    e.focus.select(vec![a.clone()]);
    e.delete()?;
    verify(&e.project, &e.focus.source)?;
    let (doc, _) = Project::decode(e.project.encode(5)?)?;
    verify(&doc, &e.focus.source)?;
    e.undo()?;
    verify(&e.project, &e.focus.source)?;
    Ok(())
}
#[test]
fn copied_feed_has_matching_camera_across_a_cut() -> Result<()> {
    let mut e = setup()?;
    let cam = e.add("camera", "A", "", "", 0)?;
    let feed = e.add("feed", "Feed", "", &cam, 0)?;
    e.copy()?;
    e.paste(false)?;
    let sc = e.scene()?;
    assert_eq!(sc.layers.iter().filter(|l| l.kind == "camera").count(), 1);
    e.edit("Cut camera", |p, f, _| {
        p.split(&f.source, std::slice::from_ref(&cam), 100)?;
        Ok(())
    })?;
    let sc = e.scene()?;
    let row = sc.layer(&feed).context("feed")?;
    assert_eq!(sc.camera_for(row, 99), Some(cam.as_str()));
    assert_ne!(sc.camera_for(row, 100), Some(cam.as_str()));
    e.focus.select(vec![feed]);
    e.copy()?;
    e.add_source("New Scene", false, 400)?;
    let unrelated = e.add("camera", "Other", "", "", 0)?;
    e.paste(false)?;
    let sc = e.scene()?;
    let row = e.current().context("new feed")?;
    let first = sc.camera_for(row, 0).context("first camera")?;
    let last = sc.camera_for(row, 100).context("last camera")?;
    assert_ne!(first, last);
    for id in [first, last] {
        assert!(id != unrelated && id != cam && sc.layer(id).is_some());
    }
    assert_eq!(sc.layers.iter().filter(|l| l.kind == "camera").count(), 3);
    e.project.validate()
}

#[test]
fn typing_bursts_at_history_limit_keep_unrelated_undo_steps() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("text", "Start", "", "", 0)?;
    for i in 0..history::HISTORY_LIMIT {
        e.edit("Change title", |p, _, _| {
            p.title = format!("Name {i}");
            Ok(())
        })?;
    }
    let initial = e.revision;
    for caption in ["T", "Tw", "Two"] {
        e.type_text(&id, "text", caption)?;
    }
    assert_eq!(e.revision, initial + 3);
    e.undo()?;
    assert_eq!(e.current().context("Title")?.caption(), "Start");
    for _ in 1..history::HISTORY_LIMIT {
        e.undo()?;
    }
    assert!(!e.can_undo());
    assert_eq!(e.project.title, "Name 0");
    Ok(())
}

#[test]
fn automatic_length_uses_the_same_commit_rules_after_a_drag_and_after_a_command() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("text", "Title", "", "", 0)?;
    e.edit("Fit", |p, f, _| {
        p.source_mut(&f.source)?.layer_mut(&id)?.length = 80;
        p.set_duration(&f.source, 320, true)
    })?;
    assert_eq!(e.scene()?.ticks, 80);
    let before = e.project.clone();
    let rev = e.revision;
    let trim = |p: &mut Project, f: &mut Focus| {
        p.edit_timing(
            &f.source,
            std::slice::from_ref(&id),
            crate::timeline::TimingEdit::TrimTo(crate::timeline::Edge::Right, 39),
        )
    };
    e.begin_gesture("Trim");
    e.gesture(trim)?;
    assert_eq!(e.revision, rev);
    e.finish_gesture()?;
    assert_eq!(e.scene()?.ticks, 40);
    assert_eq!(e.revision, rev + 1);
    let drag = e.project.clone();
    e.undo()?;
    assert!(Arc::ptr_eq(&e.project, &before));
    e.edit("Trim", |p, f, _| trim(p, f))?;
    assert!(e.project.same_snapshot(&drag));
    Ok(())
}

#[test]
fn canceled_or_invalid_drag_does_not_commit_or_discard_a_proposal() -> Result<()> {
    let mut e = setup()?;
    let id = e.add("text", "Title", "", "", 0)?;
    e.proposal = Some((
        "review".into(),
        Proposal {
            project: e.project.clone(),
            focus: e.focus.clone(),
            revision: e.revision,
            label: "Review".into(),
            report: Value::Null,
        },
    ));
    let original = e.project.clone();
    let rev = e.revision;
    e.begin_gesture("Assign missing camera");
    e.gesture(|p, f| {
        let track = p.source_mut(&f.source)?.layer_mut(&id)?.prop_mut("inCamera")?;
        track.track.initial = 99.;
        Ok(())
    })?;
    assert!(e.finish_gesture().is_err());
    assert!(!e.in_gesture());
    assert_eq!(e.revision, rev);
    assert!(e.proposal.is_some());
    assert!(Arc::ptr_eq(&original, &e.project));
    e.begin_gesture("Drag");
    e.gesture(|p, f| edit_value(p, f, &id, "x", 1., true, false))?;
    e.cancel_gesture();
    assert_eq!(e.revision, rev);
    assert!(e.proposal.is_some());
    assert!(Arc::ptr_eq(&original, &e.project));
    Ok(())
}

#[test]
fn inspect_and_align_target_the_same_camera() -> Result<()> {
    let mut e = setup()?;
    e.add("camera", "A", "", "", 0)?;
    e.add("camera", "B", "", "", 0)?;
    let mut cams = e.scene()?.layers.iter().filter(|l| l.kind == "camera");
    let first = cams.next().context("First camera")?.id.clone();
    let active = cams.next().context("Second camera")?.id.clone();
    e.set_value(&first, "enabled", 0., false)?;
    e.set_value(&active, "x", 4., false)?;
    e.focus.select(vec![]);
    let revision = e.revision;
    e.inspect_camera()?;
    assert_eq!(e.revision, revision);
    assert!((e.focus.inspect.eye.x - 4.).abs() < 0.001);
    e.focus.inspect.eye.x = 6.;
    e.align_camera()?;
    assert_eq!(e.focus.primary(), active);
    assert_eq!(e.current().context("Camera")?.v("x", 0, 0.), 6.);
    e.undo()?;
    assert_eq!(e.scene()?.layer(&active).context("Camera")?.v("x", 0, 0.), 4.);
    e.focus.select(vec![first.clone()]);
    e.inspect_camera()?;
    e.focus.inspect.eye.x = 7.;
    e.align_camera()?;
    assert_eq!(e.focus.primary(), first);
    Ok(())
}

#[test]
fn number_fields_edit_selected_layers_as_one_undoable_change() -> Result<()> {
    let mut e = setup()?;
    let a = e.add("cube", "A", "", "", 0)?;
    let b = e.add("sphere", "B", "", "", 0)?;
    let locked = e.add("cube", "Locked", "", "", 0)?;
    e.set_value(&a, "x", 1., false)?;
    e.set_value(&b, "x", 2., false)?;
    e.set_value(&locked, "x", 3., false)?;
    e.focus.select(vec![locked.clone()]);
    e.toggle_layer_lock()?;
    e.focus.select(vec![a.clone(), b.clone(), locked.clone()]);
    let values = |e: &Editor| -> Result<Vec<f64>> {
        let scene = e.scene()?;
        [&a, &b, &locked]
            .into_iter()
            .map(|id| {
                let x = scene
                    .layer(id)
                    .context("Object")?
                    .prop("x")
                    .context("Position X")?;
                assert!(x.track.keys.is_empty());
                Ok(x.at(0))
            })
            .collect()
    };
    e.begin_gesture("Drag");
    e.change_selection_value(&a, "x", 1., true)?;
    e.change_selection_value(&a, "x", 2., true)?;
    e.finish_gesture()?;
    assert_eq!(values(&e)?, vec![3., 4., 3.]);
    e.change_selection_value(&a, "x", 6., false)?;
    assert_eq!(values(&e)?, vec![6., 6., 3.]);
    e.undo()?;
    assert_eq!(values(&e)?, vec![3., 4., 3.]);
    e.undo()?;
    assert_eq!(values(&e)?, vec![1., 2., 3.]);
    Ok(())
}

#[test]
fn library_font_uses_the_text_edit_path_and_obeys_locks() -> Result<()> {
    let mut e = setup()?;
    e.edit("Fixture", |p, _, _| {
        p.assets.push(Arc::new(
            json!({"id":"local-font","kind":"font","path":"Assets/Comic.rekalafont"}),
        ));
        p.assets.push(Arc::new(
            json!({"id":"other","kind":"image","path":"Assets/Poster.png"}),
        ));
        Ok(())
    })?;
    for set in [false, true] {
        if set {
            e.add_source("Stage", true, 48)?;
        }
        e.seek(9);
        let original = e.project.clone();
        assert!(e.apply_font("other").is_err());
        assert!(Arc::ptr_eq(&original, &e.project));
        e.apply_font("local-font")?;
        let text = e.current().context("Text is selected")?;
        assert_eq!(text.kind, "text");
        assert_eq!(text.world(), set);
        assert_eq!(text.start, 9);
        assert!(text.bitmap_font(&e.project));
        assert!(text.prop("letterSeed").is_some() && text.prop("wander").is_some());
        let id = text.id.clone();
        e.toggle_layer_lock()?;
        let locked = e.project.clone();
        assert!(e.apply_font("local-font").is_err());
        assert!(Arc::ptr_eq(&locked, &e.project));
        e.undo()?;
        assert_eq!(e.focus.primary(), id);
        e.undo()?;
        assert!(Arc::ptr_eq(&original, &e.project));
    }
    Ok(())
}

#[test]
fn dragging_keys_and_command_edits_preserve_the_same_selection() -> Result<()> {
    use crate::keyframes::KeyEdit;
    let mut e = setup()?;
    let id = e.add("cube", "Subject", "", "", 0)?;
    let mut keys = std::collections::BTreeSet::new();
    for (property, time) in [("x", 10), ("x", 20), ("y", 20)] {
        e.seek(time);
        e.set_value(&id, property, 1., true)?;
        keys.insert(KeyRef {
            layer: id.clone(),
            property: property.into(),
            time,
        });
    }
    e.focus.keys = keys.clone();
    let initial = e.project.clone();
    e.begin_gesture("Move keys");
    e.drag_keys(5, false)?;
    e.drag_keys(-18, false)?;
    e.finish_gesture()?;
    let after = e.project.clone();
    let moved = e.focus.keys.clone();
    assert_eq!(moved.iter().map(|k| k.time).collect::<Vec<_>>(), [0, 10, 10]);
    e.undo()?;
    assert!(e.project.same_snapshot(&initial));
    assert_eq!(e.focus.keys, keys);
    e.edit_keys(keys, KeyEdit::Move(-10))?;
    assert!(e.project.same_snapshot(&after));
    assert_eq!(e.focus.keys, moved);
    let revision = e.revision;
    e.begin_gesture("Copy keys");
    e.drag_keys(5, true)?;
    e.drag_keys(0, true)?;
    e.finish_gesture()?;
    assert_eq!(e.revision, revision);
    assert!(e.project.same_snapshot(&after));
    assert_eq!(e.focus.keys, moved);
    Ok(())
}

#[test]
fn a_single_marked_frame_survives_document_repairs() -> Result<()> {
    let mut e = setup()?;
    e.focus.range = Some([24, 24]);
    e.add("cube", "Test", "", "", 0)?;
    assert_eq!(e.focus.play_range(e.scene()?), [24, 24]);
    e.undo()?;
    assert_eq!(e.focus.play_range(e.scene()?), [24, 24]);
    e.focus.range = Some([200, 120]);
    e.focus.repair(&e.project);
    assert_eq!(e.focus.range, None);
    assert_eq!(e.focus.play_range(e.scene()?), [0, e.scene()?.ticks - 1]);
    Ok(())
}
