// SPDX-License-Identifier: MPL-2.0
//! The desktop viewer, exports and MCP requests render the same immutable snapshot.
mod art;
mod callback;
mod deform;
mod draws;
mod follow;
mod looks;
mod lut;
mod mipmap;
mod motion;
mod pins;
mod pipeline;
mod resident;
mod surfaces;
mod toon;
mod world;
pub use resident::BUDGET as ASSET_BUDGET;
mod typography;
pub use typography::FontSamples;
pub(crate) use typography::verify_typeface;
pub fn verify_bitmap(path: &Path) -> Result<()> {
    typography::verify_bitmap(path)
}
mod fx;
mod joins;

use crate::{
    geometry::{CanvasPlane, Lens},
    gpu::{Gpu, attachment},
    media::Decoders,
    model::*,
};
use anyhow::{Context, Result, bail, ensure};
pub use art::{CanvasItem, source_point, source_uv};
use pipeline::*;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};
use wgpu::*;
pub use world::Pick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceTool {
    Pose,
    Crop,
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    pub project: &'a Project,
    pub source: &'a Source,
    pub root: &'a Path,
    pub size: [u32; 2],
    pub tick: i32,
    pub canvas_plane: bool,
    pub edit_grid: bool,
    pub grid_light: bool,
    pub lens: Option<Lens>,
    pub selected: &'a [String],
}
impl<'a> View<'a> {
    pub fn new(project: &'a Project, source: &'a Source, root: &'a Path, tick: i32, size: [u32; 2]) -> Self {
        Self {
            project,
            source,
            root,
            size,
            tick,
            canvas_plane: false,
            edit_grid: false,
            grid_light: false,
            lens: None,
            selected: &[],
        }
    }
    pub fn aspect(&self) -> f32 {
        self.size[0] as f32 / self.size[1].max(1) as f32
    }
    pub fn background(&self, opaque: f32) -> Color {
        let Some(out) = self.source.output() else {
            return color([0.06, 0.07, 0.08, 1.]);
        };
        let [r, g, b] = out.rgb(self.tick);
        color([r, g, b, out.f("backgroundAlpha", self.tick, 1.).max(opaque)])
    }
}

/// A texture with known coverage can skip destination blending. Treat
/// unknown content as transparent. No GPU readback is needed for this hint.
#[derive(Clone)]
struct SurfaceImage {
    texture: Texture,
    opaque: bool,
}

pub struct Rendered {
    pub sheet: Option<CanvasPlane>,
    pub texture: Texture,
    pub triangles: u64,
    pub warnings: Vec<String>,
    pub picks: Vec<Pick>,
    pub items: Vec<CanvasItem>,
}
/// An unavailable video should only prevent delivery if a rendered frame actually
/// needs it. Editing and reviewing still show the other layers with warnings.
#[derive(Debug)]
pub(crate) struct MissingFootage(String);
impl std::fmt::Display for MissingFootage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for MissingFootage {}

struct Frame {
    require_footage: bool,
    footage_error: Option<MissingFootage>,
    sheet: Option<(CanvasPlane, Texture)>,
    subject: Option<Texture>,
    reference: Option<String>,
    cmd: CommandEncoder,
    triangles: u64,
    picks: Vec<Pick>,
    items: Vec<CanvasItem>,
    warnings: Vec<String>,
    stack: Vec<String>,
    total: u32,
}
impl Frame {
    fn new(gpu: &Gpu) -> Self {
        Self {
            sheet: None,
            require_footage: false,
            footage_error: None,
            subject: None,
            reference: None,
            cmd: gpu.device.create_command_encoder(&Default::default()),
            triangles: 0,
            picks: vec![],
            items: vec![],
            warnings: vec![],
            stack: vec![],
            total: 0,
        }
    }
    /// Preview can skip an unavailable layer and show a warning. A final
    /// export must stop when an active source is unavailable, even in a
    /// nested scene where a local drawing error would otherwise be handled.
    fn load_media<T>(&mut self, view: &View<'_>, row: &Layer, load: impl FnOnce() -> Result<T>) -> Result<T> {
        if !self.require_footage {
            return load();
        }
        let check = || {
            if let Some(asset) = view.project.asset(&row.asset) {
                view.project.verify_managed(view.root, asset)?;
            }
            load()
        };
        check().inspect_err(|err| {
            self.footage_error.get_or_insert_with(|| {
                MissingFootage(format!(
                    "Cannot render {} {} at frame {}. {err:#}",
                    row.kind, row.name, view.tick
                ))
            });
        })
    }
    fn warn(&mut self, row: &Layer, err: &anyhow::Error) {
        if self.warnings.len() < 32 {
            self.warnings.push(format!("{} — {err:#}", row.name));
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Loads {
    pub video: crate::media::DecodeStats,
    pub models: u64,
    pub images: u64,
    pub asset_bytes: u64,
    pub scripts: u64,
    pub conversions: u64,
    pub reused: u64,
    pub cached: usize,
    pub resident: u64,
    pub evictions: u64,
    pub embedded: u64,
    pub texture_reuses: u64,
    pub shadow_hits: u64,
    pub shadow_passes: u64,
}
pub struct Renderer {
    draws: draws::Pool,
    attachments: Option<world::attachments::Attachments>,
    atlas: world::shadows::Atlas,
    pub loads: Loads,
    flat: Buffer,
    grids: pins::Library,
    generated: callback::Cache,
    grader: lut::Grader,
    callback: crate::extensions::Callback,
    pub gpu: Gpu,
    white: Texture,
    sampler: Sampler,
    msaa: u32,
    follow: ComputePipeline,
    deform: ComputePipeline,
    mipmap: RenderPipeline,
    glyphs: RenderPipeline,
    mask: RenderPipeline,
    distance: RenderPipeline,
    defocus: RenderPipeline,
    selection: RenderPipeline,
    shadow: RenderPipeline,
    maps: Option<Texture>,
    region: RenderPipeline,
    lighting: LightingPipelines,
    edit_grid: RenderPipeline,
    canvas_plane: RenderPipeline,
    programs: HashMap<String, Arc<looks::Program>>,
    blank: BindGroup,
    toons: HashMap<(String, usize), toon::Style>,
    materials: crate::material::Library,
    quads: Vec<RenderPipeline>,
    inserts: Vec<RenderPipeline>,
    fx: HashMap<String, RenderPipeline>,
    lib: Catalog,
    assets: Vec<Arc<serde_json::Value>>,
    permissions: Vec<String>,
    root: PathBuf,
    stills: resident::Cache<String, Texture>,
    decoders: Decoders,
    fonts: Option<typography::Fonts>,
    text: resident::Cache<(typography::Key, [u32; 7]), art::Letters>,
    models: resident::Cache<String, Arc<[Arc<world::Part>]>>,
}
impl Renderer {
    pub fn new(gpu: Gpu) -> Result<Self> {
        let d = &gpu.device;
        let white = upload(&gpu, 1, 1, &[255; 4])?;
        let sampler = d.create_sampler(&SamplerDescriptor {
            label: Some("Bilinear"),
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let msaa = 4;
        let blend = BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let canvas_plane = shader_pipeline(
            d,
            "2D composition in 3D",
            include_str!("canvas_plane.wgsl"),
            None,
            PassType::Sky,
            msaa,
            Some(blend),
        )?;
        let edit_grid = shader_pipeline(
            d,
            "Editor grid",
            include_str!("edit_grid.wgsl"),
            None,
            PassType::Grid,
            msaa,
            Some(blend),
        )?;
        let lighting = LightingPipelines::new(d, msaa)?;
        use wgpu::util::DeviceExt;
        let xy = [[0f32, 0.], [1., 0.], [0., 1.], [0., 1.], [1., 0.], [1., 1.]].map(|[u, v]| [u, v, u, v]);
        let flat = d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Undeformed canvas"),
            contents: bytemuck::cast_slice(&xy),
            usage: BufferUsages::VERTEX,
        });
        let mut quads = vec![];
        let mut inserts = vec![];
        for (src_factor, dst_factor) in [
            (BlendFactor::One, BlendFactor::OneMinusSrcAlpha),
            (BlendFactor::One, BlendFactor::One),
            (BlendFactor::One, BlendFactor::OneMinusSrc),
            (BlendFactor::Dst, BlendFactor::OneMinusSrcAlpha),
        ] {
            let mode = BlendState {
                color: BlendComponent {
                    src_factor,
                    dst_factor,
                    operation: BlendOperation::Add,
                },
                alpha: blend.alpha,
            };
            inserts.push(shader_pipeline(
                d,
                "Canvas inside a camera",
                include_str!("quad.wgsl"),
                None,
                PassType::Artwork,
                msaa,
                Some(mode),
            )?);
            quads.push(shader_pipeline(
                d,
                "Canvas composition",
                include_str!("quad.wgsl"),
                None,
                PassType::Artwork,
                1,
                Some(mode),
            )?);
        }
        let fx = HashMap::new();
        let deform = deform::pipeline(d)?;
        let follow = follow::pipeline(d)?;
        let glyphs = typography::atlas::make(&gpu)?;
        let mipmap = pipeline(d, include_str!("mipmap.wgsl"), "Downsample", false, 1, None)?;
        let shadow = shader_pipeline(
            d,
            "Shadow depth",
            include_str!("mask.wgsl"),
            None,
            PassType::Depth,
            1,
            None,
        )?;
        let selection = pipeline(
            d,
            include_str!("selection.wgsl"),
            "Selection contour",
            false,
            1,
            Some(blend),
        )?;
        let mask = pipeline(d, include_str!("mask.wgsl"), "Subject matte", true, msaa, None)?;
        let region = pipeline(d, include_str!("region.wgsl"), "Effect region", false, 1, None)?;
        let blank = toon::empty(&gpu, &lighting.opaque, &white);
        let grader = lut::Grader::new(d)?;
        let distance = shader_pipeline(
            d,
            "Camera focus distance",
            include_str!("mask.wgsl"),
            None,
            PassType::Distance,
            1,
            None,
        )?;
        let defocus = pipeline(
            d,
            include_str!("world/focus.wgsl"),
            "Camera depth of field",
            false,
            1,
            None,
        )?;
        let draws = draws::Pool::new(d, &lighting.opaque, &shadow, &mask, &distance);
        Ok(Self {
            draws,
            attachments: None,
            atlas: Default::default(),
            loads: Loads::default(),
            flat,
            canvas_plane,
            grids: Default::default(),
            generated: Default::default(),
            grader,
            callback: Default::default(),
            gpu,
            white,
            sampler,
            deform,
            follow,
            mipmap,
            glyphs,
            mask,
            distance,
            defocus,
            selection,
            shadow,
            maps: None,
            region,
            lighting,
            edit_grid,
            blank,
            programs: HashMap::new(),
            toons: HashMap::new(),
            materials: Default::default(),
            quads,
            inserts,
            msaa,
            fx,
            lib: Catalog::load()?,
            assets: vec![],
            permissions: vec![],
            root: PathBuf::new(),
            stills: resident::Cache::new(resident::SURFACES, 512),
            decoders: Decoders::default(),
            models: resident::Cache::new(resident::MODELS, 512),
            fonts: None,
            text: resident::Cache::new(resident::TYPE, 240),
        })
    }
    /// Enable the preview worker’s independent seek cache.
    pub fn hardware_decode(&mut self, enabled: bool) {
        self.decoders
            .configure_hardware(enabled.then_some(&self.gpu.name));
    }
    /// Drop FFmpeg handles when idle, retaining seek proxies and GPU textures.
    pub fn release_video_readers(&mut self) {
        self.decoders.release_readers();
    }
    pub fn optimize_seeks(&mut self) {
        self.decoders.seekable();
    }
    pub fn counts(&self) -> Loads {
        Loads {
            video: self.decoders.stats,
            scripts: self.loads.scripts + self.callback.calls,
            cached: self.text.len() + self.stills.len() + self.models.len(),
            resident: self.text.bytes + self.stills.bytes + self.models.bytes,
            evictions: self.text.evictions + self.stills.evictions + self.models.evictions,
            ..self.loads
        }
    }
    fn cache_texture(&mut self, key: String, texture: &Texture) {
        let before = self.stills.evictions;
        if !self
            .stills
            .insert(key, texture.clone(), resident::texture_bytes(texture))
            || self.stills.evictions != before
        {
            // Cached bindings own texture views. Release them when an image is
            // evicted, and rebuild bindings for the still-visible slots only.
            self.toons.clear();
        }
    }
    pub fn flush(&mut self) {
        self.draws.clear();
        self.attachments = None;
        self.maps = None;
        self.atlas = Default::default();
        self.loads.scripts += self.callback.calls;
        self.grids = Default::default();
        self.grader.clear();
        self.generated = Default::default();
        self.callback = Default::default();
        self.fonts = None;
        self.programs.clear();
        self.toons.clear();
        self.materials = Default::default();
        self.stills.clear();
        self.models.clear();
        self.text.clear();
        self.decoders.clear();
    }
    pub fn render(&mut self, view: &View<'_>) -> Result<Rendered> {
        self.render_view(view, None, false)
    }

    pub(crate) fn render_export(&mut self, view: &View<'_>) -> Result<Rendered> {
        self.render_view(view, None, true)
    }

    /// The editable face of a 3D plane, in plane coordinates. The same artwork,
    /// crop and pin mesh also drive the projected result in the scene.
    pub fn render_surface(&mut self, view: &View<'_>, id: &str, tool: SurfaceTool) -> Result<Rendered> {
        let layer = view.source.layer(id).context("Artwork layer missing")?;
        ensure!(
            layer.world()
                && match tool {
                    SurfaceTool::Pose => layer.pin_target(),
                    SurfaceTool::Crop => layer.surface_crop(),
                },
            "Choose artwork placed in 3D"
        );
        self.render_view(view, Some((layer, tool)), false)
    }

    fn render_view(
        &mut self,
        view: &View<'_>,
        surface: Option<(&Layer, SurfaceTool)>,
        require_footage: bool,
    ) -> Result<Rendered> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d.min(8192);
        ensure!(
            view.size.iter().all(|d| (1..=limit).contains(d)),
            "Selected render size exceeds the GPU limit of {limit}"
        );
        ensure!(
            (0..view.source.ticks).contains(&view.tick),
            "Playhead outside scene"
        );
        let assets = &view.project.assets;
        let permits = assets
            .iter()
            .filter(|a| view.project.grants.allowed(view.root, a))
            .map(|a| s(a, "id").to_owned())
            .collect::<Vec<_>>();
        if self.root != view.root
            || self.permissions != permits
            || self.assets.len() > assets.len()
            || self.assets.iter().zip(assets).any(|(a, b)| {
                !Arc::ptr_eq(a, b)
                    && !(s(a, "kind") == "material" && s(b, "kind") == "material" && s(a, "id") == s(b, "id"))
            })
        {
            self.flush();
            self.root = view.root.to_owned();
            self.assets = assets.clone();
            self.permissions = permits;
        } else if assets.len() > self.assets.len() {
            self.assets = assets.clone();
        }
        self.draws.begin();
        self.atlas.begin();
        let mut f = Frame::new(&self.gpu);
        f.require_footage = require_footage;
        let texture = if let Some((art, tool)) = surface {
            self.artwork_preview(&mut f, view, art, tool)?
        } else if let Some(lens) = view.lens {
            // Build the real composite once in the same GPU command buffer.
            // Capture its picks before rendering the free 3D editor camera.
            if view.canvas_plane
                && let Some(plane) = CanvasPlane::for_scene(view.project, view.source, view.tick)
            {
                let [sw, sh] = view.source.dimensions(view.project);
                let long = view.size[0].max(view.size[1]).clamp(128, 2048);
                let scale = long as f64 / sw.max(sh).max(1) as f64;
                let size = [sw, sh].map(|d| ((d as f64 * scale).round() as u32).max(1));
                let shot = View::new(view.project, view.source, view.root, view.tick, size);
                let tex = self.compose(&mut f, &shot)?;
                f.sheet = Some((plane, tex));
                f.subject = None;
            }
            let visible = std::mem::take(&mut f.items);
            let result = self.camera(&mut f, view, None, lens)?;
            f.items = visible;
            result
        } else {
            ensure!(!view.source.is_set, "A Set needs a viewing angle");
            self.compose(&mut f, view)?
        };
        self.draws.upload(&self.gpu.queue, true);
        self.gpu.submit(f.cmd.finish());
        self.atlas.submitted();
        if require_footage && let Some(error) = f.footage_error {
            return Err(error.into());
        }
        Ok(Rendered {
            sheet: f.sheet.map(|s| s.0),
            texture,
            triangles: f.triangles,
            warnings: f.warnings,
            picks: f.picks,
            items: f.items,
        })
    }
    fn media_path(&self, v: &View<'_>, r: &Layer) -> Result<PathBuf> {
        if let Some(a) = v.project.asset(&r.asset) {
            v.project.asset_file(v.root, a)
        } else {
            resolve(v.root, &r.source)
        }
    }
    fn compose(&mut self, f: &mut Frame, view: &View<'_>) -> Result<Texture> {
        ensure!(
            !f.stack.contains(&view.source.id) && f.stack.len() < 32 && f.total < 512,
            "Invalid or excessively nested composition"
        );
        f.stack.push(view.source.id.clone());
        f.total += 1;
        let result = self.compose_inner(f, view);
        f.stack.pop();
        result
    }
    fn canvas_picture(&mut self, f: &mut Frame, view: &View<'_>, l: &Layer) -> Result<(Texture, art::Quad)> {
        let (src, q) = self.content(f, view, l)?;
        if f.stack.len() == 1 {
            self.add_item(f, l, &q);
        }
        if l.kind != "camera"
            && view
                .source
                .layers
                .iter()
                .any(|x| x.effect() && view.source.effect_owner(x, view.tick) == l.id && x.visible(view.tick))
        {
            let layer = self.gpu.target(view.size[0], view.size[1]);
            self.draw(f, &layer, &src, &q, 0, Some(Color::TRANSPARENT))?;
            return Ok((self.effects(f, view, &l.id, layer, Some(&q))?, art::Quad::full()));
        }
        Ok((src, q))
    }
    fn compose_inner(&mut self, f: &mut Frame, view: &View<'_>) -> Result<Texture> {
        let [w, h] = view.size;
        let target = self.gpu.target(w, h);
        let dest = target.create_view(&Default::default());
        drop(f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Scene backdrop"),
            color_attachments: &[attachment(&dest, Some(view.background(0.)))],
            ..Default::default()
        }));
        let cuts = view.project.cuts();
        for l in view.source.layers.iter().rev().filter(|l| l.canvas()) {
            if !l.camera_rect() && view.source.camera_for(l, view.tick).is_some() {
                continue;
            }
            match self.join(f, view, l, &cuts, &target) {
                Ok(true) => continue,
                Err(e) => f.warn(l, &e),
                _ => (),
            }
            if !l.visible(view.tick) {
                continue;
            }
            let (src, q) = match self.canvas_picture(f, view, l) {
                Ok(data) => data,
                Err(e) => {
                    f.warn(l, &e);
                    continue;
                }
            };
            self.draw(f, &target, &src, &q, l.f("blend", view.tick, 0.) as usize, None)?;
        }
        self.effects(f, view, "", target, None)
    }
}
