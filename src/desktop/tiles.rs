// SPDX-License-Identifier: MPL-2.0
//! Bounded thumbnail work, separate from the playback queue.
mod filmstrip;
use super::*;
use crossbeam_channel::{Receiver, Sender, bounded};
use glam::Vec3;
use image::RgbaImage;
use rekala_studio::{
    geometry::Geometry,
    gpu::Gpu,
    media,
    render::{Renderer, View},
};

pub enum Input {
    Style(Arc<Project>, PathBuf, String),
    Font(PathBuf, String, String),
    Typeface(PathBuf, String),
    Card(&'static str, String, Option<u32>),
    Cover(&'static [u8]),
    File(PathBuf),
    Video(PathBuf, i32),
    Replacement(PathBuf, i32, [u32; 2]),
    Scene(Arc<Project>, PathBuf, String),
    Model(Arc<Project>, PathBuf, String, Arc<Catalog>),
}
struct Job {
    key: String,
    serial: u64,
    input: Input,
}
type Ready = (String, u64, Option<RgbaImage>);
#[derive(Default)]
struct Hover {
    current: String,
    since: Option<Instant>,
    requested: Option<u32>,
    pending: bool,
    texture: Option<egui::TextureHandle>,
    last_seen: u64,
}
pub struct Tiles {
    hover: Hover,
    cache: HashMap<String, Option<egui::TextureHandle>>,
    used: HashMap<String, u64>,
    frame: u64,
    requests: Sender<Job>,
    queue: Receiver<Ready>,
    pub gallery: PathBuf,
    serial: u64,
    inflight: usize,
}
impl Tiles {
    pub fn new(ctx: &egui::Context, gpu: Gpu) -> Result<Self> {
        let (requests, input) = bounded::<Job>(16);
        let (result, queue) = bounded::<Ready>(20);
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("Library thumbnails".into())
            .spawn(move || {
                let mut renderer: Option<Renderer> = None;
                let mut fonts = Default::default();
                let mut decoders = filmstrip::Filmstrip::default();
                let mut serial = 0;
                loop {
                    let job = match input.recv_timeout(Duration::from_millis(500)) {
                        Ok(next) => next,
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                            decoders.idle();
                            if let Some(r) = renderer.as_mut() {
                                r.release_video_readers();
                            }
                            continue;
                        }
                        Err(_) => break,
                    };
                    if job.serial != serial {
                        decoders = Default::default();
                        renderer = None;
                        fonts = Default::default();
                        serial = job.serial;
                    }
                    let tile = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        render(&mut renderer, &mut decoders, &mut fonts, &gpu, job.input)
                    }))
                    .ok()
                    .and_then(Result::ok);
                    if result.send((job.key, job.serial, tile)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })?;
        Ok(Self {
            hover: Default::default(),
            cache: HashMap::new(),
            used: HashMap::new(),
            frame: 0,
            serial: 0,
            inflight: 0,
            requests,
            queue,
            gallery: resources::folder("assets/gallery"),
        })
    }
    pub fn ready(&self) -> bool {
        self.inflight == 0
    }
    pub fn invalidate_media(&mut self) {
        self.serial = self.serial.wrapping_add(1);
        self.inflight = 0;
        self.cache.clear();
        self.used.clear();
        self.hover = Hover::default();
    }
    pub fn collect(&mut self, ctx: &egui::Context) {
        self.frame = self.frame.wrapping_add(1);
        for (key, serial, tile) in self.queue.try_iter().take(8) {
            if serial != self.serial {
                continue;
            }
            self.inflight = self.inflight.saturating_sub(1);
            if let Some(id) = key.strip_prefix("hover/") {
                self.hover.pending = false;
                if self.hover.current == id {
                    self.hover.texture = tile.map(|img| load(ctx, &key, &img));
                }
            } else {
                self.cache
                    .insert(key.clone(), tile.map(|img| load(ctx, &key, &img)));
            }
        }
        if !self.queue.is_empty() {
            ctx.request_repaint()
        }
        if self.cache.len() > 384 {
            self.used.retain(|_, when| self.frame.saturating_sub(*when) < 180);
            self.cache.retain(|k, _| self.used.contains_key(k));
        }
    }
    pub fn fetch(&mut self, key: String, input: impl FnOnce() -> Input) -> Option<&egui::TextureHandle> {
        self.used.insert(key.clone(), self.frame);
        if !self.cache.contains_key(&key)
            && self
                .requests
                .try_send(Job {
                    key: key.clone(),
                    serial: self.serial,
                    input: input(),
                })
                .is_ok()
        {
            self.inflight += 1;
            self.cache.insert(key.clone(), None);
        }
        self.cache.get(&key)?.as_ref()
    }
    // One animated card per window. A stalled compiler or decoder holds at
    // most one request, so the gallery never gets a backlog of stale frames.
    pub fn live_card(
        &mut self,
        ctx: &egui::Context,
        table: &'static str,
        code: &str,
    ) -> Option<egui::TextureId> {
        if self.hover.current != code || self.frame.saturating_sub(self.hover.last_seen) > 1 {
            self.hover = Hover {
                current: code.into(),
                since: Some(Instant::now()),
                pending: self.hover.pending,
                ..Default::default()
            };
        }
        self.hover.last_seen = self.frame;
        let elapsed = self.hover.since?.elapsed().as_millis();
        if elapsed < 115 {
            ctx.request_repaint_after(Duration::from_millis(115 - elapsed as u64));
            return None;
        }
        let frame = (((elapsed - 115) * 24 / 1000) % 40320) as u32;
        if !self.hover.pending && self.hover.requested != Some(frame) && self.inflight < 4 {
            let job = Job {
                key: format!("hover/{code}"),
                serial: self.serial,
                input: Input::Card(table, code.to_owned(), Some(frame)),
            };
            if self.requests.try_send(job).is_ok() {
                self.hover.pending = true;
                self.hover.requested = Some(frame);
                self.inflight += 1;
            }
        }
        let remain = 1000 - ((elapsed - 115) * 24 % 1000) as u64;
        ctx.request_repaint_after(Duration::from_millis(remain.div_ceil(24)));
        self.hover.texture.as_ref().map(egui::TextureHandle::id)
    }
    pub fn font(&mut self, e: &Editor, id: &str, family: &str) -> Option<&egui::TextureHandle> {
        let path = e.project.asset(id).map_or("", |v| s(v, "path"));
        let key = format!("font/{}/{path}/{family}", e.project.id);
        self.fetch(key, || Input::Font(e.root.clone(), path.into(), family.into()))
    }
    pub fn refresh_thumbnail(&mut self, e: &Editor, id: &str) {
        // Only discard the requested library card. Leave the filmstrip,
        // gallery and pending requests for other assets intact.
        let key = format!("{}-{id}-0", e.project.id);
        self.cache.remove(&key);
        let _ = self.media(e, id, 0);
    }
    /// The preview must never reuse a filmstrip frame from before a same-name swap.
    pub fn replacement(
        &mut self,
        ticket: &str,
        review: &rekala_studio::library::Replacement,
    ) -> Option<&egui::TextureHandle> {
        if !matches!(review.kind.as_str(), "video" | "image") {
            return None;
        }
        self.fetch(format!("review-{ticket}"), || {
            let path = review.preview_path.clone();
            if review.kind == "image" {
                return Input::File(path);
            }
            let info = &review.new;
            Input::Replacement(
                path,
                (info.frames / 4).min(24),
                media::fit([info.width.max(1) as u32, info.height.max(1) as u32], 320),
            )
        })
    }
    pub fn media(&mut self, e: &Editor, id: &str, t: i32) -> Option<&egui::TextureHandle> {
        let a = e.project.asset(id)?;
        let typ = s(a, "kind");
        if typ == "font" {
            return self.fetch(format!("{}-{id}-{t}", e.project.id), || {
                Input::Typeface(e.root.clone(), s(a, "path").to_owned())
            });
        }
        if !matches!(typ, "video" | "image" | "model") {
            return None;
        }
        let key = format!("{}-{id}-{t}", e.project.id);
        self.fetch(key, || {
            if typ == "model" {
                Input::Model(e.project.clone(), e.root.clone(), id.into(), e.lib.clone())
            } else {
                let path = e.project.asset_file(&e.root, a).unwrap_or_default();
                if typ == "video" {
                    Input::Video(path, t)
                } else {
                    Input::File(path)
                }
            }
        })
    }
}
fn render(
    renderer: &mut Option<Renderer>,
    decoders: &mut filmstrip::Filmstrip,
    fonts: &mut rekala_studio::render::FontSamples,
    gpu: &Gpu,
    source: Input,
) -> Result<RgbaImage> {
    fn viewport(
        renderer: &mut Option<Renderer>,
        gpu: &Gpu,
        p: &Project,
        sc: &Source,
        root: &Path,
        lens: Option<Lens>,
    ) -> Result<RgbaImage> {
        if renderer.is_none() {
            *renderer = Some(Renderer::new(gpu.clone())?);
        }
        let render = renderer.as_mut().context("Cannot open preview")?;
        let mut v = View::new(
            p,
            sc,
            root,
            (sc.ticks / 8).min(45),
            media::fit(sc.dimensions(p), 180),
        );
        v.lens = lens;
        let out = render.render(&v)?;
        gpu.pixels(&out.texture)
    }
    match source {
        Input::Style(p, root, id) => {
            if renderer.is_none() {
                *renderer = Some(Renderer::new(gpu.clone())?);
            }
            let tex = renderer
                .as_mut()
                .context("Cannot open style renderer")?
                .style_card(&p, &root, &id)?;
            let mut img = gpu.pixels(&tex)?;
            // Unity used a display surface for the style shelf. Convert this
            // linear sample exactly once before handing the pixels to egui.
            let srgb: [u8; 256] = std::array::from_fn(|i| {
                let v = i as f32 / 255.;
                let y = if v <= 0.0031308 {
                    v * 12.92
                } else {
                    1.055 * v.powf(1. / 2.4) - 0.055
                };
                (y * 255.).round() as u8
            });
            for px in img.pixels_mut() {
                for channel in &mut px.0[..3] {
                    *channel = srgb[*channel as usize];
                }
            }
            Ok(img)
        }
        Input::Font(root, path, family) => fonts.sample(&root, path, family),
        Input::Typeface(root, path) => fonts.preview(&root, path, String::new(), "Aa"),
        Input::Card(table, code, tick) => {
            if renderer.is_none() {
                *renderer = Some(Renderer::new(gpu.clone())?);
            }
            let tex = renderer
                .as_mut()
                .context("Cannot open gallery")?
                .card(table, &code, tick)?;
            gpu.pixels(&tex)
        }
        Input::Cover(bytes) => Ok(image::load_from_memory(bytes)?.into_rgba8()),
        Input::File(p) => media::decode_image(&p, 240),
        Input::Replacement(path, t, dims) => {
            let mut reader = media::Decoders::default();
            let pixels = reader.sample("replacement", &path, t, dims)?;
            RgbaImage::from_raw(dims[0], dims[1], pixels.to_vec()).context("Invalid preview image")
        }
        Input::Video(p, t) => {
            ensure!(p.is_file(), "Select a video");
            decoders.tile(&p, t)
        }
        Input::Scene(p, root, id) => {
            let sc = p.source(&id).context("Missing Scene")?;
            viewport(renderer, gpu, &p, sc, &root, sc.is_set.then(Lens::default))
        }
        Input::Model(p, root, id, catalog) => {
            let a = p.asset(&id).context("Missing model")?;
            let path = resolve(&root, s(a, "path"))?;
            let model = Geometry::glb(&path)?;
            let mut lo = Vec3::splat(f32::MAX);
            let mut hi = Vec3::splat(f32::MIN);
            for m in &model.parts {
                for x in [m.min.x, m.max.x] {
                    for y in [m.min.y, m.max.y] {
                        for z in [m.min.z, m.max.z] {
                            let v = m.model.transform_point3(Vec3::new(x, y, z));
                            lo = lo.min(v);
                            hi = hi.max(v);
                        }
                    }
                }
            }
            let ctr = (hi + lo) * 0.5;
            let radius = (hi - lo).length() * 0.5;
            ensure!(radius.is_finite() && radius > 0., "Empty model");
            let lens = Lens {
                eye: ctr + Vec3::new(0.37, 0.31, -2.21) * radius,
                target: ctr,
                near: radius * 0.001,
                far: radius * 20.,
                ..Default::default()
            };
            let mut sc = Source {
                ticks: 10,
                width: 256,
                height: 256,
                ..Default::default()
            };
            let mut output = catalog.create("output", "Scene Output", 10)?;
            output.set("ambient", 0, 0.8)?;
            let mut lamp = catalog.create("directional", "Key light", 10)?;
            lamp.set("intensity", 0, 0.8)?;
            sc.insert(output);
            sc.insert(lamp);
            sc.insert(p.create_layer(&catalog, &sc, "model", "Preview", &id, "")?);
            viewport(renderer, gpu, &p, &sc, &root, Some(lens))
        }
    }
}
