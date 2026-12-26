// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use mv_studio_2::{audio, editor::Editor, model::*};
use serde_json::json;
use std::sync::Arc;

fn sample() -> Result<(Project, Catalog)> {
    let lib = Catalog::load()?;
    let mut p = Project::blank("Timing");
    p.add_source(&lib, "My cut", false, 150)?;
    for (name, length) in [("original", 230), ("final", 330), ("short", 75)] {
        p.assets.push(Arc::new(
            json!({"id":name,"name":name,"kind":"audio","frames":length}),
        ));
    }
    Ok((p, lib))
}
#[test]
fn soundtrack_replacement_keeps_animation_and_never_doubles() -> Result<()> {
    let (mut p, c) = sample()?;
    let id = p.set_soundtrack(&c, "original", false)?;
    let row = p.source_mut("main")?.layer_mut(&id)?;
    assert_eq!(row.length, 150);
    row.prop_mut("gainDb")?.set(41, -5., true)?;
    audio::mix_mut(row)["fadeIn"] = json!(30);
    let replaced = p.set_soundtrack(&c, "final", true)?;
    assert_eq!(replaced, id);
    let sc = p.source("main").context("Main")?;
    let row = sc.layer(&id).context("Missing audio")?;
    assert_eq!(sc.layers.iter().filter(|l| l.kind == "audio").count(), 1);
    assert_eq!(sc.ticks, 330);
    assert_eq!(row.asset, "final");
    assert_eq!(row.v("gainDb", 41, 0.), -5.);
    assert_eq!(int(audio::settings(row), "fadeIn", 0), 30);
    assert!(b(audio::settings(row), "guide"));
    p.set_soundtrack(&c, "", false)?;
    assert!(p.source("main").context("Main")?.layer(&id).is_none());
    assert_eq!(p.assets.len(), 3);
    Ok(())
}

#[test]
fn guide_action_is_available_in_the_actual_root_scene() -> Result<()> {
    let (mut project, lib) = sample()?;
    let layer = project.set_soundtrack(&lib, "original", false)?;
    let second = project.add_source(&lib, "Nested", false, 100)?;
    let main = project.source("main").context("Root")?;
    assert_ne!(main.id, "main");
    let song = main.layer(&layer).context("Audio")?;
    assert!(audio::guide_eligible(&project, main, song));
    let other = project.source(&second).context("Nested")?;
    let song_copy = project.create_layer(&lib, other, "audio", "FX", "original", "")?;
    assert!(!audio::guide_eligible(&project, other, &song_copy));
    let camera = lib.create("camera", "Camera", 150)?;
    assert!(!audio::guide_eligible(&project, main, &camera));
    Ok(())
}
#[test]
fn protect_linked_picture_and_review_notes() -> Result<()> {
    let (mut p, c) = sample()?;
    let id = p.set_soundtrack(&c, "original", true)?;
    audio::mix_mut(p.source_mut("main")?.layer_mut(&id)?)["link"] = json!("linked");
    assert!(p.set_soundtrack(&c, "", false).is_err());
    assert!(p.set_soundtrack(&c, "final", true).is_err());
    audio::mix_mut(p.source_mut("main")?.layer_mut(&id)?)["link"] = json!("");
    Arc::make_mut(&mut p.meta)["marks"] = json!([{"frame":51,"selection":id}]);
    assert!(p.set_soundtrack(&c, "", false).is_err());
    assert!(p.source("main").context("Main")?.layer(&id).is_some());
    Ok(())
}
#[test]
fn persisted_root_notes_use_the_main_clock() -> Result<()> {
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.file = Some("test.mvstudio".into());
    let main = e.add_source("Main", false, 320)?;
    e.edit("Pre-existing notes",|p,_,_|{
        Arc::make_mut(&mut p.meta)["marks"]=json!([{"id":"a","timeline":"","frame":25},{"id":"b","timeline":main,"frame":32},{"id":"c","timeline":"main","frame":22}]);
        Ok(())
    })?;
    assert_eq!(e.marks().len(), 3);
    e.mark("rename", "a", "Check at the cue", None)?;
    let key = e.mark("add", "", "Reply", None)?;
    let marks = e.marks();
    assert_eq!(
        s(
            marks.iter().find(|m| s(m, "id") == key).context("Added note")?,
            "timeline"
        ),
        ""
    );
    e.add_source("Different", false, 180)?;
    assert!(e.marks().is_empty());
    Ok(())
}
