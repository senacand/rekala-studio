// SPDX-License-Identifier: MPL-2.0
//! A property's group is shared by the Inspector and timeline. Only the
//! final paint and text search need the human-readable name.
use super::InspectorPage;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PropertyGroup {
    TiltDepth,
    Appearance,
    Armature,
    Audio,
    Background,
    Blendshapes,
    CropMask,
    Effects,
    Fill,
    Font,
    Glow,
    Gradient,
    Karaoke,
    LayerOrder,
    Lens,
    Lighting,
    Material,
    Outline,
    Overrides,
    Paragraph,
    Parameters,
    Puppet,
    Reframe,
    Routing,
    TextShadow,
    LightShadows,
    Size,
    Timing,
    Transform,
    Visibility,
    WriteOn,
    CameraOutput,
}

impl PropertyGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::TiltDepth => "3D tilt & depth",
            Self::Appearance => "Appearance",
            Self::Armature => "Armature",
            Self::Audio => "Audio",
            Self::Background => "Background",
            Self::Blendshapes => "Blendshapes",
            Self::CropMask => "Crop & mask",
            Self::Effects => "Effects",
            Self::Fill => "Fill",
            Self::Font => "Font",
            Self::Glow => "Glow",
            Self::Gradient => "Gradient",
            Self::Karaoke => "Karaoke",
            Self::LayerOrder => "Layer order",
            Self::Lens => "Lens",
            Self::Lighting => "Lighting",
            Self::Material => "Material",
            Self::Outline => "Outline",
            Self::Overrides => "Overrides",
            Self::Paragraph => "Paragraph",
            Self::Parameters => "Parameters",
            Self::Puppet => "Puppet",
            Self::Reframe => "Reframe",
            Self::Routing => "Routing",
            Self::TextShadow => "Shadow",
            Self::LightShadows => "Shadows",
            Self::Size => "Size",
            Self::Timing => "Timing",
            Self::Transform => "Transform",
            Self::Visibility => "Visibility",
            Self::WriteOn => "Write on",
            Self::CameraOutput => InspectorPage::Output.label(),
        }
    }

    pub fn color_channels(self) -> Option<[&'static str; 3]> {
        match self {
            Self::Appearance | Self::Fill => Some(["r", "g", "b"]),
            Self::Karaoke => Some(["accentR", "accentG", "accentB"]),
            Self::Gradient => Some(["endR", "endG", "endB"]),
            Self::TextShadow => Some(["shadeR", "shadeG", "shadeB"]),
            Self::Glow => Some(["glowR", "glowG", "glowB"]),
            Self::Outline => Some(["backR", "backG", "backB"]),
            Self::Background => Some(["boxR", "boxG", "boxB"]),
            _ => None,
        }
    }
}
