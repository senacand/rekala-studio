// SPDX-License-Identifier: MPL-2.0
//! View and selection state. Only Focus is captured by undo, never the
//! user's global monitor settings, clipboard or navigation bookmarks.
use super::*;
use crate::{geometry::Lens, timeline::KeyRef};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Workspace {
    World,
    #[default]
    Canvas,
    /// Composite the active placement in context, retaining the editing view
    /// to which the Preview button or Tab should return.
    Preview {
        from_world: bool,
    },
}
impl Workspace {
    pub fn preview(self) -> Self {
        Self::Preview {
            from_world: self.editing() == Self::World,
        }
    }
    pub fn editing(self) -> Self {
        match self {
            Self::Preview { from_world: true } => Self::World,
            Self::Preview { from_world: false } => Self::Canvas,
            v => v,
        }
    }
    pub fn previewing(self) -> bool {
        matches!(self, Self::Preview { .. })
    }
    pub fn view_name(self) -> &'static str {
        match self {
            Self::World => "scene",
            Self::Canvas => "canvas",
            Self::Preview { .. } => "shot",
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MonitorQuality {
    #[default]
    Auto,
    Detail,
    Standard,
    Draft,
    Full,
}
impl MonitorQuality {
    pub const OPTIONS: [Self; 5] = [Self::Auto, Self::Detail, Self::Standard, Self::Draft, Self::Full];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Detail => "Detail",
            Self::Standard => "Standard",
            Self::Draft => "Draft",
            Self::Full => "Full",
        }
    }
    pub fn size(self, source: [u32; 2], strained: bool) -> [u32; 2] {
        match self {
            Self::Full => source,
            Self::Detail => crate::media::fit(source, 1920),
            Self::Draft => crate::media::fit(source, 640),
            Self::Auto if strained => crate::media::fit(source, 640),
            _ => crate::media::fit(source, 960),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    pub source: String,
    pub layer: String,
    pub time: i32,
    pub workspace: Workspace,
}
#[derive(Clone, Debug)]
pub struct Focus {
    pub source: String,
    pub time: i32,
    pub parents: Vec<Visit>,
    pub selected: Vec<String>,
    pub active_mark: String,
    pub channel: String,
    pub keys: BTreeSet<KeyRef>,
    pub workspace: Workspace,
    pub inspect: Lens,
    pub range: Option<[i32; 2]>,
    pub looping: bool,
    pub playing: bool,
}
impl Default for Focus {
    fn default() -> Self {
        Self {
            source: "main".into(),
            time: 0,
            parents: vec![],
            selected: vec![],
            active_mark: String::new(),
            channel: String::new(),
            keys: BTreeSet::new(),
            workspace: Workspace::Canvas,
            inspect: Lens::default(),
            range: None,
            looping: true,
            playing: false,
        }
    }
}
impl Focus {
    /// Marks include both endpoints. A single frame is a valid range.
    pub(super) fn checked_range(marks: Option<[i32; 2]>, ticks: i32) -> Option<[i32; 2]> {
        marks.filter(|&[start, end]| start >= 0 && start <= end && end < ticks)
    }

    pub fn play_range(&self, scene: &Source) -> [i32; 2] {
        Self::checked_range(self.range, scene.ticks).unwrap_or([0, scene.ticks.saturating_sub(1).max(0)])
    }

    pub fn location(&self) -> String {
        let Some(root) = self.parents.first() else {
            return self.source.clone();
        };
        let mut path = root.source.clone();
        for step in &self.parents {
            path.push('/');
            path.push_str(&step.layer);
        }
        path
    }
    pub fn primary(&self) -> &str {
        self.selected.last().map_or("", String::as_str)
    }
    pub fn select(&mut self, ids: Vec<String>) {
        self.selected = ids;
        self.keys.clear();
        self.channel.clear();
    }
    pub fn click(&mut self, id: &str, extend: bool, range: bool, sc: &Source) {
        if range
            && let Some(first) = sc.layers.iter().position(|x| x.id == self.primary())
            && let Some(end) = sc.layers.iter().position(|x| x.id == id)
        {
            let mut sel = sc
                .layers
                .iter()
                .skip(first.min(end))
                .take(first.abs_diff(end) + 1)
                .filter(|r| !r.effect() && r.kind != "output" && r.id != id)
                .map(|r| r.id.clone())
                .collect::<Vec<_>>();
            sel.push(id.to_owned());
            self.select(sel);
            return;
        }
        if extend {
            if self.selected.iter().any(|x| x == id) {
                self.selected.retain(|x| x != id);
            } else {
                self.selected.push(id.into());
            }
            self.keys.clear();
            self.channel.clear();
        } else {
            self.select(vec![id.into()]);
        }
    }
    pub fn repair(&mut self, doc: &Project) {
        let Some(sc) = doc
            .source(&self.source)
            .or_else(|| doc.source("main"))
            .or_else(|| doc.sources.first().map(Arc::as_ref))
        else {
            *self = Self::default();
            return;
        };
        if sc.id != self.source {
            self.source = sc.id.clone();
            self.parents.clear();
        }
        if sc.is_set {
            self.workspace = Workspace::World
        }
        self.time = self.time.clamp(0, sc.ticks.saturating_sub(1).max(0));
        self.selected.retain(|id| sc.layer(id).is_some());
        self.keys.retain(|k| {
            sc.layer(&k.layer)
                .and_then(|l| l.prop(&k.property))
                .is_some_and(|p| p.track.key(k.time))
        });
        self.range = Self::checked_range(self.range, sc.ticks);
        self.parents
            .retain(|p| doc.source(&p.source).and_then(|s| s.layer(&p.layer)).is_some());
    }
}
