// SPDX-License-Identifier: MPL-2.0
//! Debug-only audio path test. Observe the pre-device data after monitor gain
//! while feeding digital silence to the actual output device.
use super::*;
use std::{io::Write, sync::atomic::AtomicU32};

pub(crate) fn run(project: &Path, log: &Path, frame: i32) -> Result<()> {
    let mut writer = std::fs::OpenOptions::new().append(true).open(log)?;
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.open(project)?;
    e.open_source("main", None)?;
    let main = e.focus.source.clone();
    let layer = e
        .scene()?
        .layers
        .iter()
        .find(|r| r.kind == "scene")
        .context("The diagnostic needs a nested scene")?;
    let target = layer.source.clone();
    let id = layer.id.clone();
    let (tx, rx) = bounded(1);
    let (meters, peaks) = bounded(128);
    let n = 44usize * audio::TICK * 2;
    for (pass, (origin, percent)) in [(frame, 10), (9, 5), (frame, 25), (frame, 0)]
        .into_iter()
        .enumerate()
    {
        let nested = pass != 0;
        e.open_source(&main, None)?;
        e.seek(origin);
        if nested {
            e.open_source(&target, Some(&id))?;
        }
        e.focus.playing = true;
        let mut state = Run::new(&e).context("The diagnostic needs audible clips")?;
        let tap: Arc<[AtomicU32]> = (0..n).map(|_| AtomicU32::new(0)).collect();
        let clock = Arc::get_mut(&mut state.cursor.clock).context("Output clock already in use")?;
        clock.tap = Some(tap.clone());
        let gain = percent as f32 / 100.;
        clock.volume(gain);
        ensure!(
            state.cursor.id == main && state.cursor.start == origin && state.cursor.end >= origin + 44,
            "Nested audio position changed"
        );
        let reference = Mixer::default().mix(&Sound::new(&e.project, &e.root, &main, origin, 44))?;
        let _ = peaks.try_iter().count();
        let rx = rx.clone();
        let job = state.cursor.clone();
        let levels = meters.clone();
        let start = Instant::now();
        let worker = std::thread::Builder::new()
            .name("Silent device check".into())
            .spawn(move || play(&rx, job, &levels))?;
        let mut updates = 0;
        let mut step = 0;
        while state.ticks < 44 && !worker.is_finished() && start.elapsed() < Duration::from_secs(3) {
            let Some(local) = state.now(&e) else { break };
            if local > state.last {
                step = step.max(local - state.last);
                updates += 1;
                state.last = local;
                e.seek(local);
            }
            std::thread::sleep(Duration::from_millis(3));
        }
        let elapsed = start.elapsed().as_secs_f64();
        tx.try_send(None).context("Output queue did not drain")?;
        worker
            .join()
            .map_err(|_| anyhow::anyhow!("Device check stopped"))??;
        let rate = state.cursor.clock.rate.load(Ordering::Acquire);
        let advanced = state.ticks;
        let peak = peaks.try_iter().flat_map(|p| p.pair).fold(0f32, f32::max);
        writeln!(
            writer,
            "AUDIO PROBE from={origin} nested={} rate={rate} advanced={advanced} updates={updates} largestStep={step} peak={peak:.5} elapsed={elapsed:.3}",
            if nested { "True" } else { "False" }
        )?;
        ensure!(
            (0.45..=2.5).contains(&elapsed) && advanced >= 44 && updates >= 4 && peak > 0.00001,
            "Device clock did not advance normally"
        );
        let (mut aa, mut bb, mut ab, mut high) = (0., 0., 0., 0f64);
        for (&a, b) in reference.iter().flatten().zip(tap.iter()) {
            let a = f64::from(a);
            let b = f64::from(f32::from_bits(b.load(Ordering::Acquire)));
            aa += a * a;
            bb += b * b;
            ab += a * b;
            high = high.max(b.abs());
        }
        ensure!(aa > 0., "Missing signal");
        let correlation = ab / (aa * bb).sqrt().max(1e-15);
        let ratio = ab / aa;
        writeln!(
            writer,
            "AUDIO DSP from={origin} correlation={correlation:.6} offset=0 count={n} signal={high:.5} volume={percent} gain={ratio:.5}"
        )?;
        ensure!(
            if percent == 0 {
                high < 1e-6
            } else {
                correlation > 0.96 && (ratio - f64::from(gain)).abs() < 0.004
            },
            "Device audio did not match the mix"
        );
    }
    writeln!(writer, "AUDIO PROBE PASSED")?;
    Ok(())
}
