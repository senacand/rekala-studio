// SPDX-License-Identifier: MPL-2.0
//! Dedicated render thread. GPU uploads, disk I/O and encoder work stay
//! outside egui. New requests can supersede the rest of a batch.
use super::*;
use storage::Spool;

pub(super) fn run(
    gpu: Gpu,
    jobs: &Receiver<Request>,
    to_ui: &Sender<Output>,
    ctx: &egui::Context,
) -> Result<()> {
    let mut renderer = Renderer::new(gpu)?;
    renderer.optimize_seeks();
    let mut reload = 0;
    let mut disk: Option<Spool> = None;
    #[cfg(debug_assertions)]
    let simulate_slow_frames = std::env::var_os("REKALA_STUDIO_TEST_INTERACTION").is_some()
        && std::env::var_os("REKALA_STUDIO_TEST_SLOW_PREVIEW").is_some();
    // Windows FFmpeg readers hold file handles that prevent moving footage.
    // Keep the sequential pipe hot through brief gaps, then wait without a lock.
    loop {
        let job = match jobs.recv_timeout(Duration::from_millis(950)) {
            Ok(job) => job,
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                renderer.release_video_readers();
                let Ok(job) = jobs.recv() else { break };
                job
            }
        };
        renderer.hardware_decode(job.key.hardware);
        if reload != job.key.reload {
            renderer.flush();
            reload = job.key.reload;
        }
        if disk.as_ref().is_some_and(|d| !d.matches(&job.key)) {
            disk = None;
        }
        let world = job.key.lens.and_then(|_| {
            job.project
                .sources
                .iter()
                .find(|sc| sc.id == job.key.scene)
                .cloned()
        });
        for tick in job.tick..=job.last {
            // A seek or camera move preempts speculative frames.
            if tick != job.tick && !jobs.is_empty() {
                break;
            }
            let start = Instant::now();
            #[cfg(debug_assertions)]
            if simulate_slow_frames {
                // Exercise a real render that cannot finish in one UI update.
                thread::sleep(Duration::from_millis(32));
            }
            let mut stored = false;
            let mut loaded = false;
            let mut storage_error = None;
            let render = || -> Result<Rendered> {
                if let Some(spool) = disk.as_mut() {
                    match spool.read(&renderer.gpu, tick) {
                        Ok(Some(frame)) => {
                            loaded = true;
                            stored = true;
                            return Ok(frame);
                        }
                        Err(e) => {
                            storage_error = Some(e.to_string());
                            disk = None;
                        }
                        _ => (),
                    }
                }
                let (id, at) = rekala_studio::scope::outer_frame(
                    &job.project,
                    &job.key.scene,
                    tick,
                    &job.key.placements,
                );
                let sc = job.project.source(id).context("Scene unavailable")?;
                let mut v = View::new(&job.project, sc, &job.key.root, at, job.key.size);
                v.lens = job.key.lens;
                v.edit_grid = job.key.edit_grid;
                v.grid_light = job.key.grid_light;
                v.canvas_plane = job.key.canvas_plane;
                v.selected = &job.key.selected;
                let frame = match &job.key.surface {
                    Some((id, tool)) => renderer.render_surface(&v, id, *tool)?,
                    None => renderer.render(&v)?,
                };
                if job.disk > 0 && storage_error.is_none() {
                    let write = || -> Result<()> {
                        if disk.is_none() {
                            disk = Some(Spool::new(job.key.clone())?)
                        }
                        disk.as_mut().context("Preview storage unavailable")?.store(
                            &renderer.gpu,
                            tick,
                            &frame,
                            job.disk,
                        )
                    };
                    let mut write = write;
                    match write() {
                        Ok(()) => stored = true,
                        Err(e) => {
                            storage_error = Some(e.to_string());
                            disk = None;
                        }
                    }
                }
                Ok(frame)
            };
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(render))
                .map_err(|_| anyhow::anyhow!("Preview failed. Reload preview to retry."))
                .and_then(|r| r)
                .map_err(|e| format!("{e:#}"));
            let failed = answer.is_err() || storage_error.is_some();
            #[cfg(debug_assertions)]
            if start.elapsed().as_millis() >= 45 && std::env::var_os("REKALA_STUDIO_VIDEO_TRACE").is_some() {
                eprintln!(
                    "Render {tick} {}ms decoderOpens={}",
                    start.elapsed().as_millis(),
                    renderer.counts().video.opens
                );
            }
            if to_ui
                .send(Output {
                    world: world.clone(),
                    counts: renderer.counts(),
                    key: job.key.clone(),
                    tick,
                    answer,
                    elapsed: start.elapsed(),
                    disk: stored,
                    loaded,
                    playing: job.playing,
                    storage_error,
                })
                .is_err()
            {
                return Ok(());
            }
            ctx.request_repaint();
            if failed {
                break;
            }
        }
    }
    Ok(())
}
