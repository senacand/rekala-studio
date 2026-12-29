// SPDX-License-Identifier: MPL-2.0
//! Editor, document, preview and export core. `mcp` adds the automation
//! adapter. The default `desktop` build also enables the graphical shell.
pub mod analysis;
pub mod animation;
pub mod construct;
pub mod editor;
pub mod geometry;
pub mod gpu;
pub mod media;
pub mod model;
mod profile;
pub mod project_io;
pub mod render;
pub mod timeline;

pub mod appearance;
pub mod audio;
pub mod captions;
pub mod clips;
pub mod composition;
pub mod documents;
pub mod encode;
pub mod export;
pub mod extensions;
pub mod folders;
pub mod keyframes;
pub mod library;
#[cfg(feature = "mcp")]
pub mod link;
pub mod lut;
pub mod markers;
pub mod material;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod packages;
pub mod packs;
pub mod puppet;
pub mod recovery;
pub mod retime;
pub mod rhythm;
mod routing;
pub mod runtime;
pub mod scope;
pub mod screens;
pub mod skeleton;
pub mod spatial;
pub mod styles;
pub mod surface;
pub mod tracking;
pub mod transitions;
#[cfg(all(windows, feature = "desktop"))]
pub mod updates;
pub mod viewport;
