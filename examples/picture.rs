// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    geometry::Lens,
    gpu::Gpu,
    model::Project,
    project_io::project_file,
    render::{Renderer, View},
};
use std::path::Path;
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().context("Provide a project directory")?;
    let file = project_file(Path::new(&dir))?;
    let (project, _) = Project::open(&file)?;
    let root = file.parent().context("Parent path missing")?;
    let gpu = Gpu::headless()?;
    println!("{}", gpu.name);
    let mut renderer = Renderer::new(gpu.clone())?;
    std::fs::create_dir_all("work/frames")?;
    let mut incomplete = 0;
    for token in args {
        let mut fields = token.split(',');
        let tick: i32 = fields.next().context("frame number")?.parse()?;
        let index: usize = fields.next().unwrap_or("0").parse()?;
        let max: u32 = fields.next().unwrap_or("960").parse()?;
        let sc = project.sources.get(index).context("Unknown scene")?;
        let size = rekala_studio::media::fit(sc.dimensions(&project), max);
        let mut view = View::new(&project, sc, root, tick, size);
        if std::env::var_os("MV_DIAGNOSTICS").is_some() {
            for layer in &sc.layers {
                if !matches!(
                    layer.kind.as_str(),
                    "camera" | "directional" | "output" | "spot" | "point" | "model"
                ) || !layer.visible(tick)
                {
                    continue;
                }
                let values = layer
                    .order
                    .iter()
                    .filter(|k| {
                        matches!(
                            k.as_str(),
                            "ambient" | "r" | "g" | "b" | "intensity" | "fov" | "bank" | "subject"
                        )
                    })
                    .map(|k| format!("{}={:.3}", k, layer.v(k, tick, 0.)))
                    .collect::<Vec<_>>();
                println!("{} {}: {}", layer.kind, layer.name, values.join(", "));
            }
        }
        if sc.is_set || fields.next() == Some("world") {
            view.lens = Some(Lens::default());
        }
        let start = std::time::Instant::now();
        let frame = renderer.render(&view)?;
        let image = gpu.pixels(&frame.texture)?;
        let name = format!(
            "work/frames/{}-{index}-{tick}.png",
            rekala_studio::model::slug(&project.title)
        );
        println!(
            "{name} {} tris {:?} warnings {:?}",
            frame.triangles,
            start.elapsed(),
            frame.warnings
        );
        image.save(name)?;
        incomplete += usize::from(!frame.warnings.is_empty());
    }
    ensure!(incomplete == 0, "{incomplete} incomplete frames");
    Ok(())
}
