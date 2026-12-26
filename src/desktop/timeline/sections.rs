// SPDX-License-Identifier: MPL-2.0
//! Compact animation lanes. A row can summarize an entire group of properties.
//! Expanding or collapsing the row never changes the underlying model.
use super::super::inspector::rig;
use super::*;
use rekala_studio::viewport::inspector::{PropertyGroup, is_shape, timeline_group};

#[derive(Clone)]
pub(super) struct Section {
    pub id: String,
    pub kind: LaneSection,
    pub title: String,
    pub channels: Vec<String>,
    pub open: bool,
}
/// Local expansion and marker-cache key. Never derived from a title,
/// object name, or user-editable property string.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) enum LaneSection {
    Other,
    Effects,
    Properties(PropertyGroup),
    Joint(usize),
}

struct Bucket<'a> {
    kind: PropertyGroup,
    keys: Vec<&'a str>,
}
type Push<'a> = dyn FnMut(Target, usize, f32) + 'a;
impl Tracks {
    /// A summary contains the actual keys of its children. This keeps dragging,
    /// selecting and deleting collapsed keys consistent with the expanded lanes.
    pub(super) fn properties(&self, l: &Layer, mix: bool, depth: usize, query: &str, push: &mut Push<'_>) {
        let search = !query.is_empty();
        if !self.expanded.contains(&l.id) && !search {
            return;
        }
        let looking_inside = search && !l.name.to_lowercase().contains(query);
        let narrow = self.mode.narrowed();
        let mut all = Vec::new();
        for key in &l.order {
            let Some(p) = l.prop(key) else { continue };
            if l.light() && key == "scale" {
                continue;
            }
            if l.audio()
                && ((!mix && rekala_studio::audio::mix_field(key))
                    || (self.filter == TrackFilter::Audio && !rekala_studio::audio::mix_field(key)))
            {
                continue;
            }
            if looking_inside
                && !p.label.to_lowercase().contains(query)
                && !timeline_group(l, key).label().to_lowercase().contains(query)
            {
                continue;
            }
            if narrow && !search && p.track.keys.is_empty() {
                let changed = if p.kind == "text" {
                    p.track.text != s(&p.meta, "text")
                } else {
                    (p.track.initial - n(&p.meta, "start", n(&p.meta, "value", 0.))).abs() > 1e-6
                };
                if self.mode != PropertyView::Modified || !changed {
                    continue;
                }
            }
            all.push(key.as_str());
        }
        if narrow || search || all.len() <= 4 {
            for k in all {
                push(Target::Channel(l.id.clone(), k.into()), depth + 1, 25.);
            }
            return;
        }
        if self.mode == PropertyView::Grouped {
            self.group_properties(l, depth + 1, &all, push);
            return;
        }
        let pinned = |k: &str| {
            l.prop(k).is_some_and(|p| {
                self.pinned.contains(&p.track.id) || self.inspected.as_deref() == Some(&p.track.id)
            })
        };
        let keyed = |k: &str| l.prop(k).is_some_and(|p| !p.track.keys.is_empty());
        let categorized = |k: &str| l.kind == "model" && (rig::joint(k).is_some() || is_shape(k));
        let many = all.iter().filter(|k| !pinned(k) && keyed(k)).take(8).count() > 7;
        let (mut front, mut hidden): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|k| pinned(k) || (!many && !categorized(k) && keyed(k)));
        if front.is_empty() {
            let preferred = if l.light() {
                "intensity"
            } else if l.kind == "camera" {
                "fov"
            } else if l.kind == "audio" {
                "gainDb"
            } else if l.effect() && l.prop("mix").is_some() {
                "mix"
            } else if l.effect() {
                "amount"
            } else {
                "opacity"
            };
            let best = hidden
                .iter()
                .position(|k| *k == preferred)
                .or_else(|| {
                    hidden
                        .iter()
                        .position(|k| !categorized(k) && l.prop(k).is_some_and(|p| p.kind == "number"))
                })
                .unwrap_or(0);
            if best < hidden.len() {
                front.push(hidden.remove(best));
            }
        }
        for k in front {
            push(Target::Channel(l.id.clone(), k.into()), depth + 1, 25.);
        }
        if hidden.is_empty() {
            return;
        }
        let kind = LaneSection::Other;
        let open = self.disclosures.open(&l.id, kind, false);
        push(
            Target::Section(Section {
                id: l.id.clone(),
                title: format!("Other properties   ·   {}", hidden.len()),
                kind,
                open,
                channels: hidden
                    .iter()
                    .filter(|k| keyed(k))
                    .map(|k| k.to_string())
                    .collect(),
            }),
            depth + 1,
            25.,
        );
        if open {
            if hidden.len() > 8 || hidden.iter().any(|k| categorized(k)) {
                self.group_properties(l, depth + 2, &hidden, push)
            } else {
                for k in hidden {
                    push(Target::Channel(l.id.clone(), k.into()), depth + 2, 25.);
                }
            }
        }
    }
    fn group_properties(&self, l: &Layer, depth: usize, keys: &[&str], push: &mut Push<'_>) {
        let mut groups: Vec<Bucket<'_>> = Vec::new();
        for &k in keys {
            let kind = timeline_group(l, k);
            if let Some(group) = groups.iter_mut().find(|g| g.kind == kind) {
                group.keys.push(k)
            } else {
                groups.push(Bucket { kind, keys: vec![k] })
            }
        }
        for Bucket { kind: group, keys } in groups {
            let kind = LaneSection::Properties(group);
            let open = self.disclosures.open(&l.id, kind, false);
            push(
                Target::Section(Section {
                    id: l.id.clone(),
                    title: group.label().into(),
                    kind,
                    open,
                    channels: keys.iter().map(|s| s.to_string()).collect(),
                }),
                depth,
                25.,
            );
            if !open {
                continue;
            }
            if group == PropertyGroup::Armature {
                let mut grouped: Vec<(usize, String, Vec<String>)> = Vec::new();
                for key in keys {
                    let Some((j, _)) = rig::joint(key) else {
                        push(Target::Channel(l.id.clone(), key.into()), depth + 1, 25.);
                        continue;
                    };
                    if let Some((_, _, c)) = grouped.iter_mut().find(|(i, _, _)| *i == j) {
                        c.push(key.to_owned());
                        continue;
                    }
                    let name = l.prop(key).map_or(key, |p| {
                        p.label
                            .split_once('·')
                            .map_or(p.label.as_str(), |(a, _)| a.trim())
                    });
                    grouped.push((j, rig::display_name(name).to_string(), vec![key.to_owned()]));
                }
                for (j, title, channels) in grouped {
                    let kind = LaneSection::Joint(j);
                    let show = self.disclosures.open(&l.id, kind, false);
                    push(
                        Target::Section(Section {
                            id: l.id.clone(),
                            title,
                            kind,
                            open: show,
                            channels: channels.clone(),
                        }),
                        depth + 1,
                        25.,
                    );
                    if show {
                        for k in channels {
                            push(Target::Channel(l.id.clone(), k), depth + 2, 25.);
                        }
                    }
                }
            } else {
                for key in keys {
                    push(Target::Channel(l.id.clone(), key.into()), depth + 1, 25.);
                }
            }
        }
    }
    pub fn reveal_property(&mut self, layer: &Layer, key: &str) {
        self.expanded.insert(layer.id.clone());
        if key.is_empty() {
            return;
        }
        let family = timeline_group(layer, key);
        let group = LaneSection::Properties(family);
        if let Some(p) = layer.prop(key) {
            if self.mode.narrowed() && p.track.keys.is_empty() {
                self.mode = PropertyView::Compact;
            }
            let categories = matches!(family, PropertyGroup::Armature | PropertyGroup::Blendshapes);
            self.inspected = (!categories).then(|| p.track.id.clone());
            if categories {
                self.disclosures.set(&layer.id, LaneSection::Other, true);
            }
        }
        if let Some((j, _)) = rig::joint(key) {
            self.disclosures.set(&layer.id, LaneSection::Joint(j), true);
        }
        self.disclosures.set(&layer.id, group, true);
        self.reveal_row = Some((layer.id.clone(), key.to_owned()));
    }
}
