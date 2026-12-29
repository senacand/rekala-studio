// SPDX-License-Identifier: MPL-2.0
use super::{typography, *};
use crate::gpu::attachment;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3};

#[derive(Clone)]
pub(super) struct Letters {
    pub texture: Texture,
    pub bounds: Option<[f32; 2]>,
    pub drawn: [f32; 2],
    pub printed: bool,
    pub em: f32,
    pub lines: f32,
    pub units: f32,
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct QuadUniform {
    pub matrix: [f32; 16],
    pub color: [f32; 4],
    pub clip: [f32; 4],
    pub uv: [f32; 4],
    style: [f32; 4],
    extras: [f32; 4],
    // Physical art size, scanline jitter and the height of the render target.
    extent: [f32; 4],
    // Mask-channel displacement, animation phase and the shortened corner.
    channels: [f32; 4],
    paint: [[f32; 4]; 12],
}
pub(super) struct Quad {
    pub data: QuadUniform,
    pub pose: Option<Arc<super::pins::Pose>>,
}
impl std::ops::Deref for Quad {
    type Target = QuadUniform;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}
impl std::ops::DerefMut for Quad {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}
#[derive(Clone)]
pub struct CanvasItem {
    pose: Option<Arc<super::pins::Pose>>,
    pub id: String,
    pub matrix: Mat4,
    pub crop: [f32; 4],
    pub locked: bool,
    pub ellipse: bool,
}
/// Mirror within the visible crop. The same involution maps a click back to the source.
pub fn source_uv(row: &Layer, t: i32, uv: Vec2) -> Result<Vec2> {
    let q = Quad::defaults(row, t, 1.);
    let [left, top, right, bottom] = q.clip;
    ensure!(
        (left..=right).contains(&uv.x) && (top..=bottom).contains(&uv.y),
        "The point leaves the crop. Shorten the track or change the crop"
    );
    Ok(Vec2::new(q.uv[0] + q.uv[2] * uv.x, q.uv[1] + q.uv[3] * uv.y))
}
pub fn source_point(row: &Layer, t: i32, uv: Vec2) -> Result<Vec2> {
    let uv = source_uv(row, t, uv)?;
    let pos = Quad::placement(row, t).transform_vector3(Vec3::new(
        (uv.x - 0.5) * row.f("width", t, 1.),
        (uv.y - 0.5) * row.f("height", t, 1.),
        1.,
    ));
    ensure!(
        pos.is_finite() && pos.z > 0.00001,
        "The tracked point is behind the canvas"
    );
    Ok(Vec2::new(pos.x, -pos.y) / pos.z)
}
impl CanvasItem {
    /// Draw the mesh sampled by this exact frame, projected into canvas space.
    pub fn trace_pose(&self, mut segment: impl FnMut(Vec2, Vec2)) {
        if let Some(shape) = &self.pose {
            shape.trace(|a, b| segment(self.project(a), self.project(b)));
        }
    }
    pub fn corners(&self) -> [Vec2; 4] {
        let [a, b, c, d] = self.crop;
        [[a, b], [c, b], [c, d], [a, d]].map(|[x, y]| {
            let pt = self.matrix.project_point3(Vec3::new(x - 0.5, 0.5 - y, 0.));
            Vec2::new(0.5 + pt.x * 0.5, 0.5 - pt.y * 0.5)
        })
    }
    pub fn project(&self, pos: Vec2) -> Vec2 {
        let pt = self
            .matrix
            .project_point3(Vec3::new(pos.x - 0.5, 0.5 - pos.y, 0.));
        Vec2::new(0.5 + pt.x * 0.5, 0.5 - pt.y * 0.5)
    }
    pub fn uv(&self, pos: Vec2) -> Option<Vec2> {
        let point = self.unproject(pos)?;
        match &self.pose {
            Some(shape) => shape.rest_at(point),
            None => Some(point),
        }
    }
    pub fn unproject(&self, pos: Vec2) -> Option<Vec2> {
        let m = self.matrix.inverse();
        if !m.is_finite() {
            return None;
        }
        let v = m.project_point3(Vec3::new(pos.x * 2. - 1., 1. - pos.y * 2., 0.));
        v.is_finite().then_some(Vec2::new(v.x + 0.5, 0.5 - v.y))
    }
    pub fn contains(&self, p: Vec2) -> bool {
        self.uv(p).is_some_and(|q| {
            q.x >= self.crop[0]
                && q.x <= self.crop[2]
                && q.y >= self.crop[1]
                && q.y <= self.crop[3]
                && (!self.ellipse || q.distance_squared(Vec2::splat(0.5)) <= 0.25)
        })
    }
}
impl Quad {
    pub(super) fn disc() -> Self {
        let mut q = Self::full();
        q.style[0] = 1.;
        q
    }
    pub fn full() -> Self {
        Self {
            pose: None,
            data: QuadUniform {
                matrix: Mat4::from_scale(Vec3::new(2., 2., 1.)).to_cols_array(),
                color: [1.; 4],
                clip: [0., 0., 1., 1.],
                uv: [0., 0., 1., 1.],
                style: [2., 0., 1., 0.],
                extent: [2., 2., 0., 1.],
                ..QuadUniform::zeroed()
            },
        }
    }
    /// Map the cropped source into the destination plane before applying the
    /// edge mask. Express the fit in destination coordinates so Fill and Fit
    /// have the same physical corner radius.
    fn project(&mut self, row: &Layer, t: i32, source: f32, aspect: f32) {
        let [lo, top, hi, bottom] = self.clip;
        let (w, h) = (hi - lo, bottom - top);
        if w <= 0. || h <= 0. {
            self.color[3] = 0.;
            return;
        }
        let ratio = (w * source / (h * aspect.max(0.00001))).clamp(0.00001, 100000.);
        let (x, y) = match row
            .f(
                "surfaceFit",
                t,
                if b(&row.meta, "sceneTexture") { 2. } else { 0. },
            )
            .round() as i32
        {
            0 => (ratio.min(1.), ratio.recip().min(1.)),
            1 => (ratio.max(1.), ratio.recip().max(1.)),
            _ => (1., 1.),
        };
        let dx = if self.uv[2] < 0. { -w / x } else { w / x };
        let dy = if self.uv[3] < 0. { -h / y } else { h / y };
        self.uv = [(lo + hi - dx) * 0.5, (top + bottom - dy) * 0.5, dx, dy];
        let u = x.min(1.) * 0.5;
        let v = y.min(1.) * 0.5;
        self.clip = [0.5 - u, 0.5 - v, 0.5 + u, 0.5 + v];
        self.style[2] = aspect.max(0.00001);
        self.extent[0] = 2. * self.style[2];
        self.extent[1] = 2.;
    }
    fn defaults(row: &Layer, t: i32, aspect: f32) -> Self {
        let mut q = Self::full();
        if matches!(row.kind.as_str(), "camera" | "feed") {
            let key = |k, d: f32| row.f(row.rect_key(k), t, d);
            let w = key("outWidth", 1.);
            let h = key("outHeight", 1.);
            let p = Vec3::new(
                (key("outX", 0.5) - 0.5) * 2. * aspect,
                (key("outY", 0.5) - 0.5) * 2.,
                0.,
            );
            let tr = Mat4::from_scale_rotation_translation(
                Vec3::new(w * 2. * aspect, h * 2., 1.),
                Quat::from_rotation_z(key("outRz", 0.).to_radians()),
                p,
            );
            q.matrix = (Mat4::from_scale(Vec3::new(1. / aspect, 1., 1.)) * tr).to_cols_array();
            q.color[3] = key("outOpacity", 1.);
            q.clip = [
                key("outClipLeft", 0.),
                key("outClipTop", 0.),
                key("outClipRight", 1.),
                key("outClipBottom", 1.),
            ];
            let span = key("outSpan", 1.);
            let inset = 0.5 * (1. - span);
            // U and V displace the sample centre, using positive-up image coordinates.
            q.uv = [inset + key("outU", 0.), inset - key("outV", 0.), span, span];
            if key("outFlip", 0.) > 0.5 {
                q.uv[0] += span;
                q.uv[2] = -span;
            }
            q.extent = [(2. * aspect * w).abs(), (2. * h).abs(), 0., 1.];
            q.style[2] = (aspect * w / h.max(0.00001)).abs().max(0.0001);
        } else {
            let mut size = Vec2::new(row.f("width", t, 1.), row.f("height", t, 1.));
            if row.kind == "scene" && size.length_squared() < 0.000001 {
                size = Vec2::new(2. * aspect, 2.)
            }
            q.resize(row, t, aspect, size);
            q.color = Vec3::from(row.rgb(t)).extend(row.f("opacity", t, 1.)).into();
            q.style[0] = match row.kind.as_str() {
                "ellipse" | "ring" => 1.,
                "scene" | "script" | "script2d" => 2.,
                _ => 0.,
            };
            q.style[1] = row.f("round", t, 0.);
            q.style[3] = row.f("feather", t, 0.);
            q.clip = [
                row.f("clipLeft", t, 0.),
                row.f("clipTop", t, 0.),
                row.f("clipRight", t, 1.),
                row.f("clipBottom", t, 1.),
            ];
            if row.f("flipX", t, 0.) >= 0.5 {
                q.uv[0] = q.clip[0] + q.clip[2];
                q.uv[2] = -1.;
            }
            if row.f("flipY", t, 0.) >= 0.5 {
                q.uv[1] = q.clip[1] + q.clip[3];
                q.uv[3] = -1.;
            }
            q.extras = [
                row.f("channel", t, 0.),
                row.f("invert", t, 0.),
                if row.kind == "ring" {
                    row.f("thickness", t, 0.01)
                } else {
                    0.5 * size.abs().min_element() * row.f("thickness", t, 1.)
                },
                f32::from(row.kind == "ring" || (row.kind == "ellipse" && row.f("thickness", t, 1.) < 1.)),
            ];
        }
        q
    }
    /// Effect UVs are relative to the painted artwork. Text can be narrower
    /// than its width limit or larger than the glyphs when a style adds padding.
    pub(super) fn layer_size(row: &Layer, t: i32, quad: Option<&Self>) -> [f32; 4] {
        let [w, h] = quad.map_or_else(
            || [row.f("width", t, 1.), row.f("height", t, 1.)],
            |q| [q.extent[0], q.extent[1]],
        );
        [w, h, row.f("opacity", t, 1.), row.f("scale", t, 1.)]
    }
    pub(super) fn placement(r: &Layer, t: i32) -> Mat4 {
        let pos = r.xyz(t);
        let scale = r.f("scale", t, 1.);
        let rotation = Quat::from_euler(
            glam::EulerRot::YXZ,
            r.f("ry", t, 0.).to_radians(),
            -r.f("rx", t, 0.).to_radians(),
            -r.f("rz", t, 0.).to_radians(),
        );
        let offset = Vec3::new(pos.x, -pos.y, 1.);
        let axis = |v: Vec3| {
            let unit = (rotation * v) * scale;
            (Vec3::new(unit.x, unit.y, 0.) + offset * unit.z * 0.30).extend(0.)
        };
        Mat4::from_cols(
            axis(Vec3::X),
            axis(Vec3::Y),
            (offset * (1. + 0.3 * pos.z).max(0.02)).extend(0.),
            glam::Vec4::W,
        )
    }
    fn resize(&mut self, row: &Layer, t: i32, aspect: f32, size: Vec2) {
        let basis = Self::placement(row, t);
        let ndc = |v: glam::Vec4| glam::Vec4::new(v.x / aspect, -v.y, 0., v.z);
        let m = Mat4::from_cols(
            ndc(basis.x_axis) * size.x,
            -ndc(basis.y_axis) * size.y,
            glam::Vec4::Z,
            ndc(basis.z_axis),
        );
        self.matrix = m.to_cols_array();
        self.extent[0] = size.x.abs();
        self.extent[1] = size.y.abs();
        self.style[2] = (size.x / size.y.max(1e-5)).abs().max(1e-4);
    }
    fn apply_type(&mut self, row: &Layer, t: i32, letter: &Letters, aspect: f32) {
        let v = |k: &str, d: f32| row.f(k, t, d);
        let ink = |k: &str, a: f32| {
            [
                v(&format!("{k}R"), 0.),
                v(&format!("{k}G"), 0.),
                v(&format!("{k}B"), 0.),
                a,
            ]
        };
        let [w, h] = letter.drawn;
        let ratio = w / h;
        let hh = if v("fontSize", 0.) > 0. {
            v("fontSize", 0.) / 540. * h / letter.em
        } else {
            v("height", 0.26)
        };
        let height = if let Some([bw, bh]) = letter.bounds {
            let scale = if v("fontSize", 0.) > 0. {
                v("fontSize", 0.) / (540. * letter.em)
            } else {
                v("height", 0.26) / bh.max(1.)
            };
            scale.min(v("width", 1.65) / bw.max(1.)) * h
        } else {
            hh.min(v("width", 1.65) / ratio)
        };
        let lines = letter.lines.max(1.);
        let line = Vec2::new(1. / (lines * ratio), 1. / lines);
        self.style[0] = 3.;
        let mut x = v("stroke", 0.) * 0.083;
        let mut y = x;
        if v("shadow", 0.) > 0. {
            x = x.max(v("shadowX", 0.023).abs() + v("shadowBlur", 0.035) * 2.);
            y = y.max(v("shadowY", 0.054).abs() + v("shadowBlur", 0.035) * 2.);
        }
        if v("glow", 0.) > 0. {
            x = x.max(v("glowSize", 0.12) * 2.);
            y = y.max(v("glowSize", 0.12) * 2.);
        }
        if v("plate", 0.) > 0. {
            x = x.max(v("padX", 0.238));
            y = y.max(v("padY", 0.17));
        }
        y += v("arc", 0.).abs() * 0.78;
        let span = Vec2::ONE + Vec2::new(x, y) * line * 2.;
        self.resize(row, t, aspect, Vec2::new(height * ratio, height) * span);
        self.paint = [
            [v("stroke", 0.), v("shadow", 0.), v("plate", 0.), 1. / lines],
            ink("back", 0.),
            ink("end", v("gradient", 0.)),
            ink("shade", 0.),
            ink("glow", v("glow", 0.)),
            ink("box", 0.),
            ink("accent", v("highlight", 0.)),
            [
                v("shadowX", 0.023),
                v("shadowY", 0.054),
                v("shadowBlur", 0.035),
                v("glowSize", 0.12),
            ],
            [
                v("letters", 1.),
                v("softness", 0.),
                v("fillOpacity", 1.),
                if letter.bounds.is_some() { 0. } else { v("arc", 0.) },
            ],
            [span.x, span.y, line.x, line.y],
            [
                v("padX", 0.238),
                v("padY", 0.17),
                v("round", 0.),
                v("gradientAngle", 90.).to_radians(),
            ],
            [
                v("currentOnly", 0.),
                1. / letter.units.max(1.),
                f32::from(letter.bounds.is_some()),
                f32::from(letter.printed),
            ],
        ];
    }
}
impl Renderer {
    /// Sample a built-in or project text style using the canvas shader. Only the
    /// sample text and its size differ from applying this style to a fresh layer.
    /// Runs on the thumbnail worker, outside the interactive preview renderer.
    pub fn style_card(&mut self, p: &Project, root: &Path, code: &str) -> Result<Texture> {
        let source = p.sources.first().context("Open a scene to preview text")?;
        let view = View::new(p, source, root, 0, [256, 144]);
        let mut row = self.lib.create("text", "Studio", 1)?;
        row.style(p.style(&self.lib, code)?, 0)?;
        row.set_text("text", "Studio")?;
        let mut f = Frame::new(&self.gpu);
        let letter = self.lettering(&mut f, &view, &row, 0)?;
        let mut q = Quad::defaults(&row, 0, view.aspect());
        q.apply_type(&row, 0, &letter, view.aspect());
        let span = Vec2::new(q.paint[9][0], q.paint[9][1]);
        let ratio = letter.drawn[0] / letter.drawn[1];
        let h = (1.5 / span.y).min(1.74 * view.aspect() / (ratio * span.x));
        q.resize(&row, 0, view.aspect(), Vec2::new(h * ratio, h) * span);
        let light =
            Vec3::from(row.rgb(0)).dot(Vec3::new(0.21, 0.72, 0.07)) < 0.37 && row.f("plate", 0, 0.) < 0.2;
        let clear = if light {
            Color {
                r: 0.65,
                g: 0.69,
                b: 0.75,
                a: 1.,
            }
        } else {
            Color {
                r: 0.021,
                g: 0.026,
                b: 0.034,
                a: 1.,
            }
        };
        let target = self.gpu.target(view.size[0], view.size[1]);
        self.draw(&mut f, &target, &letter.texture, &q, 0, Some(clear))?;
        self.gpu.submit(f.cmd.finish());
        Ok(target)
    }
    fn lettering(&mut self, f: &mut Frame, view: &View<'_>, row: &Layer, t: i32) -> Result<Letters> {
        let key = typography::Key::from(view, row, t);
        if row.bitmap_font(view.project) {
            return self.bitmap_title(f, view, row, t, key);
        }
        let lookup = (key, [0; 7]);
        if let Some(out) = self.text.get(&lookup) {
            return Ok(out.clone());
        }
        let fonts = self.fonts.get_or_insert_with(typography::Fonts::new);
        let mask = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fonts.render(&lookup.0, view.root)
        }))
        .map_err(|_| anyhow::anyhow!("Unable to decode this font"))??;
        let tex = upload(
            &self.gpu,
            mask.data.width(),
            mask.data.height(),
            mask.data.as_raw(),
        )?;
        let out = Letters {
            drawn: [tex.width() as f32, tex.height() as f32],
            printed: false,
            texture: self.pyramid(f, &tex),
            bounds: mask.bounds,
            lines: mask.lines,
            em: mask.em,
            units: mask.units,
        };
        self.text
            .insert(lookup, out.clone(), super::resident::texture_bytes(&out.texture));
        Ok(out)
    }
    fn video_texture(&mut self, view: &View<'_>, r: &Layer) -> Result<Texture> {
        let t = view.tick;
        let file = self.media_path(view, r)?;
        let asset = view.project.asset(&r.asset).context("Missing video details")?;
        let max = view.size[0].max(view.size[1]);
        let dims = crate::media::fit(
            [
                int(asset, "width", 1920).max(1) as u32,
                int(asset, "height", 1080).max(1) as u32,
            ],
            max,
        );
        let duration = int(asset, "frames", r.length).max(1);
        let frame = r.video_tick(t, duration);
        let dims = self.decoders.proxy_size(&file, frame, dims);
        let data = self.decoders.clip(asset, &file, frame, dims)?;
        upload(&self.gpu, dims[0], dims[1], data)
    }
    pub(super) fn content(&mut self, f: &mut Frame, view: &View<'_>, r: &Layer) -> Result<(Texture, Quad)> {
        let t = view.tick;
        let a = view.aspect();
        let mut q = Quad::defaults(r, t, a);
        let texture = match r.kind.as_str() {
            "camera" | "feed" => {
                let camera = if r.kind == "feed" {
                    view.source
                        .camera_for(r, t)
                        .and_then(|key| view.source.layer(key))
                        .context("Source camera missing")?
                } else {
                    r
                };
                let tex = self.camera(f, view, Some(camera), Lens::from_layer(camera, t))?;
                self.effects(f, view, &camera.id, tex, None)?
            }
            "text" => {
                let letter = self.lettering(f, view, r, t)?;
                q.apply_type(r, t, &letter, a);
                letter.texture
            }
            "image" | "imagePlane" => {
                let key = if r.asset.is_empty() {
                    r.source.clone()
                } else {
                    r.asset.clone()
                };
                if let Some(texture) = self.stills.get(&key) {
                    texture.clone()
                } else {
                    let (file, img) = f.load_media(view, r, || {
                        let file = self.media_path(view, r)?;
                        let img = crate::media::decode_image(&file, 8192)?;
                        Ok((file, img))
                    })?;
                    let tex = self.upload_filtered(&img)?;
                    self.loads.images += 1;
                    self.loads.asset_bytes = self
                        .loads
                        .asset_bytes
                        .saturating_add(file.metadata().map_or(0, |v| v.len()));
                    self.cache_texture(key, &tex);
                    tex
                }
            }
            "video" => f.load_media(view, r, || self.video_texture(view, r))?,
            "scene" => {
                let src = view.project.source(&r.source).context("Scene source not found")?;
                let size = crate::media::fit(src.dimensions(view.project), view.size[0].max(view.size[1]));
                let child = View {
                    source: src,
                    size,
                    tick: r.time(t, src.ticks),
                    lens: None,
                    selected: &[],
                    ..*view
                };
                self.compose(f, &child)?
            }
            "script2d" | "script" => {
                q.style[0] = 2.;
                if let Some(spec) = self
                    .lib
                    .entry("packs", &r.asset)
                    .filter(|data| s(data, "kind") == "2d")
                {
                    let src = self.gpu.target(view.size[0], view.size[1]);
                    let mut state = super::fx::Effect::new(&src, t, 0);
                    state.values(r, t, spec);
                    self.pass(f, &r.asset, &state, &src, Default::default())?
                } else {
                    let image = self.look_image(f, view, r, "", Default::default())?;
                    if self
                        .programs
                        .get(&r.asset)
                        .is_some_and(|program| program.straight_image)
                    {
                        q.style[0] = 0.;
                    }
                    image
                }
            }
            "solid" | "ellipse" | "ring" => self.white.clone(),
            _ => bail!("Unrecognized canvas content {}", r.kind),
        };
        if r.canvas() {
            q.channels = [
                r.f("splitX", t, 0.),
                r.f("splitY", t, 0.),
                t as f32 / 60.,
                r.f("shortCorner", t, 0.).round(),
            ];
            q.extent[2] = r.f("jitter", t, 0.);
            q.extent[3] = view.size[1].max(1) as f32;
            q.pose = self.pose_for(view, r, q.style[2])?;
            if q.pose.is_some() {
                // Pin coordinates are in unflipped artwork space. Reflect the
                // deformed geometry about the visible crop, not its texture.
                let fx = q.uv[2] < 0.;
                let fy = q.uv[3] < 0.;
                if fx || fy {
                    let x = if fx { q.clip[0] + q.clip[2] - 1. } else { 0. };
                    let y = if fy { 1. - q.clip[1] - q.clip[3] } else { 0. };
                    let reflect = Mat4::from_scale_rotation_translation(
                        Vec3::new(if fx { -1. } else { 1. }, if fy { -1. } else { 1. }, 1.),
                        Quat::IDENTITY,
                        Vec3::new(x, y, 0.),
                    );
                    q.matrix = (Mat4::from_cols_array(&q.matrix) * reflect).to_cols_array();
                    if fx {
                        q.uv[0] = q.clip[0] + q.clip[2] - q.uv[0];
                        q.uv[2] = -q.uv[2];
                    }
                    if fy {
                        q.uv[1] = q.clip[1] + q.clip[3] - q.uv[1];
                        q.uv[3] = -q.uv[3];
                    }
                }
            }
        }
        Ok((texture, q))
    }
    pub(super) fn screen_picture(
        &self,
        f: &mut Frame,
        screen: SurfaceImage,
        r: &Layer,
        t: i32,
    ) -> Result<SurfaceImage> {
        let image = &screen.texture;
        let source = image.width() as f32 / image.height().max(1) as f32;
        let aspect = r.f("screenAspect", t, 0.);
        let ratio = if aspect > 0. { aspect } else { source };
        let mut q = Quad::defaults(r, t, ratio);
        q.color = [1.; 4];
        q.style[0] = 2.;
        q.matrix = Quad::full().matrix;
        q.project(r, t, source, ratio);
        if q.clip == [0., 0., 1., 1.] && q.uv == [0., 0., 1., 1.] && q.style[1] == 0. && q.style[3] == 0. {
            return Ok(screen);
        }
        let dst = self.gpu.target(image.width(), image.height());
        self.draw(f, &dst, image, &q, 0, Some(Color::TRANSPARENT))?;
        // Fitting, rounding or feathering can uncover the backing mesh.
        Ok(SurfaceImage {
            texture: dst,
            opaque: false,
        })
    }
    pub(super) fn plane_picture(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        r: &Layer,
        size: [u32; 2],
    ) -> Result<Texture> {
        let (source, mut q) = self.content(f, v, r)?;
        q.matrix = Quad::full().matrix;
        if !matches!(r.kind.as_str(), "text" | "ellipse" | "solid" | "ring") {
            q.project(
                r,
                v.tick,
                source.width() as f32 / source.height().max(1) as f32,
                size[0] as f32 / size[1].max(1) as f32,
            );
        }
        let dst = self.gpu.target(size[0], size[1]);
        self.draw(f, &dst, &source, &q, 0, Some(Color::TRANSPARENT))?;
        self.effects(f, v, &r.id, dst, Some(&q))
    }
    // Present the untrimmed source without flipping it. The projector on
    // the right applies crop, placement, tints and effects in scene space.
    pub(super) fn artwork_preview(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        r: &Layer,
        tool: SurfaceTool,
    ) -> Result<Texture> {
        let (tex, mut q) = self.content(f, v, r)?;
        let aspect = if matches!(&*r.kind, "image" | "imagePlane" | "scene" | "video" | "text") {
            tex.width() as f32 / tex.height().max(1) as f32
        } else {
            v.aspect()
        }
        .clamp(1. / 64., 64.);
        let width = v.size[0].max(v.size[1]).min(2048) as f32;
        let size = [
            (width * aspect.min(1.)).round().max(1.) as u32,
            (width * aspect.recip().min(1.)).round().max(1.) as u32,
        ];
        let full = Quad::full();
        q.matrix = full.matrix;
        q.uv = full.uv;
        q.style[1] = 0.;
        q.style[2] = aspect;
        q.style[3] = 0.;
        if tool == SurfaceTool::Pose {
            q.pose = self.pose_for(v, r, aspect)?;
            q.clip = full.clip;
        }
        f.items.clear();
        self.add_item(f, r, &q);
        // Keep the original crop on the editing handles only.
        q.clip = full.clip;
        let dst = self.gpu.target(size[0], size[1]);
        self.draw(f, &dst, &tex, &q, 0, Some(Color::TRANSPARENT))?;
        Ok(dst)
    }
    pub(super) fn shape_buffer(&self, q: &Quad) -> (Buffer, u32) {
        if let Some(pose) = q.pose.as_ref() {
            use wgpu::util::DeviceExt;
            let data = pose.vertices();
            (
                self.gpu.device.create_buffer_init(&util::BufferInitDescriptor {
                    label: Some("Puppet mesh"),
                    contents: bytemuck::cast_slice(&data),
                    usage: BufferUsages::VERTEX,
                }),
                data.len() as u32,
            )
        } else {
            (self.flat.clone(), 6)
        }
    }
    pub(super) fn draw(
        &self,
        f: &mut Frame,
        dst: &Texture,
        src: &Texture,
        q: &Quad,
        mode: usize,
        clear: Option<Color>,
    ) -> Result<()> {
        ensure!(q.matrix.iter().all(|x| x.is_finite()), "Invalid 2D transform");
        let pipeline = self.quads.get(mode).context("Unknown blend mode")?;
        let material = bind(
            &self.gpu,
            &pipeline.get_bind_group_layout(0),
            &uniform(&self.gpu, &q.data),
            src,
            &self.sampler,
        );
        let (verts, count) = self.shape_buffer(q);
        let output = dst.create_view(&Default::default());
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Canvas layer"),
            color_attachments: &[attachment(&output, clear)],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &material, &[]);
        pass.set_vertex_buffer(0, verts.slice(..));
        pass.draw(0..count, 0..1);
        f.triangles += u64::from(count / 3);
        Ok(())
    }
    pub(super) fn add_item(&self, f: &mut Frame, row: &Layer, q: &Quad) {
        f.items.push(CanvasItem {
            pose: q.pose.clone(),
            id: row.id.clone(),
            matrix: Mat4::from_cols_array(&q.matrix),
            crop: q.clip,
            ellipse: row.kind == "ellipse",
            locked: row.locked,
        });
    }
}

#[cfg(test)]
mod reframe_checks {
    use super::*;
    fn target(kind: &str, mirror: bool) -> Layer {
        let mut l = Layer {
            kind: kind.into(),
            ..Default::default()
        };
        for (k, x) in [
            ("outSpan", 1.),
            ("outU", 0.),
            ("outV", 0.),
            ("outFlip", if mirror { 1. } else { 0. }),
            ("outX", 0.65),
        ] {
            l.add_prop(
                l.rect_key(k),
                k,
                x,
                if k == "outSpan" { 0.1 } else { -1. },
                2.,
                "number",
            );
        }
        if kind == "camera" {
            l.add_prop("x", "Position X", -2., -20., 20., "number");
        }
        l
    }
    #[test]
    fn image_stays_under_pointer_and_pose_stays_put() -> Result<()> {
        for kind in ["camera", "feed"] {
            for flip in [false, true] {
                let mut l = target(kind, flip);
                let u = l.rect_key("outU");
                l.prop_mut(u)?.set(0, 0.03, true)?;
                let from = Vec2::new(0.68, 0.75);
                let to = Vec2::new(0.55, 0.61);
                let image = source_uv(&l, 12, from)?;
                let x = l.v("x", 12, 0.);
                l.reframe(12, from.as_dvec2(), from.as_dvec2(), 0.8)?;
                assert!(image.distance(source_uv(&l, 12, from)?) < 1e-6);
                l.reframe(12, from.as_dvec2(), to.as_dvec2(), 1.)?;
                assert!(image.distance(source_uv(&l, 12, to)?) < 1e-6);
                assert_eq!(l.v("x", 12, 0.), x);
                assert!((l.v(u, 0, 0.) - 0.03).abs() < 1e-6);
                assert!(l.v(l.rect_key("outV"), 12, 0.) < 0.);
            }
        }
        Ok(())
    }
    #[test]
    fn locked_offset_prevents_partial_edits() -> Result<()> {
        let mut l = target("camera", false);
        l.prop_mut("outV")?.track.locked = true;
        let old = l.clone();
        assert!(l.reframe(4, glam::DVec2::ZERO, glam::DVec2::ONE, 0.7).is_err());
        assert_eq!(old, l);
        Ok(())
    }
}
