// SPDX-License-Identifier: MPL-2.0
//! Choices shared by desktop commands and automation. The editor owns these
//! concepts. Only the transport translates a request from its wire format.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackFilter {
    #[default]
    All,
    World,
    Canvas,
    Audio,
    Selection,
}

impl TrackFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All objects",
            Self::World => "3D",
            Self::Canvas => "2D",
            Self::Audio => "Audio",
            Self::Selection => "Selected only",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PropertyView {
    #[default]
    Compact,
    Grouped,
    Animated,
    Modified,
}
impl PropertyView {
    pub const ALL: [Self; 4] = [Self::Compact, Self::Grouped, Self::Animated, Self::Modified];
    pub fn code(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Grouped => "grouped",
            Self::Animated => "animated",
            Self::Modified => "modified",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Compact => "Compact properties",
            Self::Grouped => "All properties",
            Self::Animated => "Animated properties",
            Self::Modified => "Modified properties",
        }
    }
    pub fn narrowed(self) -> bool {
        matches!(self, Self::Animated | Self::Modified)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrackView {
    Fit,
    Range { first: i32, last: i32 },
    Filter(TrackFilter),
    Properties(PropertyView),
    Pin { channel: String, enabled: bool },
    ClearPins,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CacheBudget {
    GpuOnly,
    #[default]
    Four,
    Twelve,
    TwentyFour,
}

impl CacheBudget {
    pub const ALL: [Self; 4] = [Self::GpuOnly, Self::Four, Self::Twelve, Self::TwentyFour];
    pub fn gib(self) -> u32 {
        match self {
            Self::GpuOnly => 0,
            Self::Four => 4,
            Self::Twelve => 12,
            Self::TwentyFour => 24,
        }
    }
    pub fn from_gib(value: u32) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.gib() == value)
            .unwrap_or_default()
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::GpuOnly => "GPU only",
            Self::Four => "4 GB",
            Self::Twelve => "12 GB",
            Self::TwentyFour => "24 GB",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheAction {
    Start,
    Stop,
    Clear,
    Idle(bool),
    Playing(bool),
    Budget(CacheBudget),
}
