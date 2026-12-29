// SPDX-License-Identifier: MPL-2.0
//! Matching text measurement and rendering at fractional scales.
use super::*;
pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}
// Match the desktop font rasterizer at fractional workspace sizes. Text
// measurements and painting must use the same physical glyph size.
pub(crate) fn label_font(p: &Painter, size: f32) -> FontId {
    let scale = p.pixels_per_point();
    font(if scale < 1. {
        (size * scale).round_ties_even().max(8.) / scale
    } else {
        size
    })
}
pub(crate) fn label_anchor(p: &Painter, r: Rect, align: Align2, face: &FontId) -> Pos2 {
    let mut at = align.pos_in_rect(&r);
    // At 10 physical pixels Plus Jakarta Sans centers half a pixel
    // below the icon next to it. Smaller sizes have a different ascent.
    let scale = p.pixels_per_point();
    if scale < 1. && (face.size * scale).round() == 10. && align.y() == egui::Align::Center {
        at.y -= 0.5 / scale;
    }
    at
}
pub fn offset_text(p: &Painter, r: Rect, align: Align2, txt: &str, size: f32, c: Color) {
    if txt.is_empty() || !r.is_positive() {
        return;
    }
    let face = label_font(p, size);
    let at = label_anchor(p, r, align, &face);
    p.with_clip_rect(r).text(at, align, txt, face, c);
}
pub fn label(p: &Painter, r: Rect, txt: &str, size: f32, c: Color) {
    offset_text(p, r, Align2::LEFT_CENTER, txt, size, c)
}
pub fn center(p: &Painter, r: Rect, txt: &str, size: f32, c: Color) {
    offset_text(p, r, Align2::CENTER_CENTER, txt, size, c)
}
pub fn right(p: &Painter, r: Rect, txt: &str, size: f32, c: Color) {
    offset_text(p, r, Align2::RIGHT_CENTER, txt, size, c)
}
pub fn measure(p: &Painter, txt: &str, size: f32) -> f32 {
    let width = p
        .layout_no_wrap(txt.into(), label_font(p, size), Color::WHITE)
        .size()
        .x;
    if p.pixels_per_point() < 1. {
        width.ceil()
    } else {
        width
    }
}
/// Ellipsize on grapheme boundaries. Bounded binary search avoids laying
/// out every prefix of a long asset name each time a panel is resized.
pub(super) fn fit_caption<'a>(p: &Painter, txt: &'a str, size: f32, width: f32) -> std::borrow::Cow<'a, str> {
    use std::borrow::Cow;
    use unicode_segmentation::UnicodeSegmentation as _;
    if measure(p, txt, size) <= width {
        return Cow::Borrowed(txt);
    }
    if measure(p, "…", size) > width {
        return Cow::Borrowed("");
    }
    // The menu and inspector show the full name on hover.
    let ends = txt
        .grapheme_indices(true)
        .take(256)
        .map(|(start, _)| start)
        .collect::<Vec<_>>();
    let mut caption = String::new();
    let count = ends.partition_point(|&end| {
        caption.clear();
        caption.push_str(&txt[..end]);
        caption.push('…');
        measure(p, &caption, size) <= width
    });
    if let Some(end) = ends.get(count.saturating_sub(1)) {
        caption.clear();
        caption.push_str(&txt[..*end]);
        caption.push('…');
    }
    Cow::Owned(caption)
}
pub fn ellipsis(p: &Painter, txt: &str, size: f32, width: f32) -> String {
    fit_caption(p, txt, size, width).into_owned()
}
/// Keep the file name and its nearest folders visible, including the extension
/// when a single name is too wide. Callers should show the full path on hover.
pub fn path_ellipsis(p: &Painter, path: &str, size: f32, width: f32) -> String {
    use unicode_segmentation::UnicodeSegmentation as _;
    if measure(p, path, size) <= width {
        return path.to_owned();
    }
    if measure(p, "…", size) > width {
        return String::new();
    }
    let starts = path
        .grapheme_indices(true)
        .rev()
        .take(256)
        .map(|(start, _)| start)
        .collect::<Vec<_>>();
    let count = starts.partition_point(|&start| measure(p, &format!("…{}", &path[start..]), size) <= width);
    let Some(&start) = starts.get(..count).and_then(|s| s.last()) else {
        return "…".to_owned();
    };
    let suffix = &path[start..];
    let cut = suffix.find(['/', '\\']).unwrap_or(0);
    format!("…{}", &suffix[cut..])
}
