// SPDX-License-Identifier: MPL-2.0
//! Resolve a layer's appearance once, then bind its mesh slots. All pieces
//! in this instance share the same prepared maps, never another instance's overrides.
use super::*;
use crate::render::{surfaces, toon};

pub(super) struct LayerSurface<'a> {
    row: &'a Arc<Layer>,
    tick: i32,
    projected: Option<Texture>,
    screen: Option<SurfaceImage>,
    screen_slot: i32,
    look: Option<Arc<crate::material::Look>>,
    shader: Option<Arc<looks::Program>>,
    has_slots: bool,
    prepared: HashMap<usize, Option<Arc<surfaces::Prepared>>>,
    selected: bool,
}

/// The deformed vertex buffer and the original mesh may have different
/// transforms. Preserve both so culling and picking agree on mirrored rigs.
pub(super) struct Piece<'a> {
    pub part: &'a Arc<Part>,
    pub verts: Buffer,
    pub matrix: Mat4,
    pub transform: Mat4,
    pub tint: Vec4,
    pub order: i32,
}

impl Renderer {
    pub(super) fn layer_surface<'a>(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        row: &'a Arc<Layer>,
        projected: Option<Texture>,
        screen: Option<SurfaceImage>,
        selected: bool,
    ) -> LayerSurface<'a> {
        let t = view.tick;
        let look_id = s(&row.meta, "lookId");
        let look = if row.f("materialOn", t, 1.) > 0.5
            && let Some(asset) = view.project.asset(look_id)
        {
            match self.materials.read(view.root, s(asset, "path")) {
                Ok(look) => Some(look),
                Err(e) => {
                    f.warn(row, &e);
                    None
                }
            }
        } else {
            None
        };
        let shader = if look.as_ref().is_some_and(|d| s(&d.header, "kind") == "surface") {
            match self.program(view, look_id) {
                Ok(p) => Some(p),
                Err(e) => {
                    f.warn(row, &e);
                    None
                }
            }
        } else {
            None
        };

        LayerSurface {
            row,
            tick: t,
            projected,
            screen,
            selected,
            shader,
            look,
            has_slots: row.bindings().next().is_some(),
            prepared: HashMap::new(),
            screen_slot: row
                .f("textureSlot", t, if row.kind == "pack_phone" { 1. } else { -1. })
                .round() as i32,
        }
    }

    pub(super) fn bind_piece(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        paint: &mut LayerSurface<'_>,
        piece: Piece<'_>,
        forward: Vec3,
    ) -> Instance {
        let Piece {
            part,
            matrix,
            tint,
            order,
            ..
        } = piece;
        let mesh = &part.mesh;
        let row = paint.row;
        let t = paint.tick;
        let slot = paint.screen_slot;
        let look_id = s(&row.meta, "lookId");
        let screen = paint
            .screen
            .as_ref()
            .filter(|_| slot < 0 || slot as usize == mesh.slot);
        let display = screen.map(|v| &v.texture);
        let embedded = part.tex.as_ref().map(|v| &v.texture);
        let shader = &paint.shader;
        let slot_data = if paint.has_slots || shader.as_ref().is_some_and(|p| p.surface.is_some()) {
            paint
                .prepared
                .entry(mesh.slot)
                .or_insert_with(|| {
                    let src = surfaces::Source {
                        mesh,
                        display,
                        embedded,
                        layer: row,
                        tick: t,
                        direct: shader.as_ref(),
                    };
                    match self.prepare_surface(view, src) {
                        Ok(v) => v,
                        Err(e) => {
                            f.warn(row, &e);
                            None
                        }
                    }
                })
                .clone()
        } else {
            None
        };
        let shader = slot_data
            .as_ref()
            .map(|s| s.program.clone())
            .or_else(|| shader.clone());
        let style = if slot_data.is_none()
            && let Some(file) = &paint.look
            && let Some(slot) = file.materials.get(mesh.slot).filter(|m| m.toon())
        {
            match self.toon(view.root, look_id, mesh.slot, file, slot) {
                Ok(s) => Some(s),
                Err(e) => {
                    f.warn(row, &e);
                    None
                }
            }
        } else {
            None
        };

        let mat = self.piece_uniforms(paint, &piece, style.as_ref(), display.is_some());
        let tex = slot_data
            .as_ref()
            .and_then(|v| v.base.as_ref())
            .or(display)
            .or(paint.projected.as_ref())
            .or_else(|| style.as_ref().and_then(|v| v.color.as_ref()))
            .or(embedded)
            .unwrap_or(&self.white);
        let group = self
            .draws
            .bind(&self.gpu, draws::Kind::Surface, &mat, tex, &self.sampler);
        let stored = tex.clone();
        let blended = paint.projected.is_some()
            || mesh.transparent
            || style.as_ref().is_some_and(|s| s.blend)
            || mat.tint[3] < 1.
            || shader.as_ref().is_some_and(|p| p.blend);
        let pass = if blended {
            let center = matrix.transform_point3((mesh.min + mesh.max) * 0.5);
            SurfacePass::Translucent(forward.dot(center))
        } else if style.is_some()
            || shader.is_some()
            || !part.opaque_vertices
            || screen.or(part.tex.as_ref()).is_some_and(|map| !map.opaque)
        {
            // Preserve depth writes for materials with cutouts, including
            // the fallback if a user-supplied shader could not draw.
            SurfacePass::Cutout
        } else {
            SurfacePass::Opaque
        };
        let (style, outline) = style.map_or_else(|| (self.blank.clone(), None), |s| (s.group, s.outline));
        let custom = shader.as_ref().map(|program| {
            let extra = part.extra.clone().unwrap_or_else(|| {
                self.gpu.device.create_buffer(&BufferDescriptor {
                    label: Some("Empty auxiliary attributes"),
                    size: 16 * mesh.vertices.len() as u64,
                    usage: BufferUsages::VERTEX,
                    mapped_at_creation: false,
                })
            });
            Surface {
                slot: slot_data.clone(),
                program: program.clone(),
                transform: matrix,
                tint,
                row: row.clone(),
                tick: t,
                extra,
                image: slot_data
                    .as_ref()
                    .and_then(|v| v.base.clone())
                    .or_else(|| display.cloned())
                    .or_else(|| embedded.cloned()),
            }
        });
        Instance {
            pass,
            cast: row.f("castShadow", t, 1.) > 0.5,
            mat,
            surface: stored,
            subject: row.f("subject", t, 0.) > 0.5,
            custom,
            draw: None,
            style,
            outline,
            verts: piece.verts,
            part: part.clone(),
            group,
            order,
        }
    }

    fn piece_uniforms(
        &self,
        paint: &LayerSurface<'_>,
        piece: &Piece<'_>,
        style: Option<&toon::Style>,
        displaying: bool,
    ) -> Material {
        let row = paint.row;
        let t = paint.tick;
        let mesh = &piece.part.mesh;
        let matrix = piece.matrix;
        let transform = piece.transform;
        let tint = piece.tint;
        let look_id = s(&row.meta, "lookId");
        let premult = paint.projected.is_some();
        let color = if row.kind == "pack_phone" && displaying {
            [1.; 4]
        } else {
            style.map_or(mesh.tint, |v| v.tint)
        };
        let cutoff = style.map_or(mesh.cutoff, |v| if v.blend { -v.alpha } else { v.alpha });
        let code = if row.f("materialOn", t, 1.) <= 0.5 {
            0.
        } else {
            match look_id {
                "pack_vellum" => 1.,
                "pack_petalSheen" => 2.,
                "pack_hairline" => 3.,
                "pack_boughs" => 4.,
                _ => 0.,
            }
        };
        let mut knobs = [0.; 8];
        if style.is_some() {
            knobs[0] = row.f("material_gain", t, 1.).max(0.);
        }
        if code > 0.
            && let Some(spec) = self.lib.entry("packs", look_id)
        {
            for (dest, param) in knobs.iter_mut().zip(arr(spec, "params")) {
                *dest = row.f(s(param, "id"), t, n(param, "value", 0.) as f32);
            }
        }
        let unlit = if displaying {
            row.f("screenUnlit", t, 1.) > 0.5
        } else if premult {
            row.f("lit", t, 0.) < 0.5
        } else {
            row.f("lit", t, if mesh.unlit { 0. } else { 1. }) < 0.5
        };
        let cutoff = if premult { cutoff.max(0.001) } else { cutoff };
        // The glTF importer reflects Z. Some exporters have already
        // mirrored the root, and skinning has baked the bind transform
        // into vertex data. The draw matrix alone loses that sign.
        let mut faces = [0.; 4];
        if let Some(toon) = style {
            let side = if mesh.skin.is_some() {
                transform * mesh.model
            } else {
                matrix
            };
            faces = [
                side.determinant().signum(),
                toon.flip_normal,
                toon.outline_cull,
                0.,
            ];
        }
        Material {
            faces,
            paint: [
                code,
                if code > 0. { t as f32 / 60. } else { 0. },
                row.f("gloss", t, 0.),
                row.f("fill", t, 0.),
            ],
            params: [knobs[0], knobs[1], knobs[2], knobs[3]],
            extra: [knobs[4], knobs[5], knobs[6], knobs[7]],
            matrix: matrix.to_cols_array(),
            normal: matrix.inverse().transpose().to_cols_array(),
            tint: (Vec4::from(color) * tint).into(),
            finish: [
                f32::from(unlit),
                cutoff,
                f32::from(premult || displaying),
                f32::from(paint.selected),
            ],
        }
    }
}
