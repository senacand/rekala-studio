// SPDX-License-Identifier: MPL-2.0
//! Portable effect passes compiled from original shader math and validated by Naga.
use super::*;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
include!("../../shaders/generated/index.rs");

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
pub(super) struct Effect {
    size: [f32; 4],
    clock: [f32; 4],
    pub parameters: [[f32; 4]; 18],
    layer: [f32; 4],
    pub(super) forward: [f32; 16],
    pub(super) inverse: [f32; 16],
    meter: [[f32; 4]; 16],
}
impl Effect {
    pub(super) fn new(source: &Texture, t: i32, index: usize) -> Self {
        let w = source.width() as f32;
        let h = source.height() as f32;
        Self {
            size: [w, h, w / h, 0.],
            clock: [t as f32 / 60., t.rem_euclid(9371) as f32, index as f32, 0.],
            layer: [2. * w / h, 2., 1., 1.],
            forward: Mat4::IDENTITY.to_cols_array(),
            inverse: Mat4::IDENTITY.to_cols_array(),
            ..Self::zeroed()
        }
    }
    fn placement(&mut self, row: &Layer, t: i32, quad: Option<&art::Quad>) {
        let basis = super::art::Quad::placement(row, t);
        self.forward = basis.to_cols_array();
        let inverse = basis.inverse();
        if inverse.is_finite() {
            self.inverse = inverse.to_cols_array();
        }
        self.layer = art::Quad::layer_size(row, t, quad);
    }
    pub(super) fn values(&mut self, layer: &Layer, t: i32, spec: &serde_json::Value) {
        if layer.asset == "pack_voiceNote"
            && let Some(level) = layer.prop("param_level")
        {
            // The entire voice note is visible while its playhead animates.
            // Evaluate the authored envelope, including any changes to interpolation.
            let keys = &level.track.keys;
            let start = keys.first().map_or(0, |k| k.frame);
            let duration = i64::from(keys.last().map_or(start, |k| k.frame)) - i64::from(start);
            for (i, sample) in self.meter.iter_mut().flatten().enumerate() {
                let frame = i64::from(start) + duration * i as i64 / 63;
                *sample = level.at(frame as i32) as f32;
            }
        }
        for (value, prop) in self.parameters.iter_mut().flatten().zip(arr(spec, "params")) {
            *value = layer.f(s(prop, "id"), t, n(prop, "value", 0.) as f32);
        }
    }
}

impl Renderer {
    fn pack_card(&mut self, code: &str, hover: Option<u32>) -> Result<Texture> {
        let item = self.lib.entry("packs", code).context("Missing pack")?;
        let kind = s(item, "kind").to_owned();
        if kind == "transition" {
            let id = s(
                self.lib.entry("recipes", code).context("Missing transition")?,
                "transition",
            )
            .to_owned();
            return self.card("transitions", &id, hover);
        }
        let span = int(item, "duration", 0).clamp(0, 7200);
        let tick = if let Some(frame) = hover {
            let t = ((frame % 2880) * 60 / 24) as i32;
            if span > 0 {
                (t % (span + 19)).min(span - 1)
            } else {
                t
            }
        } else {
            match code {
                "pack_pinFlash" => 5,
                "pack_heartBurst" => 1,
                "pack_token" => 29,
                "pack_zoomHit" => 1,
                "pack_recoil" => (span as f32 * 0.17) as i32,
                "pack_killFeed" => (span as f32 * 0.72) as i32,
                _ if span > 0 => (span as f32 * 0.48) as i32,
                _ => 94,
            }
        };
        let (project, id) = crate::packs::swatch(&self.lib, code, tick)?;
        let scene = project.sources.first().context("Missing pack sample")?;
        let view = View::new(&project, scene, Path::new(""), tick, [192, 108]);
        let mut frame = Frame::new(&self.gpu);
        let shape = self.gpu.target(192, 108);
        let type_sample = kind == "type"
            || matches!(
                code,
                "pack_chalk"
                    | "pack_message"
                    | "pack_foldedNote"
                    | "pack_orbitType"
                    | "pack_laminate"
                    | "pack_inkShift"
                    | "pack_tapeLock"
            );
        let scene_state = Effect::new(&shape, 0, if type_sample { 302 } else { 0 });
        let image = if matches!(kind.as_str(), "effect" | "stack" | "type") {
            let base = self.pass(&mut frame, "Coast", &scene_state, &shape, Inputs::default())?;
            self.effects(
                &mut frame,
                &view,
                if kind == "type" { &id } else { "" },
                base,
                None,
            )?
        } else {
            let result = self.render(&view)?;
            if let Some(warning) = result.warnings.first() {
                bail!("Pack preview {id}: {warning}")
            }
            result.texture
        };
        let out = self.pass(&mut frame, "ShowCard", &scene_state, &image, Inputs::default())?;
        self.gpu.submit(frame.cmd.finish());
        Ok(out)
    }
}

// The built-in gallery uses the very same shader programs and controls as
// a shot. No project code or project file may be executed by a preview.
impl Renderer {
    pub fn card(&mut self, table: &str, code: &str, hover: Option<u32>) -> Result<Texture> {
        if table == "packs" {
            return self.pack_card(code, hover);
        }
        ensure!(
            matches!(table, "effects" | "transitions"),
            "Select a built-in effect or transition"
        );
        let index = self
            .lib
            .all(table)
            .iter()
            .position(|x| s(x, "id") == code)
            .context("Unknown gallery item")?;
        let mut f = Frame::new(&self.gpu);
        let shape = self.gpu.target(192, 108);
        let alt = if table == "effects" && matches!(index, 86 | 90 | 91) {
            index
        } else {
            0
        };
        let scenery = Effect::new(&shape, 0, alt);
        let day = self.pass(&mut f, "Coast", &scenery, &shape, Inputs::default())?;
        let pic = if table == "effects" && code == motion::ID {
            let image = self.motion_card(&mut f, day, hover)?;
            self.pass(&mut f, "ShowCard", &scenery, &image, Inputs::default())?
        } else if table == "transitions" {
            let night = self.pass(
                &mut f,
                "Coast",
                &Effect::new(&shape, 0, 301),
                &shape,
                Inputs::default(),
            )?;
            // White flash reaches solid white well before the midpoint.
            // Use its rising edge for the still. Hover plays the whole cut.
            let poster = if code == "blaze" { 0.24 } else { 0.371 };
            let u = hover.map_or(poster, |f| {
                let t = (((f % 42) as f32 - 6.) / 29.).clamp(0., 1.);
                t * t * (3. - 2. * t)
            });
            let mut state = Effect::new(&day, 0, index);
            state.parameters[0] = [u, 0., 0., 0.];
            self.pass(
                &mut f,
                "Cut",
                &state,
                &day,
                Inputs {
                    other: Some(&night),
                    ..Default::default()
                },
            )?
        } else {
            let frame = hover.map_or(if (103..=120).contains(&index) { 2 } else { 72 }, |i| {
                ((i % 2880) * 60 / 24) as i32
            });
            let mut layer = self.lib.effect(code, "", 7200)?;
            if code == "colorGrade" {
                layer.grade(&self.lib, "teal", 0)?;
            }
            let mut state = Effect::new(&day, frame, index);
            state.values(
                &layer,
                frame,
                self.lib.entry(table, code).context("Missing effect")?,
            );
            let image = self.pass(&mut f, effect_pass(index, code), &state, &day, Inputs::default())?;
            self.pass(&mut f, "ShowCard", &scenery, &image, Inputs::default())?
        };
        self.gpu.submit(f.cmd.finish());
        Ok(pic)
    }
}
fn effect_pass(index: usize, code: &str) -> &str {
    match index {
        0..=13 => "Basic",
        14 => "Smoke",
        15 => "Dust",
        16..=21 => "Motion",
        22..=31 => "Pigments",
        32..=41 => "Signal",
        42..=51 => "Optics",
        52..=61 => "Lighting",
        62..=71 => "Atmosphere",
        72..=81 => "PrintLab",
        82..=91 => "Mattes",
        92..=101 => "Rhythm",
        102 => "ColorAdjust",
        103..=120 => "BeatAccent",
        _ => code,
    }
}
#[derive(Default)]
pub(super) struct Inputs<'a> {
    pub size: Option<[u32; 2]>,
    pub other: Option<&'a Texture>,
    pub subject: Option<&'a Texture>,
    pub camera: Option<&'a Texture>,
    pub moment: Option<&'a Texture>,
}
impl Renderer {
    pub(super) fn pass(
        &mut self,
        f: &mut Frame,
        program: &str,
        state: &Effect,
        source: &Texture,
        extra: Inputs<'_>,
    ) -> Result<Texture> {
        let (frag, vertex, n, mask, kind) = if let Some((code, bindings, kind)) = motion::pass(program) {
            (code, None, 3, bindings, kind)
        } else {
            let (code, vertex, n, bindings) =
                original(program).with_context(|| format!("Effect program {program} is missing"))?;
            (code, vertex, n, bindings, PassType::Canvas)
        };
        let particles = program == "Dust";
        let count = if particles {
            ((state.parameters[0][1] * 720.) as u32)
                .saturating_add(1)
                .clamp(1, 720)
                * 6
        } else {
            n
        };
        if !self.fx.contains_key(program) {
            let pipeline = shader_pipeline(
                &self.gpu.device,
                program,
                frag,
                Some(vertex.unwrap_or(include_str!("fx.wgsl"))),
                kind,
                1,
                vertex
                    .is_some()
                    .then_some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            )?;
            self.fx.insert(program.to_owned(), pipeline);
        }
        let p = self.fx.get(program).context("Shader failed to load")?;
        let inputs = [
            source,
            extra.other.unwrap_or(source),
            extra.subject.unwrap_or(source),
            extra.camera.unwrap_or(source),
            extra.moment.unwrap_or(&self.white),
        ];
        let views = inputs.map(|x| x.create_view(&Default::default()));
        let uniform = uniform(&self.gpu, state);
        let mut entries = vec![BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }];
        for (binding, slot) in [(1, 0), (3, 1), (5, 2), (6, 3), (7, 4)] {
            if mask & (1 << binding) != 0 {
                entries.push(BindGroupEntry {
                    binding,
                    resource: BindingResource::TextureView(&views[slot]),
                })
            }
        }
        if mask & 4 != 0 {
            entries.push(BindGroupEntry {
                binding: 2,
                resource: BindingResource::Sampler(&self.sampler),
            })
        }
        let binding = self.gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some(program),
            layout: &p.get_bind_group_layout(0),
            entries: &entries,
        });
        let [w, h] = extra.size.unwrap_or([source.width(), source.height()]);
        let result = self.gpu.pass_texture(w, h, 1, kind.target_format());
        let dest = result.create_view(&Default::default());
        if particles {
            f.cmd
                .copy_texture_to_texture(source.as_image_copy(), result.as_image_copy(), source.size());
        }
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some(program),
            color_attachments: &[attachment(&dest, (!particles).then_some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(p);
        pass.set_bind_group(0, &binding, &[]);
        pass.draw(0..count, 0..1);
        drop(pass);
        f.triangles += u64::from(count / 3);
        Ok(result)
    }
    fn apply_region(
        &self,
        f: &mut Frame,
        mode: f32,
        base: &Texture,
        after: Texture,
        mask: Option<&Texture>,
    ) -> Texture {
        let Some(matte) = mask.filter(|_| mode > 0.) else {
            return after;
        };
        let result = self.gpu.target(base.width(), base.height());
        let dest = result.create_view(&Default::default());
        let views = [base, &after, matte].map(|t| t.create_view(&Default::default()));
        let mut entries = views
            .iter()
            .enumerate()
            .map(|(i, v)| BindGroupEntry {
                binding: i as u32,
                resource: BindingResource::TextureView(v),
            })
            .collect::<Vec<_>>();
        let params = uniform(&self.gpu, &[mode; 4]);
        entries.push(BindGroupEntry {
            binding: 3,
            resource: params.as_entire_binding(),
        });
        let group = self.gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("FX coverage"),
            layout: &self.region.get_bind_group_layout(0),
            entries: &entries,
        });
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Apply region"),
            color_attachments: &[attachment(&dest, Some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(&self.region);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        result
    }
    pub(super) fn effects(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        owner: &str,
        mut source: Texture,
        quad: Option<&art::Quad>,
    ) -> Result<Texture> {
        let scope = if owner.is_empty() {
            v.source.output().map_or("", |l| l.id.as_str())
        } else {
            owner
        };
        let stack = v.source.effect_stack(scope, v.tick);
        let camera = source.clone();
        let mask = f.subject.take();
        for layer in stack.into_iter().filter(|l| l.visible(v.tick)) {
            // A reference sample stops at the same point in this stack.
            if f.reference.as_deref() == Some(layer.id.as_str()) {
                break;
            }
            if v.project
                .asset(&layer.asset)
                .is_some_and(|a| s(a, "kind") == "lut")
            {
                match self.grader.run(&self.gpu, f, v, layer, &source) {
                    Ok(tex) => {
                        source =
                            self.apply_region(f, layer.f("fxRegion", v.tick, 0.), &source, tex, mask.as_ref())
                    }
                    Err(e) => f.warn(layer, &e),
                }
                continue;
            }
            if v.project
                .asset(&layer.asset)
                .is_some_and(|asset| s(asset, "kind") == "script")
                && !layer.asset.starts_with("pack_")
            {
                match self.look_image(
                    f,
                    v,
                    layer,
                    owner,
                    super::looks::Inputs {
                        quad,
                        source: Some(&source),
                        subject: mask.as_ref(),
                        camera: Some(&camera),
                        ..Default::default()
                    },
                ) {
                    Ok(tex) => {
                        source =
                            self.apply_region(f, layer.f("fxRegion", v.tick, 0.), &source, tex, mask.as_ref())
                    }
                    Err(e) => f.warn(layer, &e),
                }
                continue;
            }
            let mut code = s(&layer.meta, "effectType");
            if layer.asset.starts_with("pack_") {
                code = &layer.asset
            }
            if code == motion::ID {
                if f.reference.is_none() {
                    match self.motion_blur(f, v, layer, &source, quad) {
                        Ok(Some(tex)) => {
                            source = self.apply_region(
                                f,
                                layer.f("fxRegion", v.tick, 0.),
                                &source,
                                tex,
                                mask.as_ref(),
                            )
                        }
                        Ok(None) => (),
                        Err(e) => f.warn(layer, &e),
                    }
                }
                continue;
            }
            let Some((index, spec)) = self
                .lib
                .all("effects")
                .iter()
                .enumerate()
                .find(|(_, x)| s(x, "id") == code)
            else {
                f.warn(layer, &anyhow::anyhow!("Effect {code} is not installed"));
                continue;
            };
            if index >= 14 && layer.v("strength", v.tick, 1.) <= 0. {
                continue;
            }
            let mut state = Effect::new(&source, v.tick, index);
            state.values(layer, v.tick, spec);
            if let Some(row) = v.source.layer(scope).filter(|l| l.canvas() && !l.camera_rect()) {
                state.placement(row, v.tick, quad);
            }
            let moment =
                (layer.f("param_follow", v.tick, 0.) > 0.).then(|| self.measure(f, &source, layer, v.tick));
            let extra = Inputs {
                subject: mask.as_ref(),
                camera: Some(&camera),
                moment: moment.as_ref(),
                ..Default::default()
            };
            match self.pass(f, effect_pass(index, code), &state, &source, extra) {
                Ok(tex) => {
                    source =
                        self.apply_region(f, layer.f("fxRegion", v.tick, 0.), &source, tex, mask.as_ref())
                }
                Err(e) => f.warn(layer, &e),
            }
        }
        Ok(source)
    }
}
