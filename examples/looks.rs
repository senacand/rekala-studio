// SPDX-License-Identifier: MPL-2.0
//! Validate every catalog effect through the actual render pipeline at a small size.
use anyhow::{Context, Result, ensure};
use rekala_studio::{gpu::Gpu, model::*, render::*};
use std::path::Path;
fn main() -> Result<()> {
    let gpu = Gpu::headless()?;
    println!("{}", gpu.name);
    let mut renderer = Renderer::new(gpu.clone())?;
    let lib = Catalog::load()?;
    let mut p = Project::blank("test");
    p.add_source(&lib, "Colors", false, 240)?;
    let sc = p.source_mut("main")?;
    for (i, kind) in ["ellipse", "solid"].iter().enumerate() {
        let mut l = lib.create(kind, "", 240)?;
        l.set("x", 0, i as f64 - 0.5)?;
        l.set("r", 0, 0.9 - i as f64 * 0.7)?;
        l.set("g", 0, 0.3)?;
        l.set("b", 0, 0.15 + i as f64 * 0.85)?;
        sc.insert(l);
    }
    let mut tested = 0;
    for spec in lib.all("effects") {
        let id = s(spec, "id");
        let l = lib.effect(id, "", 240)?;
        let mut copy = p.clone();
        copy.source_mut("main")?.insert(l);
        let sc = copy.source("main").context("missing scene")?;
        let t = renderer.render(&View::new(&copy, sc, Path::new("."), 42, [128, 72]))?;
        if !t.warnings.is_empty() {
            println!("{id}: {:?}", t.warnings);
            continue;
        }
        let data = gpu.pixels(&t.texture)?;
        ensure!(data.width() == 128 && data.height() == 72, "Invalid resolution");
        tested += 1;
    }
    println!("{tested} preset renders completed without errors");
    ensure!(tested == lib.all("effects").len(), "At least one effect failed");
    let mut outgoing = lib.create("solid", "Left", 120)?;
    outgoing.set("g", 0, 0.)?;
    outgoing.set("b", 0, 0.)?;
    let mut incoming = lib.create("solid", "Right", 120)?;
    incoming.set("g", 0, 0.)?;
    incoming.set("r", 0, 0.)?;
    incoming.start = 120;
    let cut = rekala_studio::timeline::Cut {
        outgoing: outgoing.id.clone(),
        incoming: incoming.id.clone(),
        ..Default::default()
    };
    p.source_mut("main")?.insert(outgoing);
    p.source_mut("main")?.insert(incoming);
    for spec in lib.all("transitions") {
        let mut c = cut.clone();
        c.kind = s(spec, "id").into();
        p.add_transition("main", c, 60)?;
        let sc = p.source("main").context("Missing scene")?;
        let t = renderer.render(&View::new(&p, sc, Path::new("."), 120, [128, 72]))?;
        ensure!(t.warnings.is_empty(), "Transition warnings {:?}", t.warnings);
        let im = gpu.pixels(&t.texture)?;
        if s(spec, "id") == "mix" {
            let [r, g, b, _] = im.get_pixel(64, 36).0;
            ensure!(
                (118..=139).contains(&r) && g < 4 && (118..=139).contains(&b),
                "Crossfade incorrect {r} {g} {b}"
            );
        }
    }
    println!("{} transitions completed", lib.all("transitions").len());
    Ok(())
}
