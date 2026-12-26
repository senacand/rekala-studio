// SPDX-License-Identifier: MPL-2.0
use super::*;
mod add;
pub(super) use add::AssetPicker;
mod cascade;
mod catalog;
pub(super) mod context;
mod instances;
mod playhead;
mod popup;

mod bar;
mod headings;
pub(super) use bar::Heading;
#[derive(Clone, PartialEq)]
pub(super) struct Entry {
    pub name: String,
    pub icon: Icon,
    badge: &'static str,
    pub action: Action,
    group: &'static str,
    detail: String,
    keywords: String,
    enabled: bool,
}
impl Entry {
    pub(super) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub(super) fn help(mut self, detail: &str) -> Self {
        self.detail = detail.to_owned();
        self
    }
    /// Optional non-keyboard information, e.g. aspect ratio or group name.
    pub(in crate::desktop) fn badge(mut self, text: &'static str) -> Self {
        self.badge = text;
        self
    }
    pub fn new(icon: Icon, name: &str, a: Action) -> Self {
        Self {
            name: name.into(),
            icon,
            badge: "",
            action: a,
            group: "",
            detail: String::new(),
            keywords: String::new(),
            enabled: true,
        }
    }
}
/// Titles are presentation only. Changing a label cannot change placement,
/// width, search behavior or whether an ancestor is still visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Presentation {
    Popup,
    Picker,
    Add,
    Commands,
}
impl Presentation {
    fn modal(self) -> bool {
        self != Self::Popup
    }
    fn width(self) -> f32 {
        match self {
            Self::Commands => 758.,
            Self::Picker | Self::Add => 574.,
            Self::Popup => 342.,
        }
    }
    fn hint(self, title: &str) -> String {
        match self {
            Self::Popup => format!("Search   /   {title}"),
            Self::Add => "Search objects, effects and assets".into(),
            Self::Picker | Self::Commands => title.into(),
        }
    }
}
pub(super) struct Menu {
    pub origin: Pos2,
    pub title: String,
    pub query: String,
    pub selected: usize,
    pub rows: Vec<Entry>,
    // Filtered indices into rows. Filled once on open, then on query edits.
    visible: Vec<usize>,
    pub heading: Option<Heading>,
    pub init: bool,
    // Only the active leaf owns the path. Ancestors keep their own search,
    // scroll and selection state while the child is open.
    parents: Vec<Menu>,
    opener: Option<egui::Id>,
    hover: cascade::Hover,
    hover_delay: Duration,
    pub presentation: Presentation,
    first: usize,
    origin_set: bool,
}

impl App {
    pub(super) fn show_menu(&mut self, title: &str, origin: Pos2, mut rows: Vec<Entry>) {
        let hints = keyboard::Hints::new(self);
        for item in &mut rows {
            if item.badge.is_empty() {
                item.badge = hints.for_action(&item.action);
            }
        }
        self.menu = Some(Menu {
            origin,
            title: title.into(),
            query: String::new(),
            selected: 0,
            rows,
            visible: Vec::new(),
            heading: None,
            init: true,
            parents: Vec::new(),
            opener: None,
            hover: Default::default(),
            hover_delay: cascade::hover_delay(),
            presentation: Presentation::Popup,
            first: 0,
            origin_set: false,
        });
    }
    pub(super) fn preview_quality_menu(&mut self, origin: Pos2) {
        use Action::*;
        let mut rows = MonitorQuality::OPTIONS
            .into_iter()
            .map(|value| {
                let detail = match value {
                    MonitorQuality::Auto => "Reduce detail only if playback falls behind",
                    MonitorQuality::Standard => "Up to 960 px during playback and while paused",
                    MonitorQuality::Detail => "Up to 1920 px for fine edges and text",
                    MonitorQuality::Draft => "Up to 640 px for complex scenes and longer loops",
                    MonitorQuality::Full => "Preview at the full resolution of the scene",
                };
                Entry::new(
                    if value == self.e.quality {
                        Icon::Check
                    } else {
                        Icon::Shot
                    },
                    value.label(),
                    SetQuality(value),
                )
                .info("Preview", detail)
            })
            .collect::<Vec<_>>();
        if self.e.is_open() && self.e.focus.workspace != Workspace::World {
            let active = self.preview.warm;
            rows.push(
                Entry::new(
                    if active { Icon::Stop } else { Icon::Play },
                    if active {
                        "Stop pre-render"
                    } else {
                        "Pre-render from playhead"
                    },
                    PreRender,
                )
                .info("Cache", "Press Esc to stop"),
            );
        }
        let checked = |v| if v { Icon::Check } else { Icon::Blank };
        let view = &self.preview;
        rows.push(
            Entry::new(
                checked(view.rolling),
                "Render ahead during playback",
                PreviewCache(CacheAction::Playing(!view.rolling)),
            )
            .info("Cache", "Prepare upcoming frames in GPU memory while playing"),
        );
        rows.push(
            Entry::new(
                checked(view.idle),
                "Cache while idle",
                PreviewCache(CacheAction::Idle(!view.idle)),
            )
            .info("Cache", "Prepare upcoming frames when paused"),
        );
        let mut storage = vec![];
        for budget in CacheBudget::ALL {
            let gb = budget.gib();
            let name = if budget == CacheBudget::GpuOnly {
                "GPU memory only"
            } else {
                budget.label()
            };
            let cmd = CacheAction::Budget(budget);
            let detail = if gb == 0 {
                "Keep previews in GPU memory".into()
            } else if let Some(n) = view.disk_capacity(gb) {
                format!("Up to {} at this preview size", timecode(n))
            } else {
                "Temporary disk space for pre-rendered frames".into()
            };
            storage.push(
                Entry::new(checked(gb == view.disk_gib), name, PreviewCache(cmd))
                    .info("Temporary previews", detail),
            );
        }
        let hint = if view.disk_gib == 0 {
            "GPU memory only".into()
        } else {
            format!("{} GB temporary disk limit", view.disk_gib)
        };
        rows.push(
            Entry::new(
                Icon::Sliders,
                "Preview storage…",
                More("Preview storage".into(), storage),
            )
            .info("Cache", hint),
        );
        let (resident, disk) = view.frame_counts();
        if resident + disk > 0 {
            rows.push(
                Entry::new(
                    Icon::Trash,
                    "Clear cached frames",
                    PreviewCache(CacheAction::Clear),
                )
                .info("Cache", format!("{resident} in GPU memory · {disk} on disk")),
            );
        }
        self.show_menu("Preview quality", origin, rows);
    }
    pub(super) fn scene_path_menu(&mut self, at: Pos2) {
        use Action::*;
        let Some(sc) = self.e.active() else { return };
        let title = sc.name.clone();
        let mut rows = vec![];
        if let Some(parent) = self
            .e
            .focus
            .parents
            .last()
            .and_then(|parent| self.e.project.source(&parent.source))
        {
            rows.push(Entry::new(Icon::Back, &format!("Back to {}", parent.name), Back));
            if !sc.is_set {
                rows.push(Entry::new(
                    Icon::Layers,
                    "Open on its own",
                    OpenSource(sc.id.clone()),
                ));
            }
        } else if let Some(root) = self.e.project.source("main").filter(|root| root.id != sc.id) {
            rows.push(Entry::new(
                Icon::Back,
                &format!("Return to {}", root.name),
                OpenSource(root.id.clone()),
            ));
        }
        if !sc.is_set {
            rows.push(Entry::new(Icon::Export, "Export scene…", Export));
            rows.push(Entry::new(
                Icon::Portrait,
                "Make vertical short…",
                MakeShort(sc.id.clone()),
            ));
            rows.push(Entry::new(Icon::Fit, "Canvas shape…", SceneSettings));
        }
        rows.push(Entry::new(
            Icon::Edit,
            if sc.is_set {
                "Rename Set…"
            } else {
                "Rename Scene…"
            },
            RenameSource,
        ));
        rows.push(Entry::new(
            Icon::Clock,
            if sc.is_set {
                "Set duration…"
            } else {
                "Scene duration…"
            },
            Duration,
        ));
        rows.push(Entry::new(Icon::FitTime, "Fit to content", Fit));
        if !sc.is_set {
            rows.push(Entry::new(Icon::NewScene, "New Scene…", NewSource(false)));
        }
        rows.push(Entry::new(Icon::World, "New Set…", NewSource(true)));
        rows.push(Entry::new(Icon::Search, "Find scenes and commands…", Commands));
        for source in &self.e.project.sources {
            if source.id != sc.id {
                rows.push(Entry::new(
                    if source.is_set { Icon::World } else { Icon::Clips },
                    &source.name,
                    BrowseSource(source.id.clone()),
                ));
            }
        }
        self.show_menu(&title, at, rows);
    }
    pub(super) fn scene_options(&mut self, at: Pos2) {
        use Action::*;
        let set = self.e.active().is_some_and(|s| s.is_set);
        let mut items = vec![
            Entry::new(Icon::Edit, "Rename…", RenameSource),
            Entry::new(
                Icon::Clock,
                if set {
                    "Set duration…"
                } else {
                    "Scene duration…"
                },
                Duration,
            ),
            Entry::new(Icon::FitTime, "Fit to content", Fit),
        ];
        if !set {
            items.push(Entry::new(Icon::Sliders, "Canvas size…", SceneSettings));
        }
        self.show_menu(if set { "Set settings" } else { "Scene settings" }, at, items);
    }
}
