// SPDX-License-Identifier: MPL-2.0
//! Shared commands for the inspector and the timeline. Actions on a key
//! target the selected keys. Actions on a row target the entire property.
use super::*;
use rekala_studio::audio::{
    automation::{MusicKeys, MusicRequest},
    guide,
};
use std::sync::mpsc::{Receiver, TryRecvError};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Item {
    AllKeys,
    GoTo(i32),
    FreezeSelection,
    CopyId,
    Color,
    StartMusic,
    Default,
    Reset,
}

fn rgb(l: &Layer, key: &str) -> Option<[String; 3]> {
    if let Some(keys) = inspector::swatch_keys(l, key) {
        return Some(keys);
    }
    for (name, red) in [
        ("green", "red"),
        ("blue", "red"),
        ("G", "R"),
        ("B", "R"),
        ("_g", "_r"),
        ("_b", "_r"),
        (".g", ".r"),
        (".b", ".r"),
    ] {
        if let Some(prefix) = key.strip_suffix(name)
            && let Some(keys) = inspector::swatch_keys(l, &format!("{prefix}{red}"))
        {
            return Some(keys);
        }
    }
    None
}
impl App {
    pub(super) fn active_property_id(&self) -> Option<String> {
        self.e
            .current()?
            .prop(&self.e.focus.channel)
            .map(|c| c.track.id.clone())
    }
    pub(super) fn property_menu(&mut self, at: Pos2) {
        let key = &self.e.focus.channel;
        let Some(l) = self.e.current() else { return };
        let Some(c) = l.prop(key) else { return };
        if l.locked || c.track.locked || c.kind == "text" {
            self.object_menu(at);
            return;
        }
        let here = c.track.key(self.e.focus.time);
        let pinned = self.tracks.pinned.contains(&c.track.id);
        let mut rows = vec![
            Entry::new(
                Icon::Key,
                if here { "Remove key here" } else { "Set key here" },
                Action::ToggleKey,
            ),
            Entry::new(
                Icon::Pin,
                if pinned {
                    "Unpin from timeline"
                } else {
                    "Pin in timeline"
                },
                Action::PinChannel,
            )
            .help("Keep the row in Compact view"),
        ];
        let animated = !c.track.keys.is_empty();
        if !c.track.hold && c.track.keys.len() > 1 {
            rows.push(Entry::new(Icon::Sliders, "Easing…", Action::Curves));
        }
        if rgb(l, key).is_some() {
            rows.push(Entry::new(
                Icon::Circle,
                "Choose color…",
                Action::Property(Item::Color),
            ));
        }
        if !c.track.hold && guide(&self.e.project, &self.e.focus).is_some() {
            rows.push(
                Entry::new(
                    Icon::Music,
                    "Animate from soundtrack…",
                    Action::Property(Item::StartMusic),
                )
                .help("Turn loudness into keys"),
            );
        }
        if animated {
            rows.push(Entry::new(
                Icon::Key,
                "Select all keys",
                Action::Property(Item::AllKeys),
            ));
            rows.push(
                Entry::new(Icon::Trash, "Remove all keyframes", Action::RemoveKeys)
                    .help("Keep this property's value at the playhead"),
            );
        }
        if !self.e.clipboard.keys.is_empty() {
            rows.push(Entry::new(Icon::Copy, "Paste at playhead", Action::Paste));
        }
        rows.push(
            Entry::new(Icon::Reset, "Reset value", Action::Property(Item::Default))
                .help("Default at the playhead"),
        );
        if animated {
            rows.push(
                Entry::new(Icon::Reset, "Reset animation…", Action::Property(Item::Reset))
                    .help("Reset value and remove keys"),
            )
        }
        rows.push(
            Entry::new(Icon::Copy, "Copy property ID", Action::Property(Item::CopyId)).help(&c.track.id),
        );
        self.append_uses(&mut rows, l, Some(key));
        let title = if c.label.is_empty() {
            key.clone()
        } else {
            c.label.clone()
        };
        self.show_menu(&title, at, rows);
    }
    pub(super) fn selected_keys_menu(&mut self, at: Pos2, t: i32) {
        let count = self.e.focus.keys.len();
        let entries = vec![
            Entry::new(Icon::Copy, "Copy", Action::Copy),
            Entry::new(Icon::Copy, "Duplicate", Action::Duplicate),
            Entry::new(Icon::Clock, "Go to key", Action::Property(Item::GoTo(t))),
            Entry::new(Icon::Sliders, "Easing…", Action::Curves),
            Entry::new(
                Icon::Trash,
                if count == 1 {
                    "Delete keyframe"
                } else {
                    "Delete selected keyframes"
                },
                Action::Delete,
            ),
            Entry::new(
                Icon::Trash,
                "Remove all keyframes",
                Action::Property(Item::FreezeSelection),
            )
            .help("Keep values at the playhead for the selected properties"),
        ];
        self.show_menu(
            &if count == 1 {
                "Keyframe".to_owned()
            } else {
                format!("{count} keyframes")
            },
            at,
            entries,
        )
    }
    pub(super) fn property_command(&mut self, item: Item) -> Result<()> {
        if let Item::GoTo(t) = item {
            self.e.seek(t);
            return Ok(());
        }
        if let Item::FreezeSelection = item {
            let channels = self
                .e
                .focus
                .keys
                .iter()
                .map(|k| (k.layer.clone(), k.property.clone()))
                .collect::<BTreeSet<_>>();
            ensure!(!channels.is_empty(), "Select keyframes first");
            self.e.edit("Remove all keyframes", |p, f, _| {
                let sc = p.source_mut(&f.source)?;
                for (id, k) in &channels {
                    sc.layer_mut(id)?.freeze(k, f.time)?;
                }
                f.keys.clear();
                Ok(())
            })?;
            return Ok(());
        }
        let l = self.e.current().context("Choose a layer")?;
        let k = self.e.focus.channel.clone();
        let c = l.prop(&k).context("Choose a property")?;
        let id = l.id.clone();
        match item {
            Item::CopyId | Item::GoTo(_) | Item::FreezeSelection => {}
            Item::AllKeys => {
                self.e.focus.keys = c
                    .track
                    .keys
                    .iter()
                    .map(|v| KeyRef {
                        layer: id.clone(),
                        property: k.clone(),
                        time: v.frame,
                    })
                    .collect();
                self.e.focus.selected = vec![id];
                if let Some(row) = self.e.current() {
                    self.tracks.reveal_property(row, &k);
                }
            }
            Item::Color => {
                let keys = rgb(l, &k).context("Choose a color property")?;
                let title = l.prop(&keys[0]).map_or("Color", |v| {
                    v.label.trim_end_matches(" red").trim_end_matches(" R")
                });
                let edit = dialogs::palette::PaletteEdit::new(
                    &self.e,
                    l,
                    keys.each_ref().map(String::as_str),
                    if title == "Red" { "Color" } else { title },
                );
                self.dialogs.push(Dialog::Palette(Box::new(edit)));
            }
            Item::StartMusic => {
                let form = MusicForm::new(&self.e)?;
                self.e.focus.playing = false;
                self.dialogs.push(Dialog::Music(Box::new(form)));
            }
            Item::Default => {
                let value = n(&c.meta, "start", n(&c.meta, "value", 0.));
                self.e.edit("Reset value", |p, f, _| {
                    p.source_mut(&f.source)?
                        .layer_mut(&id)?
                        .prop_mut(&k)?
                        .set(f.time, value, false)?;
                    f.keys.clear();
                    Ok(())
                })?;
            }
            Item::Reset => self.dialogs.push(Dialog::ResetProperty(id, k, c.label.clone())),
        }
        Ok(())
    }
}

/// A music analysis is computed on a snapshot. Cancel only drops the receiver,
/// so no worker holds a mutable reference to the document or desktop.
pub(super) struct MusicForm {
    revision: u64,
    epoch: u64,
    source: String,
    id: String,
    key: String,
    first: i32,
    last: i32,
    pub name: String,
    pub quiet: String,
    pub loud: String,
    pub spacing: String,
    pub count: usize,
    pending: Option<Receiver<Result<MusicKeys>>>,
}
impl MusicForm {
    fn new(e: &Editor) -> Result<Self> {
        let focus = &e.focus;
        let sc = e.scene()?;
        let (music, offset) = guide(&e.project, focus).context("Pin a music guide first")?;
        let layer = e.current().context("Select a layer")?;
        let c = layer.prop(&focus.channel).context("Select a property")?;
        let [start, end] = focus.play_range(sc);
        let first = start.max(music.start.saturating_sub(offset)).max(layer.start);
        let last = end
            .min(music.end().saturating_sub(offset) - 1)
            .min(layer.end() - 1);
        ensure!(first <= last, "Set In and Out over the layer and the music guide");
        let mut lo = c.at(focus.time);
        let inc = (lo.abs() * 0.12).max(c.step.abs() * 12.).max(0.001);
        let mut hi = (lo + inc).clamp(c.min, c.max);
        if c.min == 0. && c.max == 1. || focus.channel == "level" || focus.channel == "param_level" {
            lo = 0.;
            hi = 1.;
        }
        if hi == lo {
            lo = (hi - inc).max(c.min);
        }
        let count = c
            .track
            .keys
            .iter()
            .filter(|v| (first..=last).contains(&v.frame))
            .count();
        let spacing = ((last - first) / 12_000 + 1).clamp(4, 600);
        Ok(Self {
            revision: e.revision,
            epoch: e.epoch,
            source: sc.id.clone(),
            id: layer.id.clone(),
            key: focus.channel.clone(),
            first,
            last,
            name: c.label.clone(),
            quiet: lo.to_string(),
            loud: hi.to_string(),
            spacing: spacing.to_string(),
            count,
            pending: None,
        })
    }
    pub fn description(&self) -> String {
        let warning = if self.count > 0 {
            format!("Replace {} keys in this range. ", self.count)
        } else {
            String::new()
        };
        format!(
            "{} – {}    ·    Music guide\n{warning}Linked copies share the keys.",
            timecode(self.first),
            timecode(self.last)
        )
    }
    pub fn running(&self) -> bool {
        self.pending.is_some()
    }
    fn current(&self, e: &Editor) -> Result<()> {
        ensure!(
            self.epoch == e.epoch && self.revision == e.revision && self.source == e.focus.source,
            "Project changed. Open Animate from soundtrack again."
        );
        Ok(())
    }
    pub fn request(&self, e: &Editor) -> Result<MusicRequest> {
        self.current(e)?;
        let request = MusicRequest {
            first: self.first,
            last: self.last,
            spacing: self
                .spacing
                .trim()
                .parse()
                .context("Enter spacing in whole ticks")?,
            quiet: self.quiet.trim().parse().context("Enter the quiet value")?,
            loud: self.loud.trim().parse().context("Enter the loud value")?,
            replace: self.count != 0,
        };
        let sc = e.scene()?;
        request.validate(
            sc.layer(&self.id)
                .and_then(|l| l.prop(&self.key))
                .context("Property no longer exists")?,
            sc.ticks,
        )?;
        Ok(request)
    }
    pub fn start(&mut self, e: &Editor) -> Result<()> {
        if self.pending.is_some() {
            return Ok(());
        }
        let analyze = self.request(e)?.prepare(e, &self.id, &self.key)?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("music-keys".to_owned())
            .spawn(move || {
                let _ = tx.send(analyze());
            })?;
        self.pending = Some(rx);
        Ok(())
    }
    pub fn poll(&mut self, e: &mut Editor) -> Result<bool> {
        let Some(rx) = &self.pending else { return Ok(false) };
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return Ok(false),
            Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!("Audio analysis stopped unexpectedly")),
            Ok(result) => result,
        };
        self.pending = None;
        self.current(e)?;
        let keys = result?;
        e.edit("Animate from soundtrack", |p, f, _| {
            let sc = p.source_mut(&self.source)?;
            let ticks = sc.ticks;
            keys.apply(sc.layer_mut(&self.id)?.prop_mut(&self.key)?, ticks)?;
            f.select(vec![self.id.clone()]);
            f.channel = self.key.clone();
            Ok(())
        })?;
        e.note = format!("Created {} keyframes", keys.count());
        Ok(true)
    }
}
