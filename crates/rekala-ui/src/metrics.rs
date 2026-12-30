// SPDX-License-Identifier: MPL-2.0
//! Repeated control dimensions in egui points. Local illustrations and
//! one-off panel geometry stay with the view that draws them.
pub const COMPACT: f32 = 12.;
pub const BODY: f32 = 13.;
pub const ACTION: f32 = 14.;
pub const TITLE: f32 = 19.;
pub const ICON: f32 = 16.;
pub const LARGE_ICON: f32 = 18.;
pub const CONTROL_HEIGHT: f32 = 29.;
pub const GAP: f32 = 4.;
pub const GROUP_GAP: f32 = 8.;
pub const FORM_INSET: f32 = 24.;
pub const UNDERLINE: f32 = 2.;

/// Minimum width of the interactive track, excluding the thumb overhang.
pub const ADJUSTMENT_TRACK: f32 = 56.;
/// A narrow Inspector cell must still leave room for the check and a label.
pub const CHOICE_WIDTH: f32 = 176.;
/// Keep fixed, single-value lists local. Long lists use the searchable picker.
pub const INLINE_CHOICES: usize = 12;
