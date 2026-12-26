// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use rekala_studio::{
    export::{Job, Spec},
    gpu::Gpu,
    media,
    model::Project,
    project_io::project_file,
};
use std::{path::PathBuf, sync::Arc, thread, time::Duration};
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let file = project_file(&PathBuf::from(args.next().context("Project folder")?))?;
    let out = PathBuf::from(args.next().context("Output file")?);
    let settings = args.next().unwrap_or_else(|| "Auto,1920,1080,60,60,0".to_owned());
    let mut parts = settings.split(',');
    let encoder = parts.next().context("Encoder")?.to_owned();
    let mut num = || -> Result<i32> {
        Ok(parts
            .next()
            .context("Expected size, rate, duration, start")?
            .parse()?)
    };
    let size = [num()?.try_into()?, num()?.try_into()?];
    let rate = num()?;
    let count = num()?;
    let first = num()?;
    let (doc, _) = Project::open(&file)?;
    let doc = Arc::new(doc);
    let gpu = Gpu::headless()?;
    let scene = args.next().unwrap_or_else(|| "main".into());
    let spec = Spec {
        scene,
        path: out.clone(),
        first,
        last: first + count - 1,
        size,
        rate,
        encoder,
        audio: true,
        stems: std::env::var_os("MV_STEMS").is_some(),
        audio_source: None,
        image: false,
        replacement: None,
        quality: 18,
    };
    let mut job = Job::default();
    job.launch(doc, file.parent().context("Folder")?.into(), gpu, spec)?;
    while job.status().running {
        thread::sleep(Duration::from_millis(100));
    }
    let info = job.status();
    println!("{}", serde_json::to_string(&info)?);
    ensure!(
        info.phase == "Complete" && info.done == info.total,
        "Export failed"
    );
    let report = media::probe(&out)?;
    for stream in report["streams"].as_array().context("No output streams")? {
        println!(
            "{} {} × {} · {} · {} frames · {}s",
            stream["codec_name"],
            stream["width"],
            stream["height"],
            stream["r_frame_rate"],
            stream["nb_frames"],
            stream["duration"]
        );
        if stream["codec_type"] == "video" {
            ensure!(
                stream["width"] == size[0]
                    && stream["height"] == size[1]
                    && stream["nb_frames"]
                        .as_str()
                        .context("Frame count")?
                        .parse::<i32>()?
                        == info.total,
                "Video mismatch"
            );
        }
    }
    Ok(())
}
