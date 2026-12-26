// SPDX-License-Identifier: MPL-2.0
//! The property menu and MCP generate the same music-driven keys. A sample
//! belongs to one project revision, guide placement, property and range.
use super::{amplitude, guide};
use crate::{animation::Key, editor::Editor, model::Property};
use anyhow::{Context, Result, ensure};

#[derive(Clone, Copy, Debug)]
pub struct MusicRequest {
    pub first: i32,
    pub last: i32,
    pub spacing: i32,
    pub quiet: f64,
    pub loud: f64,
    pub replace: bool,
}
pub struct MusicKeys {
    first: i32,
    last: i32,
    frames: Vec<(i32, f64)>,
}
impl MusicRequest {
    pub fn validate(&self, c: &Property, ticks: i32) -> Result<()> {
        let Self {
            first,
            last,
            spacing,
            quiet,
            loud,
            replace,
        } = *self;
        ensure!(
            (1..=600).contains(&spacing) && first >= 0 && last >= first && last < ticks,
            "Choose the sound range and key spacing"
        );
        ensure!(
            (last - first) / spacing < 100_000,
            "Use a shorter range or wider key spacing"
        );
        ensure!(!c.track.locked, "This property is locked");
        ensure!(!c.track.hold && c.kind != "text", "Choose a continuous property");
        ensure!(
            replace || !c.track.keys.iter().any(|v| (first..=last).contains(&v.frame)),
            "Existing keys in this range. Set enabled=true to replace."
        );
        ensure!(
            [quiet, loud]
                .iter()
                .all(|v| v.is_finite() && (c.min..=c.max).contains(v)),
            "Choose quiet and loud values from {} to {}",
            c.min,
            c.max
        );
        Ok(())
    }
    pub fn prepare(
        self,
        e: &Editor,
        id: &str,
        k: &str,
    ) -> Result<impl FnOnce() -> Result<MusicKeys> + Send + 'static> {
        let sc = e.scene()?;
        let layer = sc.layer(id).context("Select a layer")?;
        ensure!(!layer.locked, "Unlock the layer first");
        self.validate(layer.prop(k).context("Select a property")?, sc.ticks)?;
        let (music, offset) = guide(&e.project, &e.focus).context("Pin the music guide first")?;
        ensure!(
            self.first.saturating_add(offset) >= music.start
                && self.last.saturating_add(offset) < music.end(),
            "Keep the range inside the music guide"
        );
        let (p, root, f) = (e.project.clone(), e.root.clone(), e.focus.clone());
        Ok(move || {
            let frames = amplitude(
                &p,
                &root,
                &f,
                self.first,
                self.last,
                self.spacing,
                self.quiet,
                self.loud,
            )?;
            Ok(MusicKeys {
                first: self.first,
                last: self.last,
                frames,
            })
        })
    }
}
impl MusicKeys {
    /// Keep the value immediately before and after the selection. Merge in
    /// one pass so long analyses don't do a key lookup for every sample.
    pub fn apply(&self, c: &mut Property, ticks: i32) -> Result<()> {
        ensure!(
            !c.track.locked && !c.track.hold && c.kind != "text",
            "Select an unlocked, continuous property"
        );
        ensure!(
            !self.frames.is_empty() && self.first >= 0 && self.last < ticks,
            "The animation no longer fits this Scene"
        );
        let borders = [self.first - 1, self.last + 1].map(|t| (t, c.at(t)));
        let a = c.track.keys.partition_point(|k| k.frame < self.first);
        let b = c.track.keys.partition_point(|k| k.frame <= self.last);
        let keys = self
            .frames
            .iter()
            .map(|&(t, v)| Key::new(t, v.clamp(c.min, c.max)));
        c.track.keys.splice(a..b, keys);
        for (t, x) in borders {
            if (0..ticks).contains(&t) && !c.track.key(t) {
                c.set(t, x, true)?;
            }
        }
        Ok(())
    }
    pub fn count(&self) -> usize {
        self.frames.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replaces_only_the_selected_range() -> Result<()> {
        let mut prop = Property::from_control(
            &serde_json::json!({"min":0,"max":10,"start":3}),
            "title.scale",
            None,
        );
        prop.set(1, 1., true)?;
        prop.set(8, 4., true)?;
        prop.set(21, 7., true)?;
        let ends = (prop.at(3), prop.at(20));
        let request = MusicRequest {
            first: 4,
            last: 19,
            spacing: 4,
            quiet: 0.,
            loud: 5.,
            replace: false,
        };
        assert!(request.validate(&prop, 22).is_err());
        MusicRequest {
            replace: true,
            ..request
        }
        .validate(&prop, 22)?;
        MusicKeys {
            first: 4,
            last: 19,
            frames: vec![(4, 5.), (11, 1.), (19, 4.)],
        }
        .apply(&mut prop, 22)?;
        assert_eq!(ends, (prop.at(3), prop.at(20)));
        assert_eq!(
            prop.track.keys.iter().map(|k| k.frame).collect::<Vec<_>>(),
            vec![1, 3, 4, 11, 19, 20, 21]
        );
        Ok(())
    }
}
