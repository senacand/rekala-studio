// SPDX-License-Identifier: MPL-2.0
use super::*;

fn editor() -> Result<Editor> {
    let mut e = Editor::empty(Arc::new(Catalog::load()?));
    e.file = Some("test.rekala".into());
    let track = e.add_source("Track", false, 600)?;
    e.add_source("Parent", false, 600)?;
    e.add("scene", "Track", "", &track, 0)?;
    e.focus.playing = true;
    Ok(e)
}

#[test]
fn a_late_read_recues_at_the_current_tick_without_replaying_stale_levels() -> Result<()> {
    let mut e = editor()?;
    let mut run = Run::new(&e).context("No run")?;
    let cursor = run.cursor.clone();
    cursor.levels.try_send(Peak {
        t: 0,
        pair: [0.8, 0.8],
    })?;
    assert!(run.poll(&mut e, 0).is_none());
    assert!(e.meters.is_null(), "nothing reached the device");
    run.observed = Instant::now()
        .checked_sub(Duration::from_secs(2))
        .context("Clock")?;
    assert_eq!(run.now(&e), None);
    assert!(!cursor.clock.active());
    e.seek(35);
    assert!(run.matches(&e, &cursor.id, 35));
    cursor.finished.try_send(None)?;
    assert!(run.poll(&mut e, 35).is_none());
    assert!(!run.matches(&e, &cursor.id, 35));
    drop(run);
    let mut next = Run::new(&e).context("No retry")?;
    assert_eq!(next.cursor.start, 35);
    assert_eq!(next.now(&e), Some(35));
    assert!(
        cursor
            .levels
            .try_send(Peak {
                t: 35,
                pair: [1., 1.]
            })
            .is_err()
    );
    assert!(next.peaks.is_empty());
    assert!(e.meters.is_null());
    Ok(())
}

#[test]
fn device_failure_has_a_cooldown_and_pause_cancels_immediately() -> Result<()> {
    let mut e = editor()?;
    let mut run = Run::new(&e).context("No run")?;
    let cursor = run.cursor.clone();
    cursor.clock.retire();
    cursor.finished.try_send(Some("No device".into()))?;
    assert_eq!(run.poll(&mut e, 0).as_deref(), Some("No device"));
    assert!(run.matches(&e, &cursor.id, 0));
    run.retry = Some(Instant::now());
    assert!(!run.matches(&e, &cursor.id, 0));
    let replacement = Run::new(&e).context("No replacement")?;
    let new_clock = replacement.cursor.clock.clone();
    assert!(new_clock.active());
    drop(replacement);
    assert!(!new_clock.active());
    Ok(())
}

#[test]
fn superseded_mixer_work_can_be_cancelled_without_poisoning_the_next_read() -> Result<()> {
    let e = editor()?;
    let block = Sound::new(&e.project, &e.root, &e.focus.source, 0, 5);
    let mut mix = Mixer::default();
    assert!(mix.mix_until(&block, &|| true).is_err());
    assert_eq!(mix.mix(&block)?.len(), 5 * audio::TICK);
    Ok(())
}
