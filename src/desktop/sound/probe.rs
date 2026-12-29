// SPDX-License-Identifier: MPL-2.0
//! Debug-only audio path test. Observe the pre-device data after monitor gain
//! while feeding digital silence to the actual output device.
use super::*;
use std::{io::Write, sync::atomic::AtomicU32};

pub(crate) fn run(project: &Path, log: &Path, frame: i32) -> Result<()> {
    sample_cues(
        project,
        log,
        frame,
        &[(frame, 10), (9, 5), (frame, 25), (frame, 0)],
    )
}

fn sample_cues(project: &Path, log: &Path, frame: i32, cues: &[(i32, u32)]) -> Result<()> {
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
    let output = OutputQueue::start()?;
    let n = 44usize * audio::TICK * 2;
    for (pass, &(origin, percent)) in cues.iter().enumerate() {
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
        // Alternate between distant pages and abandon each cue immediately,
        // as when scrubbing while playing. The replacement must still run.
        if pass > 0 {
            for t in [frame, 9, frame, 9, frame, 9] {
                e.seek(t);
                let discarded = Run::new(&e).context("Missing alternate cue")?;
                discarded.cursor.clock.volume(0.);
                output.cue(&discarded.cursor);
                std::thread::sleep(Duration::from_millis(3));
            }
            e.seek(origin);
        }
        let start = Instant::now();
        output.cue(&state.cursor);
        let mut updates = 0;
        let mut step = 0;
        while state.ticks < 44 && start.elapsed() < Duration::from_secs(3) {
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
        if let Ok(Some(error)) = state.completion.try_recv() {
            bail!("{error}");
        }
        let rate = state.cursor.clock.rate.load(Ordering::Acquire);
        let advanced = state.ticks;
        let peak = state.peaks.try_iter().flat_map(|p| p.pair).fold(0f32, f32::max);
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

/// Opt in with a one-hour video containing a continuous test tone. The
/// regular test suite works on hosts without a default audio endpoint.
#[cfg(test)]
#[test]
fn rapid_seeks_on_output_device() -> Result<()> {
    let Some(movie) = std::env::var_os("REKALA_STUDIO_AUDIO_TEST") else {
        return Ok(());
    };
    let dir = tempfile::tempdir()?;
    let mut editor = Editor::empty(Arc::new(Catalog::load()?));
    editor.create(dir.path(), "Audio probe")?;
    let master = editor.start_scene("Main", Some(216000))?;
    let child = editor.add_source("Picture", false, 216000)?;
    let root = editor.root.clone();
    let id = editor.edit("Import tone", |p, _, _| p.import_asset(Path::new(&movie), &root))?;
    editor.place_asset(&id, 0, false)?;
    let cut = 53 * 3600 + 14 * 60;
    editor.seek(cut);
    editor.split_selection()?;
    editor.open_source(&master, None)?;
    editor.add("scene", "Picture", "", &child, 0)?;
    editor.save()?;
    let log = dir.path().join("probe.txt");
    std::fs::File::create(&log)?;
    let frame = cut + 3 * 60 + 32;
    let result = sample_cues(
        &editor.root,
        &log,
        frame,
        &[(frame, 55), (9, 5), (cut - 15, 55), (frame, 0), (frame, 55)],
    );
    println!("{}", std::fs::read_to_string(log)?);
    result
}
