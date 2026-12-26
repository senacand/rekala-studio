// SPDX-License-Identifier: MPL-2.0
//! Clip commands are grouped by what they operate on. The timeline,
//! inspector and command finder mustn't infer this from an icon or label.
use super::*;
use Command::*;

#[derive(Default)]
pub(in crate::desktop) struct Commands {
    pub timing: Vec<Entry>,
    pub audio: Vec<Entry>,
}
fn tool(icon: Icon, name: &str, op: Command) -> Entry {
    Entry::new(icon, name, Action::Clip(op))
}
fn section(icon: Icon, name: &str, items: Vec<Entry>) -> Entry {
    Entry::new(
        icon,
        name,
        Action::More(name.trim_end_matches('…').to_owned(), items),
    )
}

pub(super) fn selected_links(e: &Editor, sc: &Source) -> Option<(String, Vec<String>)> {
    if e.focus.selected.len() < 2 {
        return None;
    }
    let mut leader = None;
    let mut tracks = Vec::new();
    for key in &e.focus.selected {
        let r = sc.layer(key)?;
        if r.locked {
            return None;
        }
        match r.kind.as_str() {
            "scene" | "video" if leader.is_none() => leader = Some(&r.id),
            "audio" if s(settings(r), "link").is_empty() => tracks.push(r.id.clone()),
            _ => return None,
        }
    }
    Some((leader?.clone(), tracks))
}
pub(super) fn streams_menu(asset: &Value, l: &Layer, count: usize) -> Vec<Entry> {
    let current = audio::stream(l);
    let mut rows: Vec<_> = (0..count.min(256))
        .map(|i| {
            tool(
                if i == current { Icon::Check } else { Icon::Volume },
                &stream_name(asset, i),
                Stream(i),
            )
            .info(
                "Streams",
                if i == current {
                    "Active stream"
                } else {
                    "Use this stream"
                },
            )
        })
        .collect();
    if l.kind == "video" && count > 1 {
        rows.push(
            tool(Icon::Unlink, "Extract all tracks", Extract(true, false))
                .info("Separate", format!("{count} independent clips")),
        );
    }
    rows
}
pub(super) fn link_menu(e: &Editor, sc: &Source, l: &Layer, plan: MixRows) -> Vec<Entry> {
    let sounds = linked(sc, l);
    let is_audio = l.kind == "audio";
    let peer = selection_link(e, sc, l).map(|(a, b)| if is_audio { a } else { b });
    let mut rows = Vec::new();
    if let Some(entry) = link_selection(e, sc) {
        rows.push(entry);
    }
    for other in &sounds {
        rows.push(Entry::new(
            Icon::Enter,
            &format!("Select {}", other.name),
            Action::Clip(Follow(other.id.clone())),
        ));
        rows.push(
            Entry::new(
                Icon::Link,
                &format!("Unlink {}", other.name),
                Action::Clip(Link(other.id.clone(), false)),
            )
            .badge("Keep both clips"),
        );
    }
    if sounds.len() > 1 {
        rows.push(Entry::new(
            Icon::Link,
            "Unlink all",
            Action::Clip(Link(String::new(), false)),
        ));
    }
    if !is_audio && plan.active {
        rows.push(Entry::new(
            Icon::Music,
            "Detach audio",
            Action::Clip(Extract(false, false)),
        ));
        rows.push(Entry::new(
            Icon::Link,
            "Detach and keep linked",
            Action::Clip(Extract(false, true)),
        ));
        if plan.streams > 1 {
            rows.push(Entry::new(
                Icon::Music,
                "Extract all tracks",
                Action::Clip(Extract(true, false)),
            ));
            rows.push(Entry::new(
                Icon::Link,
                "Extract all and keep linked",
                Action::Clip(Extract(true, true)),
            ));
        }
    }
    if !is_audio || sounds.is_empty() {
        for other in &sc.layers {
            if other.locked
                || peer == Some(other.id.as_str())
                || if is_audio {
                    !matches!(other.kind.as_str(), "scene" | "video")
                } else {
                    other.kind != "audio" || !s(settings(other), "link").is_empty()
                }
            {
                continue;
            }
            rows.push(Entry::new(
                Icon::Link,
                &format!("Link to {}", other.name),
                Action::Clip(Link(other.id.clone(), true)),
            ));
        }
    }
    rows
}
fn link_selection(e: &Editor, sc: &Source) -> Option<Entry> {
    selected_links(e, sc)?;
    Some(tool(Icon::Link, "Link selected clips", LinkSelected).info("Audio", "Keep their current offsets"))
}
pub(super) fn restore_menu() -> Vec<Entry> {
    vec![
        tool(
            Icon::Volume,
            "Restore and keep separate clips",
            Flag("restore", true),
        )
        .info("Audio", "Both will play"),
    ]
}
pub(super) fn levels_menu(l: &Layer) -> Vec<Entry> {
    let mut rows = vec![
        tool(Icon::Volume, "Normalize peak…", Measure(false)),
        tool(Icon::Music, "Auto ducking…", Measure(true)),
    ];
    if l.ducked() {
        rows.push(
            section(
                Icon::Reset,
                "Remove ducking…",
                vec![
                    tool(Icon::Reset, "Remove ducking keys", ClearDucking)
                        .info("Audio", "Reset ducking to 0 dB. Keep gain and level trim."),
                ],
            )
            .info("Audio", "Reset ducking to 0 dB"),
        );
    }
    rows
}
fn timing(l: &Layer, t: i32) -> Vec<Entry> {
    let sound = l.kind == "audio";
    let mut rows = vec![
        tool(
            Icon::Trim,
            if sound {
                "Audio timing…"
            } else {
                "Clip timing…"
            },
            Timing,
        )
        .info("Time", "Start, duration and source in"),
    ];
    if l.kind != "scene" && !(sound && l.asset.is_empty()) {
        rows.push(tool(Icon::Sliders, "Speed curve…", Ramp));
        rows.push(
            tool(
                Icon::Back,
                if l.speed < 0. { "Play forward" } else { "Reverse" },
                Retime(MediaEdit::Reverse),
            )
            .info("Time", "Keep the source range"),
        );
        rows.push(
            tool(
                Icon::Loop,
                if l.repeat {
                    "Stop looping"
                } else {
                    "Loop to scene end"
                },
                Retime(MediaEdit::Repeat(!l.repeat)),
            )
            .info("Time", "Repeat the source"),
        );
    }
    if l.kind == "video" {
        rows.push(tool(Icon::Play, "Playback controls…", Playback));
        if t >= l.start && t < l.end() {
            rows.push(if l.v("holdFrame", t, -1.) >= 0. {
                tool(Icon::Play, "Resume picture here", Retime(MediaEdit::Resume(t)))
            } else {
                tool(
                    Icon::Pause,
                    "Freeze for one second",
                    Retime(MediaEdit::Freeze(t, 60)),
                )
            });
        }
    }
    if l.kind != "scene" {
        rows.push(
            tool(Icon::Reset, "Reset trim", Retime(MediaEdit::Reset)).info("Time", "Start at source zero"),
        );
    }
    rows
}
impl App {
    pub(in crate::desktop) fn link_selected_entry(&self) -> Option<Entry> {
        link_selection(&self.e, self.e.active()?)
    }
    pub(in crate::desktop) fn clip_entries(&self) -> Commands {
        let mut out = Commands::default();
        let e = &self.e;
        let (Ok(l), Some(sc)) = (clip(e), e.active()) else {
            return out;
        };
        let at = e.focus.time;
        let info = settings(l);
        let mix = MixRows::new(&e.project, sc, l);
        let audio = l.kind == "audio";
        let follows = audio && !s(info, "link").is_empty();
        let peers = linked(sc, l);
        let rows = &mut out.audio;
        if let Some(entry) = link_selection(e, sc) {
            rows.push(entry);
        }
        if follows && let Some(pic) = peers.first() {
            rows.push(
                tool(Icon::Link, "Show linked picture", Follow(pic.id.clone())).info("Audio", &pic.name),
            );
        }
        if l.locked {
            return out;
        }
        if !follows {
            if audio {
                if e.focus.selected.len() == 1 && at > l.start && at < l.end() {
                    rows.push(Entry::new(Icon::Split, "Split at playhead", Action::Split));
                }
                rows.extend(timing(l, at));
            } else {
                out.timing = timing(l, at);
            }
        }
        if !mix.visible() && !b(info, "solo") {
            return out;
        }
        if audio::guide_eligible(&e.project, sc, l) {
            let pinned = b(info, "guide");
            rows.push(
                Entry::new(
                    Icon::Pin,
                    if pinned {
                        "Unpin guide"
                    } else {
                        "Use as music guide"
                    },
                    Action::PinGuide(l.id.clone(), !pinned),
                )
                .info("Audio", "Show this waveform in nested scenes"),
            );
        }
        let solo = b(info, "solo");
        if mix.active || solo {
            if l.prop("mute").is_some() {
                let mute = l.v("mute", at, 0.) > 0.5;
                rows.push(
                    Entry::new(
                        if mute { Icon::Volume } else { Icon::Muted },
                        if mute { "Unmute" } else { "Mute" },
                        Action::SetNumber(l.id.clone(), "mute".into(), if mute { 0. } else { 1. }),
                    )
                    .info("Audio", "Leave picture untouched"),
                );
            }
            rows.push(
                tool(
                    Icon::Volume,
                    if solo { "Turn off solo" } else { "Solo" },
                    Flag("solo", !solo),
                )
                .info("Audio", "Affects preview and export"),
            );
            if mix.streams > 1
                && let Some(asset) = e.project.asset(&l.asset)
            {
                rows.push(
                    section(
                        Icon::Volume,
                        "Choose stream…",
                        streams_menu(asset, l, mix.streams),
                    )
                    .info("Audio", "Select audio from the source"),
                );
            }
            if mix.active {
                rows.push(
                    section(Icon::Sliders, "Audio levels…", levels_menu(l))
                        .info("Audio", "Normalize the peak or duck under another sound"),
                );
                let mut fades = vec![
                    tool(Icon::Music, "Audio fade in…", Fade(true)),
                    tool(Icon::Music, "Audio fade out…", Fade(false)),
                ];
                if let Some(row) = sc.layers.iter().find(|r| s(settings(r), "next") == l.id) {
                    fades.push(tool(
                        Icon::Transition,
                        &format!("Edit crossfade from {}…", row.name),
                        Incoming(row.id.clone()),
                    ));
                }
                for next in choices(e, sc, l) {
                    fades.push(tool(
                        Icon::Transition,
                        &format!("Crossfade to {}…", next.name),
                        Cross(next.id.clone()),
                    ));
                }
                fades.push(Entry::new(
                    Icon::Music,
                    "Browse audio transitions",
                    Action::AudioTransitions,
                ));
                rows.push(
                    section(Icon::Transition, "Audio transitions…", fades)
                        .info("Audio", "Fades and crossfades"),
                );
            }
        }
        if sc.has_solos() {
            rows.push(
                tool(Icon::Volume, "Clear all solos", ClearSolos).info("Audio", "Bring back other clips"),
            );
        }
        if mix.detached {
            rows.push(
                section(Icon::Volume, "Restore audio…", restore_menu()).info("Audio", "Keep separated clips"),
            );
        }
        if !peers.is_empty() {
            rows.push(
                tool(Icon::Unlink, "Unlink timing", Link(String::new(), false))
                    .info("Audio", "Independent trim, move and split"),
            );
        }
        if !follows {
            let links = link_menu(e, sc, l, mix);
            if !links.is_empty() {
                rows.push(
                    section(
                        Icon::Link,
                        if audio {
                            "Link to picture…"
                        } else if mix.active {
                            "Detach audio…"
                        } else {
                            "Link to audio…"
                        },
                        links,
                    )
                    .info("Audio", "Manage separate clips and timing links"),
                );
            }
        }
        out
    }
}
