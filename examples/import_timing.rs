// SPDX-License-Identifier: MPL-2.0
//! Compare the time to add a video to Assets, repeat the import and read
//! its first preview frame. Only scratch directories are written.
use anyhow::{Context, Result, ensure};
use rekala_studio::{media, model::s};
use std::{cell::Cell, path::PathBuf, time::Instant};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let file = PathBuf::from(args.next().context("Pass a video file")?);
    let scratch = PathBuf::from(args.next().context("Pass a scratch directory")?);
    println!("Source bytes {}", file.metadata()?.len());
    for run in 1..=3 {
        let root = tempfile::tempdir_in(&scratch)?;
        let mut first = None;
        for which in ["import", "repeat"] {
            let start = Instant::now();
            let probe = Cell::new(None);
            let progress = Cell::new(None);
            let info = media::import_with(&file, root.path(), &|value| {
                if value == 10 && probe.get().is_none() {
                    probe.set(Some(start.elapsed()));
                } else if value > 10 && progress.get().is_none() {
                    progress.set(Some(start.elapsed()));
                }
                Ok(())
            })?;
            let done = start.elapsed();
            ensure!(s(&info, "kind") == "video", "Expected a video");
            let path = root.path().join(s(&info, "path"));
            let seek = Instant::now();
            let mut reader = media::Decoders::default();
            ensure!(reader.clip(&info, &path, 0, [320, 180])?.len() == 320 * 180 * 4);
            println!(
                "{run} {which} probe={}ms first progress={}ms ready={}ms decode={}ms",
                probe.get().unwrap_or_default().as_millis(),
                progress.get().unwrap_or_default().as_millis(),
                done.as_millis(),
                seek.elapsed().as_millis()
            );
            if let Some(previous) = &first {
                ensure!(
                    s(previous, "path") == s(&info, "path") && s(previous, "hash") == s(&info, "hash"),
                    "Repeat did not reuse the file"
                );
            } else {
                first = Some(info);
            }
        }
    }
    Ok(())
}
