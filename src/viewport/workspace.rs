// SPDX-License-Identifier: MPL-2.0
//! Identifiers shared by the desktop, launch options and MCP workspace API.
//! Display labels and logical IDs may change independently. No egui types here.
use super::{Editor, Tool, layout};

#[derive(Debug, Clone, Copy, Default, Eq, Hash, PartialEq)]
pub enum LibraryTab {
    #[default]
    Assets,
    Scenes,
    Sets,
    Text,
    Effects,
    Scripts,
    Layers,
}

impl LibraryTab {
    /// The object tree is also navigable, but lives behind its own command.
    pub const PRIMARY: &'static [Self] = &[
        Self::Assets,
        Self::Scenes,
        Self::Sets,
        Self::Text,
        Self::Effects,
        Self::Scripts,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Assets => "assets",
            Self::Scenes => "scenes",
            Self::Sets => "sets",
            Self::Text => "text",
            Self::Effects => "effects",
            Self::Scripts => "scripts",
            Self::Layers => "layers",
        }
    }
    pub fn from_area(area: &str) -> Option<Self> {
        if area == "captions" {
            return Some(Self::Text);
        }
        Self::PRIMARY
            .iter()
            .copied()
            .chain([Self::Layers])
            .find(|tab| tab.id() == area)
    }
}

/// Keys are ordinal slots. Selection determines what the slot does.
pub const TOOL_KEYS: &[char] = &['W', 'E', 'R', 'T'];

pub fn tool_for(e: &Editor, key: &str) -> Option<&'static Tool> {
    let mut chars = key.chars();
    let letter = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let slot = TOOL_KEYS.iter().position(|&k| k == letter)?;
    layout(e).get(slot)
}

pub fn tool_key(e: &Editor, mode: &str) -> Option<char> {
    key_in(layout(e), mode)
}

fn key_in(tools: &[Tool], mode: &str) -> Option<char> {
    let slot = tools.iter().position(|t| t.mode.id() == mode)?;
    TOOL_KEYS.get(slot).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_library_page_is_addressable_without_its_label() {
        for tab in LibraryTab::PRIMARY.iter().copied().chain([LibraryTab::Layers]) {
            assert_eq!(LibraryTab::from_area(tab.id()), Some(tab));
        }
        assert_eq!(LibraryTab::from_area("captions"), Some(LibraryTab::Text));
        assert_eq!(LibraryTab::from_area(""), None);
        assert_eq!(LibraryTab::from_area("Scripts"), None);
    }
    #[test]
    fn adjustment_shortcut_follows_the_selection() {
        use crate::viewport::{CAMERA, CUSTOM, SPOT};
        assert_eq!(key_in(SPOT, "adjust"), Some('R'));
        assert_eq!(key_in(CUSTOM, "adjust"), Some('T'));
        assert_eq!(key_in(CAMERA, "adjust"), None);
        assert_eq!(key_in(CAMERA, "lens"), Some('R'));
    }
    #[test]
    fn all_tool_layouts_fit_the_shared_slots() {
        use super::super::{CAMERA, CUSTOM, DEFAULT, POINT, SPOT, SUN};
        for tools in [DEFAULT, CAMERA, SUN, SPOT, POINT, CUSTOM] {
            assert!(tools.len() <= TOOL_KEYS.len());
        }
    }
}
