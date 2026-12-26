// SPDX-License-Identifier: MPL-2.0
//! An inspector page has a stable identity across desktop widgets, command-line
//! options and workspace requests. Property routing also drives the timeline.
use super::Layer;
mod groups;
use PropertyGroup as Group;
pub use groups::PropertyGroup;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum InspectorPage {
    #[default]
    General,
    Text,
    Style,
    Motion,
    Layer,
    Camera,
    Output,
    Transform,
    Materials,
    Bones,
    Shapes,
    Audio,
    Tracking,
    Speed,
}

impl InspectorPage {
    const TEXT: &'static [Self] = &[Self::Text, Self::Style, Self::Motion, Self::Layer];
    const MODEL: &'static [Self] = &[Self::Transform, Self::Materials, Self::Bones, Self::Shapes];
    const CAMERA: &'static [Self] = &[Self::Camera, Self::Output];

    pub fn tabs(layer: &Layer) -> &'static [Self] {
        match layer.kind.as_str() {
            "text" => Self::TEXT,
            "camera" => Self::CAMERA,
            "model" => Self::MODEL,
            _ if layer.material_target() && layer.world() && layer.kind != "output" => {
                &[Self::Layer, Self::Materials]
            }
            _ => &[],
        }
    }
    pub fn enabled(self, layer: &Layer) -> bool {
        match self {
            Self::Bones => layer.order.iter().any(|key| is_joint(key)),
            Self::Shapes => layer.order.iter().any(|key| is_shape(key)),
            _ => true,
        }
    }
    // The first field is a wire ID. Keep existing values, including spaces.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::General => ("", ""),
            Self::Text => ("text", "Text"),
            Self::Style => ("style", "Style"),
            Self::Motion => ("motion", "Motion"),
            Self::Layer => ("layer", "Layer"),
            Self::Camera => ("3d camera", "3D Camera"),
            Self::Output => ("2d output", "2D Output"),
            Self::Transform => ("transform", "Transform"),
            Self::Materials => ("materials", "Materials"),
            Self::Bones => ("bones", "Bones"),
            Self::Shapes => ("shapes", "Shapes"),
            Self::Audio => ("audio", "Audio"),
            Self::Tracking => ("tracking", "Tracking"),
            Self::Speed => ("speed", "Speed"),
        }
    }
    pub fn id(self) -> &'static str {
        self.names().0
    }
    pub fn label(self) -> &'static str {
        self.names().1
    }
    pub fn from_argument(arg: &str) -> Option<Self> {
        Self::TEXT
            .iter()
            .chain(Self::CAMERA)
            .chain(Self::MODEL)
            .copied()
            .chain([Self::Audio, Self::Tracking, Self::Speed])
            .find(|page| page.label().eq_ignore_ascii_case(arg) || page.id().eq_ignore_ascii_case(arg))
    }
    pub fn text_page(id: &str) -> Option<Self> {
        Self::TEXT.iter().copied().find(|p| p.id() == id)
    }
    pub fn camera_slot(self) -> usize {
        usize::from(self == Self::Output)
    }
}

pub fn is_joint(id: &str) -> bool {
    matches!(id.as_bytes(), [b'j', b'0'..=b'9', ..]) || id.starts_with("bone")
}
pub fn is_shape(id: &str) -> bool {
    matches!(id.as_bytes(), [b'm', b'0'..=b'9', ..]) || id.starts_with("shape")
}

pub fn channel(l: &Layer, key: &str) -> (InspectorPage, PropertyGroup) {
    if key == "puppetMix" || key.starts_with("pin_") {
        return (
            if l.kind == "text" {
                InspectorPage::Motion
            } else {
                InspectorPage::Layer
            },
            Group::Puppet,
        );
    }
    if key.starts_with("mat_") {
        return (InspectorPage::Materials, Group::Overrides);
    }
    if key.starts_with("material_") || key == "materialOn" {
        return (
            if l.kind == "model" {
                InspectorPage::Transform
            } else {
                InspectorPage::Layer
            },
            Group::Material,
        );
    }
    if l.effect() {
        return (
            InspectorPage::General,
            match key {
                "enabled" => Group::Visibility,
                "order" | "scope" | "fxRegion" => Group::Routing,
                _ => Group::Parameters,
            },
        );
    }
    if l.kind == "camera" {
        match key {
            "enabled" | "backgroundMode" => return (InspectorPage::Camera, Group::Visibility),
            "fov" | "defocus" | "focusDistance" | "focusRange" | "near" | "far" => {
                return (InspectorPage::Camera, Group::Lens);
            }
            _ => (),
        }
    }
    if l.canvas() && !l.world() {
        match key {
            "rx" | "ry" | "z" => return (InspectorPage::Layer, Group::TiltDepth),
            "width" | "height" => return (InspectorPage::Layer, Group::Size),
            "r" | "g" | "b" if l.kind != "text" => return (InspectorPage::Layer, Group::Appearance),
            _ => (),
        }
    }
    if l.light() {
        if key.starts_with("shadow") {
            return (InspectorPage::Layer, Group::LightShadows);
        }
        if matches!(
            key,
            "intensity" | "power" | "range" | "radius" | "beam" | "coneAngle" | "coneSoft"
        ) {
            return (InspectorPage::Layer, Group::Lighting);
        }
    }
    if l.world() && l.kind != "text" && matches!(key, "r" | "g" | "b") {
        return (
            if l.kind == "model" {
                InspectorPage::Transform
            } else {
                InspectorPage::Layer
            },
            Group::Appearance,
        );
    }
    let (tab, section) = match key {
        "visible" | "enabled" => (InspectorPage::Layer, Group::Visibility),
        "x" | "y" | "z" | "rx" | "ry" | "rz" | "scale" | "width" | "height" | "aimX" | "aimY" | "aimZ"
        | "bank" | "fov" => (InspectorPage::Layer, Group::Transform),
        "clipLeft" | "clipRight" | "clipTop" | "clipBottom" | "outClipLeft" | "outClipRight"
        | "outClipTop" | "outClipBottom" | "flipX" | "flipY" | "channel" | "invert" | "feather"
        | "shortCorner" => (InspectorPage::Layer, Group::CropMask),
        "round" if l.kind != "text" => (InspectorPage::Layer, Group::CropMask),
        "holdFrame" | "outSpan" | "outU" | "outV" => (InspectorPage::Layer, Group::Reframe),
        "letters" | "softness" => (InspectorPage::Motion, Group::WriteOn),
        "highlight" | "currentOnly" | "accentR" | "accentG" | "accentB" => {
            (InspectorPage::Motion, Group::Karaoke)
        }
        "readUnit" => (InspectorPage::Motion, Group::Timing),
        "text" | "weight" | "fontSize" | "italic" | "underline" | "capital" | "strike" => {
            (InspectorPage::Text, Group::Font)
        }
        "align" | "wrap" | "leading" | "spacing" | "arc" | "wander" | "letterSeed" => {
            (InspectorPage::Text, Group::Paragraph)
        }
        "opacity" | "blend" | "outOpacity" | "outFlip" => (InspectorPage::Layer, Group::Appearance),
        "r" | "g" | "b" | "fillOpacity" => (InspectorPage::Style, Group::Fill),
        "gradient" | "gradientAngle" | "endR" | "endG" | "endB" => (InspectorPage::Style, Group::Gradient),
        "shadow" | "shadeR" | "shadeG" | "shadeB" | "shadowX" | "shadowY" | "shadowBlur" => {
            (InspectorPage::Style, Group::TextShadow)
        }
        "glow" | "glowR" | "glowG" | "glowB" | "glowSize" => (InspectorPage::Style, Group::Glow),
        "stroke" | "backR" | "backG" | "backB" => (InspectorPage::Style, Group::Outline),
        "padX" | "padY" | "round" | "plate" | "boxR" | "boxG" | "boxB" => {
            (InspectorPage::Style, Group::Background)
        }
        "pan" | "mute" | "gainDb" | "trimDb" | "duckDb" => (InspectorPage::Audio, Group::Audio),
        "sizeX" | "sizeY" | "sizeZ" => (InspectorPage::Layer, Group::Size),
        "outX" | "outY" | "outWidth" | "outHeight" | "outRz" => (InspectorPage::Output, Group::Transform),
        "inCamera" | "afterLayer" | "renderLayer" | "subject" => (InspectorPage::Layer, Group::LayerOrder),
        "castShadow" | "lit" => (InspectorPage::Layer, Group::Lighting),
        _ if is_joint(key) => (InspectorPage::Bones, Group::Armature),
        _ if is_shape(key) => (InspectorPage::Shapes, Group::Blendshapes),
        _ => (InspectorPage::Layer, Group::Parameters),
    };
    (
        match l.kind.as_str() {
            "camera" => {
                if key.starts_with("out") {
                    InspectorPage::Output
                } else {
                    InspectorPage::Camera
                }
            }
            "model" if !matches!(tab, InspectorPage::Bones | InspectorPage::Shapes) => {
                InspectorPage::Transform
            }
            "scene" | "video" if tab != InspectorPage::Audio => InspectorPage::Layer,
            _ => tab,
        },
        section,
    )
}

/// Camera position and the position of its rendered image are different tracks.
pub fn timeline_group(l: &Layer, key: &str) -> PropertyGroup {
    match channel(l, key) {
        (InspectorPage::Output, Group::Transform) => Group::CameraOutput,
        (_, group) => group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Catalog;
    use anyhow::Result;
    #[test]
    fn page_ids_are_unambiguous_and_workspace_text_commands_are_scoped() {
        for page in InspectorPage::TEXT
            .iter()
            .chain(InspectorPage::CAMERA)
            .chain(InspectorPage::MODEL)
            .copied()
            .chain([
                InspectorPage::Audio,
                InspectorPage::Tracking,
                InspectorPage::Speed,
            ])
        {
            assert_eq!(InspectorPage::from_argument(page.label()), Some(page));
            assert_eq!(InspectorPage::from_argument(page.id()), Some(page));
            assert_eq!(
                InspectorPage::text_page(page.id()).is_some(),
                InspectorPage::TEXT.contains(&page)
            );
        }
    }
    #[test]
    fn every_tabbed_property_has_a_page_and_a_timeline_section() -> Result<()> {
        let lib = Catalog::load()?;
        for kind in ["model", "camera", "text", "cube", "sphere", "floor", "plane"] {
            let l = lib.create(kind, "Object", 60)?;
            let tabs = InspectorPage::tabs(&l);
            for key in &l.order {
                let (page, _) = channel(&l, key);
                assert!(
                    tabs.is_empty() || tabs.contains(&page),
                    "{kind}.{key} points to {page:?}"
                );
                assert!(!timeline_group(&l, key).label().is_empty());
            }
        }
        let mut title = lib.create("text", "Title", 60)?;
        title.place(true)?;
        assert_eq!(channel(&title, "r").0, InspectorPage::Style);
        assert_eq!(channel(&title, "pin_1_x"), (InspectorPage::Motion, Group::Puppet));
        let camera = lib.create("camera", "Shot", 60)?;
        assert_eq!(timeline_group(&camera, "x"), Group::Transform);
        assert_eq!(timeline_group(&camera, "outX"), Group::CameraOutput);
        assert_eq!(
            channel(&camera, "outX"),
            (InspectorPage::Output, Group::Transform)
        );
        assert_eq!(
            Group::TextShadow.color_channels(),
            Some(["shadeR", "shadeG", "shadeB"])
        );
        assert!(Group::LightShadows.color_channels().is_none());
        Ok(())
    }
}
