// SPDX-License-Identifier: MPL-2.0
//! Per-camera resources. Render nested artwork before preparing the parent's
//! shadow atlas, since a child camera can reuse the same GPU attachments.
use super::*;
use std::collections::BTreeMap;

pub(super) struct Insert {
    pub mode: usize,
    pub group: BindGroup,
    pub vertices: Buffer,
    pub count: u32,
}

pub(super) struct Inputs {
    pub inserts: BTreeMap<i32, Vec<Insert>>,
    pub sky: Option<looks::Draw>,
    pub scene: BindGroup,
    pub bg: Color,
    pub sheet: Option<BindGroup>,
    pub grid: Option<BindGroup>,
    pub need_mask: bool,
    pub selection: bool,
    pub vp: Mat4,
    pub size: [u32; 2],
}

impl Renderer {
    pub(super) fn camera_inputs(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        camera: Option<&Layer>,
        lens: Lens,
        world: &mut World,
        selection: bool,
    ) -> Result<Inputs> {
        let [width, height] = view.size;
        let vp = lens.vp(width as f32 / height as f32);
        ensure!(vp.is_finite(), "The camera transform is invalid");

        let inserts = self.camera_inserts(f, view, camera);
        let (stage, common) = self.stage(view, lens, vp, world);
        let maps = self.shadow_maps(f, &world.shadows, &world.instances);
        let sky = self.bind_environment(f, view, camera, common, world);
        let device = &self.gpu.device;
        let scene = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Camera and lights"),
            layout: &self.lighting.opaque.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: uniform(&self.gpu, &stage).as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&maps),
                },
            ],
        });

        let bg = if let Some(cam) = camera {
            match cam.f("backgroundMode", view.tick, 0.) as i32 {
                1 => Color::TRANSPARENT,
                2 => view.background(1.),
                _ => view.background(0.),
            }
        } else {
            color([0.086, 0.102, 0.133, 1.])
        };
        let need_mask = selection
            || camera.is_some_and(|c| {
                view.source.layers.iter().any(|r| {
                    r.effect()
                        && r.visible(view.tick)
                        && view.source.effect_owner(r, view.tick) == c.id
                        && (r.f("fxRegion", view.tick, 0.) > 0.
                            || view.project.asset(&r.asset).is_some_and(|a| b(a, "subjectMatte"))
                            || self.programs.get(&r.asset).is_some_and(|pr| pr.needs(3))
                            || s(&r.meta, "effectType").starts_with("script_"))
                })
            });

        let sheet = if camera.is_none()
            && view.lens.is_some()
            && let Some((plane, image)) = &f.sheet
        {
            let transform = uniform(&self.gpu, &(vp * plane.matrix()).to_cols_array());
            Some(bind(
                &self.gpu,
                &self.canvas_plane.get_bind_group_layout(0),
                &transform,
                image,
                &self.sampler,
            ))
        } else {
            None
        };
        let grid = (view.edit_grid && view.lens.is_some() && camera.is_none()).then(|| {
            let mut params = common;
            params.size[3] = f32::from(view.grid_light);
            let args = uniform(&self.gpu, &params);
            device.create_bind_group(&BindGroupDescriptor {
                label: Some("Editor grid"),
                layout: &self.edit_grid.get_bind_group_layout(0),
                entries: &[BindGroupEntry {
                    binding: 0,
                    resource: args.as_entire_binding(),
                }],
            })
        });

        Ok(Inputs {
            inserts,
            sky,
            scene,
            bg,
            sheet,
            grid,
            need_mask,
            selection,
            vp,
            size: view.size,
        })
    }
    fn camera_inserts(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        camera: Option<&Layer>,
    ) -> BTreeMap<i32, Vec<Insert>> {
        // A camera insert sits between changing depth groups. Keep the color
        // samples alive until the next group resolves, clearing only depth.
        let mut inserts = std::collections::BTreeMap::new();
        if let Some(cam) = camera {
            for l in view.source.layers.iter().rev().filter(|r| {
                r.canvas()
                    && !r.camera_rect()
                    && r.visible(view.tick)
                    && view.source.camera_for(r, view.tick) == Some(&cam.id)
            }) {
                let level = l.f("afterLayer", view.tick, 0.).round() as i32;
                match self.canvas_picture(f, view, l) {
                    Ok((image, q)) => {
                        let mode = l.f("blend", view.tick, 0.) as usize;
                        let Some(pipeline) = self.inserts.get(mode) else {
                            f.warn(l, &anyhow::anyhow!("Invalid blend mode"));
                            continue;
                        };
                        let material = bind(
                            &self.gpu,
                            &pipeline.get_bind_group_layout(0),
                            &uniform(&self.gpu, &q.data),
                            &image,
                            &self.sampler,
                        );

                        let (vertices, count) = self.shape_buffer(&q);
                        inserts.entry(level).or_insert_with(Vec::new).push(Insert {
                            mode,
                            group: material,
                            vertices,
                            count,
                        });
                    }
                    Err(e) => f.warn(l, &e),
                }
            }
        }

        inserts
    }

    fn stage(&self, view: &View<'_>, lens: Lens, vp: Mat4, world: &World) -> (Stage, looks::State) {
        let mut lights = [Light::zeroed(); 32];
        let count = world.lights.len();
        for (dst, src) in lights.iter_mut().zip(world.lights.iter().copied()) {
            *dst = src;
        }
        let out = view.source.output();
        let mut shadows = [Projection::zeroed(); shadows::LIMIT];
        shadows[..world.shadows.len()].copy_from_slice(&world.shadows);
        let stage = Stage {
            shadows,
            vp: vp.to_cols_array(),
            eye: lens.eye.extend(0.).into(),
            lighting: [
                out.map_or(0.4, |o| o.f("ambient", view.tick, 0.4)),
                count as f32,
                world.shadows.len() as f32,
                0.,
            ],
            lights,
        };
        let mut common = looks::State::new(view);
        common.view(lens.eye, stage.lighting[0], vp);
        common.clock[2] = count as f32;
        for (i, light) in lights.iter().enumerate() {
            common.lights[i] = light.origin;
            common.colors[i] = light.color;
            common.aims[i] = light.aim;
            common.cones[i] = light.cone;
        }

        common.clock[3] = world.shadows.len() as f32;
        for (i, projection) in world.shadows.iter().enumerate() {
            (common.shadow_projection[i], common.controls[i]) = projection.parameters();
        }

        (stage, common)
    }

    fn bind_environment(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        camera: Option<&Layer>,
        common: looks::State,
        world: &mut World,
    ) -> Option<looks::Draw> {
        let out = view.source.output();
        // Inserted canvases may render nested cameras using the same atlas.
        // Bind the parent's maps only after those cameras have finished.
        let uses_shadows = out.is_some_and(|r| !s(&r.meta, "lookId").is_empty())
            || world
                .instances
                .iter()
                .filter_map(|it| it.custom.as_ref())
                .any(|surf| (7..=10).any(|slot| surf.program.needs(slot)));
        let shadow_views = if uses_shadows {
            self.shadow_views(world.shadows.len())
        } else {
            Vec::new()
        };

        let sky = if camera.is_none_or(|c| c.f("backgroundMode", view.tick, 0.) == 0.)
            && let Some(output) = out
            && output.f("materialOn", view.tick, 1.) > 0.5
            && !s(&output.meta, "lookId").is_empty()
        {
            let result = self.program(view, s(&output.meta, "lookId")).and_then(|p| {
                ensure!(p.kind == "world", "Select an environment material");
                p.bind(
                    self,
                    common,
                    output,
                    view.tick,
                    out,
                    looks::Inputs {
                        shadows: Some(&shadow_views),
                        ..Default::default()
                    },
                )
            });
            match result {
                Ok(draw) => Some(draw),
                Err(e) => {
                    f.warn(output, &e);
                    None
                }
            }
        } else {
            None
        };
        for item in &mut world.instances {
            if let Some(ref surface) = item.custom {
                let mut state = common;
                state.world = surface.transform.to_cols_array();
                state.tint = surface.tint.into();
                state.flags[0] = item.part.mesh.slot as f32;
                let sources = looks::Inputs {
                    surface: surface.image.as_ref(),
                    slot: surface.slot.as_deref(),
                    shadows: Some(&shadow_views),
                    ..Default::default()
                };
                match surface
                    .program
                    .bind(self, state, &surface.row, surface.tick, out, sources)
                {
                    Ok(draw) => item.draw = Some(draw),
                    Err(e) => f.warn(&surface.row, &e),
                }
            }
        }

        sky
    }
}
