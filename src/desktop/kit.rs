// SPDX-License-Identifier: MPL-2.0
//! Domain presentation belongs here. The component crate cannot see a layer,
//! a project or editor state.
use super::{CursorIcon, Layer, Painter, Pos2, Rect, Stroke, pos2, s, vec2};
pub use mv_studio_ui::*;

pub trait LayerColors {
    fn track_tint(self, layer: &Layer) -> Color;
    fn by_layer(self, layer: &Layer) -> Color;
}
impl LayerColors for Palette {
    fn track_tint(self, l: &Layer) -> Color {
        if l.kind == "audio" {
            self.audio_wave
        } else if l.light() {
            self.theme(0x843d20, 0xffb298)
        } else if l.world() {
            self.theme(0x185497, 0x8cc9ff)
        } else if l.canvas() {
            self.theme(0x764900, 0xf6c66d)
        } else {
            self.theme(0x5f3d99, 0xc6b0ff)
        }
    }
    fn by_layer(self, r: &Layer) -> Color {
        match r.kind.as_str() {
            "camera" | "feed" => self.teal,
            "audio" => self.green,
            "text" | "ellipse" | "solid" | "image" | "video" => self.amber,
            "effect" | "output" => self.violet,
            "point" | "directional" | "spot" => self.track_tint(r),
            "set" => self.teal,
            "scene" => self.amber,
            _ => self.blue,
        }
    }
}
pub fn symbol(r: &Layer) -> Icon {
    kind_symbol(&r.kind)
}
pub fn kind_symbol(kind: &str) -> Icon {
    match kind {
        "output" => Icon::Shot,
        "camera" => Icon::Shot,
        "feed" => Icon::Feed,
        "text" => Icon::Type,
        "audio" => Icon::Music,
        "video" => Icon::Clips,
        "image" => Icon::Picture,
        "point" => Icon::Bulb,
        "spot" => Icon::Lens,
        "directional" => Icon::Sun,
        "script" | "script3d" => Icon::Script,
        "scene" => Icon::Layers,
        "ellipse" => Icon::Circle,
        "cube" | "set" | "model" => Icon::World,
        "plane" | "floor" => Icon::Plane,
        "sphere" => Icon::Sphere,
        "cylinder" => Icon::Cylinder,
        "effect" => Icon::Sparkles,
        _ => Icon::Square,
    }
}
pub fn to_unit(r: Rect, p: Pos2) -> glam::Vec2 {
    glam::Vec2::new(
        (p.x - r.left()) / r.width().max(1.),
        (p.y - r.top()) / r.height().max(1.),
    )
}
pub fn to_screen(r: Rect, pt: glam::Vec2) -> Pos2 {
    r.min + vec2(pt.x * r.width(), pt.y * r.height())
}
/// A selectable object is under the pointer. Reserve movement feedback
/// for a committed drag. Edge and tool affordances take precedence.
pub fn object_cursor(dragging: bool) -> CursorIcon {
    if dragging {
        CursorIcon::Grabbing
    } else {
        CursorIcon::Default
    }
}
pub fn value_str(v: f64) -> String {
    if v.abs() < 0.0005 {
        return "0".into();
    }
    format!("{v:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// Same category marks in the tree and track headers, independent of
/// the more specific command icon used by Add or the Inspector.
pub fn layer_glyph(kit: &Kit, p: &Painter, at: Pos2, l: &Layer, color: Color) {
    let panel = kit.colors.panel;
    let mark = pos2(at.x.round(), at.y.round());
    let x = mark.x - 8.;
    let y = mark.y;
    let block = |a: f32, b: f32, w: f32, h: f32, tone: Color| fill(p, rect(x + a, y + b, w, h), tone);
    let jewel = |a: f32, b: f32, r: f32, tone: Color| draw_diamond(p, pos2(x + a, y + b), r, tone, true);
    match l.kind.as_str() {
        "output" => {
            block(0., -6., 16., 11., color);
            block(2., -4., 12., 7., panel);
            block(5., 6., 6., 1.5, color);
        }
        "feed" => {
            block(0., -6., 16., 12., color);
            block(2., -4., 12., 8., panel);
            for i in 0..3 {
                let i = i as f32;
                block(6. + i * 2., -3. + i, 2., 6. - i * 2., color);
            }
        }
        "camera" => {
            block(0., -5., 11., 10., color);
            block(2., -3., 7., 6., panel);
            for i in 0..4 {
                let i = i as f32;
                block(12. + i, -2. - i, 1., 4. + i * 2., color);
            }
        }
        "audio" => kit.icon(p, mark, Icon::Music, 16., color),
        _ if l.effect() => {
            jewel(7.5, 0.5, 5., color);
            jewel(13., -4., 3., color);
        }
        _ if l.light() => {
            for dir in [vec2(7.5, 0.), vec2(0., 7.5), vec2(5.4, 5.4), vec2(-5.4, 5.4)] {
                p.line_segment([mark - dir, mark + dir], Stroke::new(1.45, color));
            }
            jewel(8., 0., 6., panel);
            jewel(8., 0., 3.5, color);
        }
        _ if s(&l.meta, "type") == "Character" => {
            block(5., -7., 6., 6., color);
            block(2., 1., 12., 6., color);
        }
        _ if s(&l.meta, "type") == "Animation" => jewel(8., 0., 5.65, color),
        _ if s(&l.meta, "type") == "Mesh" => {
            jewel(7.5, 0.5, 7.7, color);
            jewel(7.5, 0.5, 4.9, panel);
        }
        _ => {
            block(1., -6., 13., 12., color);
            block(3., -4., 9., 8., panel);
            block(5., -2., 5., 4., color);
        }
    }
}
