// SPDX-License-Identifier: MPL-2.0
//! Thumbnails and labels shared by the library and asset Inspector.
use super::*;
impl App {
    pub(in crate::desktop) fn asset_info(&self, x: &Value) -> (Thumbnail, String) {
        let doc = &self.e.project;
        let kind = s(x, "kind");
        let id = s(x, "id");
        let ext = Path::new(media::links::file_label(x))
            .extension()
            .and_then(|p| p.to_str())
            .unwrap_or(kind)
            .to_uppercase();
        let state = self.watcher.state(id);
        if state != media::MediaState::Ready && kind != "video" {
            return (
                Thumbnail::Symbol(Icon::Warn),
                format!("{ext}   ·   {}", state.label()),
            );
        }
        let (thumbnail, info) = match kind {
            "model" => (
                Thumbnail::Symbol(Icon::World),
                format!(
                    "{} bones  /  {} shapes",
                    arr(x, "joints").len().max(int(x, "bones", 0) as usize),
                    arr(x, "morphs").len().max(int(x, "shapes", 0) as usize)
                ),
            ),
            "video" => {
                let state = self.watcher.state(id);
                let suffix = match state {
                    media::MediaState::Ready if media::links::external(x) => "   Linked",
                    media::MediaState::Ready => "",
                    _ => {
                        return (
                            Thumbnail::Symbol(Icon::Link),
                            format!("{}   ·   {}", state.label(), timecode(int(x, "frames", 0))),
                        );
                    }
                };
                (
                    Thumbnail::Symbol(Icon::Clips),
                    format!("{}{suffix}", timecode(int(x, "frames", 0))),
                )
            }
            "audio" => (
                Thumbnail::Audio,
                format!(
                    "{}{}",
                    timecode(int(x, "frames", 0)),
                    if rekala_studio::audio::guide(doc, &self.e.focus).is_some_and(|(l, _)| l.asset == id) {
                        "   Guide"
                    } else {
                        ""
                    }
                ),
            ),
            "image" => (
                Thumbnail::Image,
                format!("{} × {}", int(x, "width", 0), int(x, "height", 0)),
            ),
            "font" => (Thumbnail::Typeface, "Typeface".to_owned()),
            "material" => (
                Thumbnail::Symbol(Icon::Sphere),
                doc.surface_name(s(&x["material"], "shader")).to_string(),
            ),
            "script" | "python" | "look" => {
                let gpu = b(x, "gpu") || kind == "look";
                let label = match s(x, "scriptType") {
                    "surface" => "Surface",
                    "world" => "World",
                    "effect" => "Effect",
                    "transition" => "Transition",
                    "2d" if gpu => "2D shader",
                    "2d" => "2D object",
                    "3d" => "3D object",
                    "unity" => "Material",
                    _ => "Object",
                };
                let status = if gpu {
                    "GPU"
                } else if doc.grants.allowed(&self.e.root, x) {
                    "Allowed"
                } else {
                    "Off"
                };
                let controls = arr(x, "parameters").len();
                (
                    Thumbnail::Extension,
                    format!(
                        "{label}  /  {status}  /  {controls} control{}",
                        if controls == 1 { "" } else { "s" }
                    ),
                )
            }
            _ => (Thumbnail::Extension, kind.to_string()),
        };
        (
            thumbnail,
            if matches!(kind, "script" | "python" | "look") {
                info
            } else {
                format!("{ext}  /  {info}")
            },
        )
    }
}
