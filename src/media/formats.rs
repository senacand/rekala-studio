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
/// resulting self-contained rekalafont is valid as a packaged font asset.
pub const BITMAP_SOURCE: &str = "fnt";
pub const FONT: &[&str] = &["ttf", "otf", "ttc", BITMAP.preferred, BITMAP.legacy];
/// Offer current formats in the file chooser. An explicit selection through
/// All files still goes through the same compatibility checks as an import.
pub fn font_picker_extensions() -> Vec<&'static str> {
    FONT.iter()
        .copied()
        .filter(|&extension| extension != BITMAP.legacy)
        .chain([BITMAP_SOURCE])
        .collect()
}

pub fn is_font_input(path: impl AsRef<std::path::Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            e.eq_ignore_ascii_case(BITMAP_SOURCE) || FONT.iter().any(|ext| e.eq_ignore_ascii_case(ext))
        })
}

pub const MODEL: &[&str] = &["glb", "fbx", "vrm"];
pub const SCRIPT: &str = "py";
/// Write the preferred spelling for new files. Readers accept either spelling
/// and always pass the original path through to the parser and save logic.
#[derive(Clone, Copy, Debug)]
pub struct StudioFormat {
    pub preferred: &'static str,
    pub legacy: &'static str,
}
impl StudioFormat {
    const fn new(preferred: &'static str, legacy: &'static str) -> Self {
        Self { preferred, legacy }
    }
    pub const fn extensions(self) -> [&'static str; 2] {
        [self.preferred, self.legacy]
    }
    pub fn accepts(self, ext: &str) -> bool {
        self.extensions().iter().any(|s| ext.eq_ignore_ascii_case(s))
    }
    pub fn matches(self, path: impl AsRef<std::path::Path>) -> bool {
        path.as_ref()
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| self.accepts(s))
    }
}
pub const PROJECT: StudioFormat = StudioFormat::new("rekala", "mvstudio");
pub const SCENE: StudioFormat = StudioFormat::new("rekalascene", "mvscene");
pub const PACKAGE: StudioFormat = StudioFormat::new("rekalapackage", "mvpackage");
pub const LOOK: StudioFormat = StudioFormat::new("rekalalook", "mvlook");
pub const MATERIAL: StudioFormat = StudioFormat::new("rekalamat", "mvmat");
pub const BITMAP: StudioFormat = StudioFormat::new("rekalafont", "mvfont");

pub fn is_source(file: impl AsRef<std::path::Path>) -> bool {
    let path = file.as_ref();
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(SCRIPT)) || LOOK.matches(path)
}

pub const LUT: &str = "cube";

pub fn timed(extension: &str) -> bool {
    AUDIO.contains(&extension) || VIDEO.contains(&extension)
}
