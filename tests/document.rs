// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use rekala_studio::{documents::*, model::*};
use serde_json::{Value, json};
use std::path::Path;
fn test_doc() -> Result<Value> {
    let mut d: Value = serde_json::from_str(include_str!("data/duet.json"))?;
    d["version"] = json!(2);
    d["base"] = json!("test");
    Ok(d)
}
#[test]
fn complete_project() -> Result<()> {
    let lib = Catalog::load()?;
    let p = Project::blank("Document");
    let edit = apply(&p, &lib, Path::new("."), &test_doc()?, true)?;
    let p = edit.project;
    assert_eq!(p.sources.len(), 4);
    assert_eq!(p.rate, 30);
    let main = p.source("main").context("Main")?;
    assert_eq!(main.name, "Duet");
    assert_eq!(main.ticks, 240);
    let id = edit.created["sources"]["@bounce"].as_str().context("Set id")?;
    let set = p.source(id).context("Bounce")?;
    assert!(set.is_set);
    let ball = set
        .layer(edit.created["layers"][id]["@ball"].as_str().context("ball id")?)
        .context("Ball")?;
    assert!((ball.v("y", 30, 0.) - 1.72).abs() < 1e-5);
    let (roundtrip, _) = Project::decode(p.encode(1)?)?;
    for m in ["index", "structure", "compact", "full", "schema"] {
        let d = read_project(&roundtrip, "token", m)?;
        let edit = apply(&roundtrip, &lib, Path::new("."), &d["document"], true)?;
        assert!(edit.changes.is_empty(), "{m} changed fields {:?}", edit.changes);
        assert!(edit.project.as_ref() == &roundtrip, "Non-idempotent {m} read");
    }
    Ok(())
}
#[test]
fn pin_reference_and_validation() -> Result<()> {
    let lib = Catalog::load()?;
    let p = Project::blank("Document");
    let doc = json!({"version":2,"source":"new","duration":100,"layers":[
        {"new":"title","kind":"text","text":"Sky","pins":[{"id":"A","bind":[0.1,0.5]}],
          "keys":{"pin_A_angle":[[0,0],[21,20]],"visible":[[0,true],[99,false]]}},
        {"new":"copy","kind":"feed","values":{"source":"@lens"}},
        {"new":"lens","kind":"camera"}],"folders":[{"name":"Rig","members":["@lens","@copy"]}]});
    let edit = apply(&p, &lib, Path::new("."), &doc, false)?;
    let id = edit.created["@title"].as_str().context("Title")?;
    let p = edit.project;
    let (sc, l) = p.find(id).context("Layer")?;
    assert_eq!(l.v("pin_A_angle", 21, 0.), 20.);
    let mut d = read_scene(&p, &sc.id, "base", "full", "")?["document"].clone();
    let next = apply(&p, &lib, Path::new("."), &d, false)?;
    assert!(next.project == p, "Roundtrip {:?} {d}", next.changes);
    d["layers"][0]["keys"]["visible"] = json!([[1, true], [1, false]]);
    assert!(apply(&p, &lib, Path::new("."), &d, false).is_err());
    assert_eq!(l.props["visible"].track.keys.len(), 2);
    Ok(())
}
#[test]
fn invalid_graph_fails_without_any_edits() -> Result<()> {
    let lib = Catalog::load()?;
    let p = Project::blank("Graph");
    let d = json!({"version":2,"scenes":[{"new":"a","layers":[{"new":"child","kind":"scene","source":"@b"}]},
        {"new":"b","layers":[{"new":"child","kind":"scene","source":"@a"}]}]});
    let err = apply(&p, &lib, Path::new("."), &d, true)
        .err()
        .context("Cycle accepted")?;
    anyhow::ensure!(format!("{err:#}").contains("Cycle"), "{err:#}");
    assert!(p.sources.is_empty());
    Ok(())
}
