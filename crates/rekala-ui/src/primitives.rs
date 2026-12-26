// SPDX-License-Identifier: MPL-2.0
//! Basic drawing and interaction. Layer, object and timeline policy belongs
//! to the editor, even when it uses the same coordinates.
use super::*;
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.), h.max(0.)))
}
pub fn area(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    rect(r.left() + x, r.top() + y, w, h)
}
pub fn fill(p: &Painter, r: Rect, c: Color) {
    if r.is_positive() {
        p.rect_filled(r, 0, c);
    }
}
/// Keys are 45-degree squares in the desktop design. Submit the vertices
/// together so a crowded animation row only needs a single mesh.
pub fn key_square(mesh: &mut egui::Mesh, center: Pos2, side: f32, color: Color) {
    let Ok(start) = u32::try_from(mesh.vertices.len()) else {
        return;
    };
    if start > u32::MAX - 4 {
        return;
    }
    let r = side * std::f32::consts::FRAC_1_SQRT_2;
    for d in [-Vec2::Y, Vec2::X, Vec2::Y, -Vec2::X] {
        mesh.colored_vertex(center + d * r, color);
    }
    mesh.add_triangle(start, start + 1, start + 2);
    mesh.add_triangle(start, start + 2, start + 3);
}

pub fn border(p: &Painter, r: Rect, c: Color) {
    p.rect_stroke(r, 0, Stroke::new(1., c), StrokeKind::Inside);
}
pub fn line(p: &Painter, a: Pos2, b: Pos2, c: Color) {
    p.line_segment([a, b], Stroke::new(1., c));
}
pub fn hline(p: &Painter, r: Rect, y: f32, c: Color) {
    line(p, pos2(r.left(), y), pos2(r.right(), y), c)
}
pub fn vline(p: &Painter, r: Rect, x: f32, c: Color) {
    line(p, pos2(x, r.top()), pos2(x, r.bottom()), c)
}
pub fn fit_inside(r: Rect, aspect: f32) -> Rect {
    let w = r.width().min(r.height() * aspect).max(0.);
    Rect::from_center_size(r.center(), vec2(w, w / aspect.max(0.001)))
}
pub fn picture(p: &Painter, r: Rect, tex: egui::TextureId) {
    p.image(tex, r, rect(0., 0., 1., 1.), Color::WHITE);
}
pub fn region(ui: &Ui, r: Rect, key: impl std::hash::Hash + std::fmt::Debug, sense: Sense) -> Response {
    ui.interact(r, ui.make_persistent_id(key), sense)
}
pub fn click(ui: &Ui, r: Rect, key: impl std::hash::Hash + std::fmt::Debug) -> Response {
    region(ui, r, key, Sense::click()).on_hover_cursor(CursorIcon::PointingHand)
}

pub fn draw_diamond(p: &Painter, center: Pos2, rad: f32, c: Color, solid: bool) {
    let path = [vec2(0., -rad), vec2(rad, 0.), vec2(0., rad), vec2(-rad, 0.)].map(|d| center + d);
    p.add(egui::Shape::convex_polygon(
        path.to_vec(),
        if solid { c } else { Color::TRANSPARENT },
        Stroke::new(
            if solid {
                1.1
            } else if rad > 5. {
                2.25
            } else {
                1.55
            },
            c,
        ),
    ));
}
