// SPDX-License-Identifier: MPL-2.0
//! The same grid is used to pack glyphs at build time and sample them on screen.
#[path = "../../../assets/icon_grid.rs"]
mod atlas;
pub use atlas::{COLS, LARGE};
pub const SMALL: usize = 22;
pub const PAD: usize = 2;
pub const SIZES: [usize; 2] = [16, 18];
