// SPDX-License-Identifier: MPL-2.0
//! Traverse Set placements in their local clocks. Every mesh gets one
//! transform for both GPU submission and editor picking.
use super::shading::Piece;
use super::*;

#[derive(Clone, Copy)]
struct Placement<'a> {
    matrix: Mat4,
    parent: Option<&'a str>,
    order: i32,
}

struct Object {
    parts: Arc<[Arc<Part>]>,
    projected: Option<Texture>,
    transform: Mat4,
}

impl Renderer {
    pub(super) fn gather(&mut self, f: &mut Frame, view: &View<'_>, lens: Lens) -> Result<World> {
        let mut world = World {
            forward: lens.forward(),
            shadows: vec![],
            lights: vec![],
            instances: vec![],
            visited: 0,
            picks: vec![],
        };
        let at = Placement {
            matrix: Mat4::IDENTITY,

            parent: None,
            order: 0,
        };

        self.collect(f, view, at, &mut world)?;
        Ok(world)
    }
    fn collect(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        parent: Placement<'_>,
        world: &mut World,
    ) -> Result<()> {
        let t = view.tick;
        for row in &view.source.layers {
            if !row.world() || !row.visible(t) || row.kind == "camera" {
                continue;
            }
            world.visited += 1;
            ensure!(world.visited < 65536, "Too many objects in a single frame");
            let owner = parent.parent.unwrap_or(&row.id);
            let order = (parent
                .order
                .saturating_add(row.f("renderLayer", t, 0.).round() as i32))
            .clamp(-32, 32);
            if row.light() {
                ensure!(world.lights.len() < 32, "A shot supports 32 active lights");
                let light = Light::from(row, t, parent.matrix);
                if world.shadows.len() < shadows::LIMIT
                    && let Some(p) = Projection::new(row, t, parent.matrix, &light, world.lights.len())
                {
                    world.shadows.push(p);
                }
                world.lights.push(light);
                continue;
            }
            let transform = parent.matrix * local(row, t);
            if row.kind == "set" {
                let source = view.project.source(&row.source).context("Missing Set")?;
                let phase = row
                    .time(t, source.ticks)
                    .saturating_add(row.f("phase", t, 0.) as i32)
                    .rem_euclid(source.ticks.max(1));
                let at = Placement {
                    matrix: transform,

                    parent: Some(owner),
                    order,
                };

                self.collect(
                    f,
                    &View {
                        source,
                        tick: phase,
                        ..*view
                    },
                    at,
                    world,
                )?;
                continue;
            }
            let at = Placement {
                matrix: transform,
                parent: Some(owner),
                order,
            };
            self.object(f, view, row, at, world)?;
        }
        Ok(())
    }
    fn object(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        row: &Arc<Layer>,
        at: Placement<'_>,
        world: &mut World,
    ) -> Result<()> {
        let t = view.tick;
        let owner = at.parent.unwrap_or(&row.id);
        let screen = self.display_texture(f, view, row)?;
        let Some(Object {
            parts: geometry,
            projected,
            transform,
        }) = self.geometry_for(f, view, row, at.matrix)?
        else {
            return Ok(());
        };
        let selected = view.lens.is_some() && view.selected.iter().any(|k| k == owner);
        let premult = projected.is_some();
        let tint = if premult {
            Vec4::ONE
        } else {
            Vec3::from(row.rgb(t)).extend(row.f("opacity", t, 1.))
        };

        let mut surface = self.layer_surface(f, view, row, projected, screen, selected);
        let pose = geometry
            .first()
            .filter(|p| !p.rig.names.is_empty() || !p.rig.morphs.is_empty())
            .map(|p| Arc::new(p.rig.sample(row, t)));
        let joints = if view.lens.is_some()
            && row.kind == "model"
            && row.id == owner
            && !row.locked
            && view.selected.iter().any(|k| k == owner)
        {
            geometry
                .first()
                .zip(pose.as_deref())
                .map(|(p, pose)| p.rig.handles(pose, transform, row, t))
        } else {
            None
        };

        for piece in crate::packs::pose::at(row, t, geometry.len()) {
            let part = geometry.get(piece.index).context("Missing mesh piece")?;
            let transform = transform * piece.transform;
            let tint = tint * piece.tint;
            let mesh = &part.mesh;
            let (matrix, verts) =
                if let (Some(data), Some(skin), Some(pose)) = (&part.skin, &mesh.skin, &pose) {
                    (
                        transform,
                        data.apply(&self.gpu, &mut f.cmd, &self.deform, skin, pose)?,
                    )
                } else {
                    (transform * mesh.model, part.verts.clone())
                };
            if !matrix.is_finite() || matrix.determinant().abs() < 1.0e-12 {
                continue;
            }

            let geometry_piece = Piece {
                part,
                verts,
                matrix,
                transform,
                tint,
                order: at.order,
            };
            let instance = self.bind_piece(f, view, &mut surface, geometry_piece, world.forward);
            world.instances.push(instance);
            if view.lens.is_some() && !row.locked {
                world.picks.push(Pick {
                    id: owner.to_owned(),
                    mesh: mesh.clone(),
                    transform,
                    pose: pose.clone(),
                    joints: joints.clone(),
                });
            }
        }

        Ok(())
    }

    fn display_texture(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        row: &Layer,
    ) -> Result<Option<SurfaceImage>> {
        let t = view.tick;
        let screen = if row.displays_scene() && row.scene_interval().1.contains(&t) {
            let child = view
                .project
                .source(&row.source)
                .context("Missing material Scene")?;
            let size = crate::media::fit(child.dimensions(view.project), view.size[0].max(view.size[1]));
            let child_view = View {
                source: child,
                size,
                tick: row.time(row.input_tick(t), child.ticks),
                lens: None,
                selected: &[],
                ..*view
            };
            // Canvas layers use source-over alpha. A Scene Output effect
            // can replace the alpha of the completed picture.
            let output = child.output().map_or("", |row| row.id.as_str());
            let opaque = child_view.background(0.).a >= 1.
                && !child.layers.iter().any(|l| {
                    l.effect()
                        && l.visible(child_view.tick)
                        && child.effect_owner(l, child_view.tick) == output
                });
            let source = SurfaceImage {
                texture: self.compose(f, &child_view)?,
                opaque,
            };
            let mut image = self.screen_picture(f, source, row, t)?;
            image.texture = self.pyramid(f, &image.texture);
            Some(image)
        } else {
            None
        };

        Ok(screen)
    }
    fn geometry_for(
        &mut self,
        f: &mut Frame,
        view: &View<'_>,
        row: &Layer,
        mut transform: Mat4,
    ) -> Result<Option<Object>> {
        let t = view.tick;
        let mut image = None;
        let parts = match row.kind.as_str() {
            "script" | "script3d"
                if view
                    .project
                    .asset(&row.asset)
                    .is_some_and(|a| s(a, "scriptType") == "3d") =>
            {
                match self.callback_mesh(view, row) {
                    Ok(m) => m,
                    Err(e) => {
                        f.warn(row, &e);
                        return Ok(None);
                    }
                }
            }
            "model" => {
                let path = f.load_media(view, row, || {
                    let path = self.media_path(view, row)?;
                    self.parts(&row.asset, Some(&path))
                });
                match path {
                    Ok(m) => m,
                    Err(e) => {
                        f.warn(row, &e);
                        return Ok(None);
                    }
                }
            }
            kind if kind.starts_with("pack_") => self.parts(kind, None)?,
            "cube" | "floor" | "sphere" | "cylinder" | "plane" => self.parts(&row.kind, None)?,
            "text" | "video" | "image" | "imagePlane" | "solid" | "ellipse" | "scene" | "script"
            | "script2d" => {
                let dims = [
                    row.f("width", t, row.f("sizeX", t, 1.)),
                    row.f("height", t, row.f("sizeY", t, 1.)),
                ];
                let size = crate::media::fit(
                    [(dims[0].abs() * 1024.) as u32, (dims[1].abs() * 1024.) as u32],
                    view.size[0].max(view.size[1]),
                );
                let tex = match self.plane_picture(f, view, row, size) {
                    Ok(tex) => tex,
                    Err(e) => {
                        f.warn(row, &e);
                        return Ok(None);
                    }
                };
                // A projected layer is sampled in perspective. Build its
                // mip chain after the crop, deformation and all layer FX.
                image = Some(self.pyramid(f, &tex));

                if row.kind != "imagePlane" {
                    transform *= Mat4::from_scale(Vec3::new(dims[0], dims[1], 1.));
                }
                if let Some(pose) = self.pose_for(view, row, (dims[0] / dims[1].max(1e-5)).abs())? {
                    self.upload_parts(pose.plane()?)?
                } else {
                    self.parts("plane", None)?
                }
            }
            other => {
                f.warn(row, &anyhow::anyhow!("Unknown 3D object {other}"));
                return Ok(None);
            }
        };

        Ok(Some(Object {
            parts,
            projected: image,
            transform,
        }))
    }
}
