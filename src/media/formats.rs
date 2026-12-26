// SPDX-License-Identifier: MPL-2.0
//! Extension filters are a first pass only. The media reader verifies streams,
//! dimensions and duration. Archives also validate file type, size and grants.
pub const VIDEO: &[&str] = &[
    "mp4", "m4v", "mov", "qt", "webm", "mkv", "avi", "mxf", "mpg", "mpeg", "vob", "ts", "m2ts", "mts", "flv",
    "f4v", "wmv", "asf", "3gp", "3g2", "ogv", "ogg", "dv", "gif", "apng", "nut", "rm", "rmvb", "wtv", "m2v",
];
pub const AUDIO: &[&str] = &[
    "wav", "mp3", "m4a", "flac", "aac", "ogg", "oga", "opus", "aif", "aiff", "aifc", "wma", "ac3", "mka",
    "weba", "eac3", "caf", "au", "w64", "alac", "amr",
];
pub const IMAGE: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"];
/// BMFont source plus its page texture is converted during import. Only the
/// resulting self-contained mvfont is valid as a packaged font asset.
pub const BITMAP_SOURCE: &str = "fnt";
pub const FONT: &[&str] = &["ttf", "otf", "ttc", "mvfont"];
pub const MODEL: &[&str] = &["glb", "fbx", "vrm"];
pub const SCRIPT: &str = "py";
pub const LOOK: &str = "mvlook";
pub const MATERIAL: &str = "mvmat";
pub const LUT: &str = "cube";

pub fn timed(extension: &str) -> bool {
    AUDIO.contains(&extension) || VIDEO.contains(&extension)
}
