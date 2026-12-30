// SPDX-License-Identifier: MPL-2.0
//! Compare motion blur at a fixed source time with deterministic GPU readback.
//! See docs/parity.md. Inputs are read only. Output must be a new directory.
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    gpu::Gpu,
    model::*,
    render::{Renderer, View},
};
use std::{path::PathBuf, time::Instant};

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let input = PathBuf::from(args.next().context("Input movie")?).canonicalize()?;
    let out = PathBuf::from(args.next().context("New output folder")?);
    let start: i32 = args.next().context("First tick")?.parse()?;
    let count: i32 = args.next().context("Ticks")?.parse()?;
    let width: u32 = args.next().context("Preview width")?.parse()?;
    let depth: u32 = args.next().context("Scene depth")?.parse()?;
    let angle: f64 = args.next().context("Shutter angle")?.parse()?;
    let direction: Option<u8> = args.next().map(|s| s.parse()).transpose()?;
    ensure!(
        direction.is_none_or(|d| d <= 2) && args.next().is_none(),
        "Direction must be 0 (Both), 1 (Backward) or 2 (Forward)"
    );
    ensure!(input.is_file() && start >= 0 && (1..=600).contains(&count));
    ensure!((160..=3840).contains(&width) && depth <= 4 && (0.0..=360.).contains(&angle));
    let span = start.checked_add(count).context("Duration")?;
    std::fs::create_dir(&out)?;
    let work = tempfile::tempdir()?;
    let root = work.path();
    let lib = Catalog::load()?;
    let mut p = Project::blank("Motion test");
    p.rate = 30;
    let id = p.add_source(&lib, "Timeline", false, span)?;
    let asset = p.import_asset(&input, root)?;
    let mut sid = id.clone();
    for i in 0..=depth {
        let layer = if i == depth { "video" } else { "scene" };
        let source = if i == depth {
            String::new()
        } else {
            p.add_source(&lib, "Footage", false, span)?
        };
        let row = p.create_layer(
            &lib,
            p.source(&sid).context("Source")?,
            layer,
            "Subject",
            if i == depth { &asset } else { "" },
            &source,
        )?;
        let owner = row.id.clone();
        ensure!(row.end() >= span, "Choose a range inside the clip");
        p.source_mut(&sid)?.insert(row);
        if i == 0 && angle > 0. {
            let mut fx = lib.effect("motionBlur", &owner, span)?;
            fx.set("shutter", 0, angle)?;
            if let Some(d) = direction {
                fx.set("direction", 0, f64::from(d))?;
            }
            p.source_mut(&sid)?.insert(fx);
        }
        sid = source;
    }
    let mut r = Renderer::new(Gpu::headless()?)?;
    r.optimize_seeks();
    let scene = p.source(&id).context("Timeline")?;
    let mut elapsed = vec![];
    for t in start..span {
        let now = Instant::now();
        let result = r.render(&View::new(&p, scene, root, t, [width, width * 9 / 16]))?;
        ensure!(result.warnings.is_empty(), "{:?}", result.warnings);
        let pic = r.gpu.pixels(&result.texture)?;
        elapsed.push(now.elapsed().as_secs_f64() * 1000.);
        pic.save(out.join(format!("{t:04}.png")))?;
    }
    // A short capture is still useful. Never report zero for a measured frame.
    let warmup = if elapsed.len() > 3 { 3 } else { 0 };
    let steady = &mut elapsed[warmup..];
    steady.sort_by(f64::total_cmp);
    let stats = r.counts().video;
    let time = |pct| {
        steady
            .get(steady.len() * pct / 100usize)
            .copied()
            .unwrap_or_default()
    };
    println!(
        "{} {}px, {count} ticks, {depth} deep, median {:.2}ms, p95 {:.2}ms, {} decoder opens, {} decodes, {} hits",
        r.gpu.name,
        width,
        time(50usize),
        time(95usize),
        stats.opens,
        stats.decodes,
        stats.hits
    );
    Ok(())
}
