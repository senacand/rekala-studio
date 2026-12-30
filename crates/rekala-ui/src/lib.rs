// SPDX-License-Identifier: MPL-2.0
//! Shared desktop components. This crate depends on egui, never on the editor.
//! Callers own state and actions. Widgets take the current value and return
//! a response, so the same controls work in toolbars, scrollers and dialogs.
use egui::{
    Align2, CursorIcon, FontId, Key, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
    pos2, vec2,
};
use std::collections::HashMap;

mod button;
mod choices;
mod disclosure;
mod dropdown;
mod field;
mod form;
mod grid;
mod icons;
mod ink;
mod interaction;
pub mod metrics;
mod modal;
mod number;
mod palette;
mod panel;
mod picker;
mod primitives;
mod resources;
mod segments;
mod select;
mod settings;
mod slider;
mod status;
mod tool_row;
mod typography;

use interaction::*;

pub use button::*;
pub use choices::Switch;
pub use disclosure::DisclosureState;
pub use dropdown::Dropdown;
pub use field::*;
pub use form::Form;
pub use icons::Icon;
pub use interaction::focus_ring;
pub use modal::ModalStyle;
pub use number::{AdjustmentLayout, NumberField};
pub use palette::*;
pub use panel::*;
pub use picker::{Choice, List};
pub use primitives::*;
pub use resources::load;
pub use segments::segments;
pub use select::popup_open;
pub use settings::{Setting, SettingsPage};
pub use slider::{Slider, dragging_slider};
pub use tool_row::ToolRow;
pub use typography::*;

/// Construct once per egui context. All components share the same fonts,
/// textures, color roles and theme.
pub struct Kit {
    button_ink: ink::ButtonInk,
    pub colors: Palette,
    atlas: [egui::TextureHandle; 2],
    native: [egui::TextureHandle; 2],
    dark: resources::Wordmarks,
    light: resources::Wordmarks,
    pub mark: egui::TextureHandle,
}

#[cfg(test)]
mod tests;

// Keep the contributor examples executable without shipping the manual.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/design-system.md")]
mod manual {}
