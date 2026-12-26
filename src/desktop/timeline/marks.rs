// SPDX-License-Identifier: MPL-2.0
//! Cache summary times against the copy-on-write layer. Grabbing a marker
//! resolves the actual property keys, without making thousands of strings
//! every time the playhead moves.
use super::*;
use std::sync::Weak;
pub(super) fn nearest(mut keys: BTreeSet<KeyRef>, frame: i32) -> BTreeSet<KeyRef> {
    if let Some(time) = keys.iter().map(|k| k.time).min_by_key(|t| t.abs_diff(frame)) {
        keys.retain(|k| k.time == time);
    }
    keys
}

impl Target {
    pub(super) fn summary(&self) -> bool {
        matches!(self, Self::Group(_)) || matches!(self,Self::Section(g) if g.kind == LaneSection::Effects)
    }

    pub fn group_rows<'a>(&self, sc: &'a Source, t: i32) -> Option<(&str, Vec<&'a Arc<Layer>>)> {
        match self {
            Self::Group(id) => {
                let group = sc.folders.iter().find(|g| g.id == *id)?;
                let ids = group.members.iter().map(String::as_str).collect::<HashSet<_>>();
                Some((
                    id,
                    sc.layers
                        .iter()
                        .filter(|l| {
                            ids.contains(l.id.as_str()) || l.effect() && ids.contains(sc.effect_owner(l, t))
                        })
                        .collect(),
                ))
            }
            Self::Section(g) if g.kind == LaneSection::Effects => Some((
                &g.id,
                sc.layers
                    .iter()
                    .filter(|l| l.effect() && sc.effect_owner(l, t) == g.id)
                    .collect(),
            )),
            _ => None,
        }
    }
    pub fn summary_keys(&self, sc: &Source, t: i32, a: Axis, left: f32, right: f32) -> BTreeSet<KeyRef> {
        if let Some((_, children)) = self.group_rows(sc, t) {
            children
                .into_iter()
                .filter(|l| !l.locked)
                .flat_map(|l| Self::Object(l.id.clone()).in_range(l, a, left, right))
                .collect()
        } else {
            BTreeSet::new()
        }
    }
    pub fn channel(&self, k: &str) -> bool {
        match self {
            Self::Object(_) => true,
            Self::Channel(_, prop) => prop == k,
            Self::Section(group) => group.channels.iter().any(|name| name == k),
            _ => false,
        }
    }
    fn each(&self, l: &Layer, mut visit: impl FnMut(&str, &Property)) {
        match self {
            Self::Channel(_, k) => {
                if let Some(p) = l.prop(k) {
                    visit(k, p);
                }
            }
            Self::Section(g) => {
                for k in &g.channels {
                    if let Some(p) = l.prop(k) {
                        visit(k, p);
                    }
                }
            }
            Self::Object(_) => {
                for (k, p) in &l.props {
                    visit(k, p);
                }
            }
            _ => (),
        }
    }
    pub fn in_range(&self, l: &Layer, a: Axis, left: f32, right: f32) -> BTreeSet<KeyRef> {
        let mut found = BTreeSet::new();
        let low = a.time(left).saturating_sub(1);
        let high = a.time(right).saturating_add(1);
        self.each(l, |property, p| {
            let keys = &p.track.keys;
            for key in keys
                .iter()
                .skip(keys.partition_point(|k| k.frame < low))
                .take_while(|k| k.frame <= high)
            {
                if (left..=right).contains(&a.x(key.frame)) {
                    found.insert(KeyRef {
                        layer: l.id.clone(),
                        property: property.into(),
                        time: key.frame,
                    });
                }
            }
        });
        found
    }
    pub fn near(&self, l: &Layer, a: Axis, x: f32) -> BTreeSet<KeyRef> {
        nearest(self.in_range(l, a, x - 5., x + 5.), a.time(x))
    }
    pub fn selected(&self, id: &str, selection: &BTreeSet<KeyRef>) -> BTreeSet<i32> {
        selection
            .iter()
            .filter(|k| k.layer == id && self.channel(&k.property))
            .map(|k| k.time)
            .collect()
    }
}
#[derive(Eq, Hash, PartialEq)]
enum MarkerLane {
    Object,
    Section(LaneSection),
    Property(String),
}
struct Lane {
    layer: Weak<Layer>,
    subset: Vec<String>,
    frames: Vec<i32>,
}
#[derive(Default)]
struct Summary {
    sources: Vec<Weak<Layer>>,
    frames: Vec<i32>,
}
#[derive(Default)]
pub(super) struct Cache {
    lanes: HashMap<(String, MarkerLane), Lane>,
    groups: HashMap<String, Summary>,
}
impl Cache {
    pub fn merged(&mut self, id: &str, layers: &[&Arc<Layer>]) -> &[i32] {
        if self.groups.len() > 512 {
            self.groups.clear()
        }
        let item = self.groups.entry(id.to_owned()).or_default();
        if item.sources.len() != layers.len()
            || item
                .sources
                .iter()
                .zip(layers)
                .any(|(w, l)| w.as_ptr() != Arc::as_ptr(l))
        {
            item.sources = layers.iter().map(|l| Arc::downgrade(l)).collect();
            item.frames.clear();
            for l in layers {
                for prop in l.props.values() {
                    item.frames.extend(prop.track.keys.iter().map(|k| k.frame));
                }
            }
            item.frames.sort_unstable();
            item.frames.dedup();
        }
        &item.frames
    }
    pub fn times(&mut self, l: &Arc<Layer>, target: &Target) -> &[i32] {
        let (tag, subset) = match target {
            Target::Section(g) => (MarkerLane::Section(g.kind), g.channels.as_slice()),
            Target::Channel(_, prop) => (MarkerLane::Property(prop.clone()), &[][..]),
            Target::Object(_) => (MarkerLane::Object, &[][..]),
            _ => return &[],
        };
        if self.lanes.len() > 2048 {
            self.lanes.clear();
        }
        let item = self.lanes.entry((l.id.clone(), tag)).or_insert_with(|| Lane {
            layer: Weak::new(),
            subset: vec![],
            frames: vec![],
        });
        if item.layer.as_ptr() != Arc::as_ptr(l) || item.subset != subset {
            item.layer = Arc::downgrade(l);
            item.subset = Vec::from(subset);
            item.frames.clear();
            target.each(l, |_, p| item.frames.extend(p.track.keys.iter().map(|k| k.frame)));
            if !matches!(target, Target::Channel(..)) {
                item.frames.sort_unstable();
                item.frames.dedup();
            }
        }
        &item.frames
    }
}

#[cfg(test)]
mod tests {
    use super::super::sections::Section;
    use super::*;
    #[test]
    fn visible_title_does_not_decide_the_kind_of_summary() {
        let row = |kind| {
            Target::Section(Section {
                id: "new:effects".into(),
                title: "Effects".into(),
                open: true,
                kind,
                channels: vec![],
            })
        };
        assert!(!row(LaneSection::Other).summary());
        assert!(row(LaneSection::Effects).summary());
    }
    #[test]
    fn summary_only_moves_keys_in_its_section() -> Result<()> {
        let mut l = Arc::new(Layer {
            id: "hero".into(),
            ..Default::default()
        });
        for k in ["x", "y", "z", "glow"] {
            let p = Arc::make_mut(&mut l);
            p.add_prop(k, k, 0., -10., 10., "number");
            p.prop_mut(k)?.set(17, 1., true)?;
        }
        let target = Target::Section(Section {
            id: l.id.clone(),
            title: "Position".into(),
            open: false,
            kind: LaneSection::Other,
            channels: vec!["x".into(), "y".into(), "z".into()],
        });
        let mut cache = Cache::default();
        assert_eq!(cache.times(&l, &target), [17]);
        let a = Axis {
            r: rect(0., 0., 512., 64.),
            start: 0.,
            ppf: 10.,
        };
        let selected = target.near(&l, a, 171.);
        assert_eq!(selected.len(), 3);
        assert!(selected.iter().all(|k| k.time == 17 && k.property != "glow"));
        Arc::make_mut(&mut l).prop_mut("x")?.set(21, 2., true)?;
        assert_eq!(cache.times(&l, &target), [17, 21]);
        assert!(target.near(&l, a, 190.).is_empty());
        let channel = Target::Channel("hero".into(), "y".into());
        assert_eq!(cache.times(&l, &channel), [17]);
        assert_eq!(channel.near(&l, a, 170.).len(), 1);
        Ok(())
    }
}
