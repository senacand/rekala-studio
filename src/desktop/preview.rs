// SPDX-License-Identifier: MPL-2.0
//! The worker owns caches and encodes wgpu commands. The UI only swaps shared texture views.
mod present;
mod report;
mod schedule;
mod storage;
mod worker;
use super::{CacheAction, Editor, Workspace, egui};
use anyhow::{Context, Result};
use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use eframe::egui_wgpu::RenderState;
use rekala_studio::{
    geometry::Lens,
    gpu::Gpu,
    model::{Project, Source},
    render::{Loads, Rendered, Renderer, SurfaceTool, View},
};
use std::collections::BTreeSet;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Monitor<'a> {
    Editor,
    Shot,
    Surface(&'a str, SurfaceTool),
}

#[derive(Clone, Debug, PartialEq)]
struct Signature {
    surface: Option<(String, SurfaceTool)>,
    canvas_plane: bool,
    edit_grid: bool,
    grid_light: bool,
    hardware: bool,
    reload: u64,
    revision: u64,
    generation: u64,
    epoch: u64,
    root: PathBuf,
    scene: String,
    // Keep cache positions in the open timeline's clock. Resolve each
    // requested frame independently, including frames prepared in advance.
    placements: Vec<rekala_studio::editor::Visit>,
    size: [u32; 2],
    lens: Option<Lens>,
    selected: Vec<String>,
}
impl Signature {
    /// Motion may outpace rendering. Only relax the field being manipulated.
    /// In particular, a previous drag in the same revision must never qualify.
    fn follows_motion(&self, target: &Self, e: &Editor) -> bool {
        let mut candidate = self.clone();
        if self.epoch != target.epoch {
            if !e.gesture_contains(self.epoch) {
                return false;
            }
            candidate.epoch = target.epoch;
        } else if self.lens.is_some() && target.lens.is_some() {
            candidate.lens = target.lens;
        }
        candidate == *target
    }

    fn bytes(&self) -> u64 {
        u64::from(self.size[0]) * u64::from(self.size[1]) * 4
    }

    fn canvas(&self, monitor: Monitor<'_>) -> bool {
        self.lens.is_none() && matches!(monitor, Monitor::Editor)
    }
}
struct Request {
    key: Signature,
    project: Arc<Project>,
    tick: i32,
    last: i32,
    disk: u64,
    playing: bool,
}
struct Output {
    world: Option<Arc<Source>>,
    counts: Loads,
    key: Signature,
    tick: i32,
    answer: Result<Rendered, String>,
    elapsed: Duration,
    disk: bool,
    loaded: bool,
    playing: bool,
    storage_error: Option<String>,
}
struct Slot {
    world: Option<Arc<Source>>,
    frame: Arc<Rendered>,
}
struct Target {
    key: Signature,
    tick: i32,
    last: i32,
}
pub struct Preview {
    terminated: Arc<std::sync::OnceLock<String>>,
    pressure: u8,
    reduced: bool,
    motion: Instant,
    reload: u64,
    updates: u64,
    #[cfg(debug_assertions)]
    pub presented_epoch: Option<u64>,
    revision: Option<u64>,
    counts: Loads,
    pub canvas_plane: bool,
    pub edit_grid: bool,
    pub hardware: bool,
    pub disk_gib: u32,
    pub rolling: bool,
    pub idle: bool,
    pub generation: u64,
    disk: BTreeSet<i32>,
    hits: usize,
    texture_hits: usize,
    prepared: usize,
    last_tick: i32,
    waiting: Instant,
    displayed: Option<Instant>,
    ready_ms: f32,
    suppressed: bool,
    start: Option<i32>,
    until: Option<i32>,
    next_storage: i32,
    current: bool,
    reviewing: bool,
    ctx: egui::Context,
    capacity: usize,

    gpu: RenderState,
    pub name: String,
    wake: Sender<Request>,
    replace: Receiver<Request>,
    result: Receiver<Output>,
    // All entries belong to signature. Changing it invalidates the whole map.
    slots: BTreeMap<i32, Slot>,
    signature: Option<Signature>,
    inflight: Option<Target>,
    display: Option<Arc<Rendered>>,
    id: Option<egui::TextureId>,
    pub tick: Option<i32>,
    pub fault: Option<String>,
    pub elapsed: f32,
    pub shown: Option<Lens>,
    /// Draw the editor handles from the same immutable scene as the GPU frame.
    pub shown_world: Option<Arc<Source>>,
    pub warm: bool,
    pub ahead: i32,
    failed: Option<i32>,
}
// Keep offscreen submissions out of display reconfiguration. Only queue
// submission is guarded. The worker can record commands while the window resizes.
fn shared_gpu(state: &RenderState, name: String) -> Gpu {
    Gpu::shared(
        state.device.clone(),
        state.queue.clone(),
        name,
        eframe::egui_wgpu::submit_offscreen,
    )
}

impl Preview {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self> {
        let gpu = cc
            .wgpu_render_state
            .as_ref()
            .context("The wgpu UI backend is required")?
            .clone();
        Self::start(gpu, cc.egui_ctx.clone())
    }
    pub fn gpu(&self) -> Gpu {
        shared_gpu(&self.gpu, self.name.clone())
    }
    pub fn companion(&self, ctx: &egui::Context) -> Result<Self> {
        Self::start(self.gpu.clone(), ctx.clone())
    }
    fn start(gpu: RenderState, ctx: egui::Context) -> Result<Self> {
        let info = gpu.adapter.get_info();
        let name = format!("{} · {:?}", info.name, info.backend);
        let renderer = shared_gpu(&gpu, name.clone());
        let (wake, jobs) = bounded(1);
        let replace = jobs.clone();
        let (send, result) = bounded(4);

        let notify = ctx.clone();
        let terminated = Arc::new(std::sync::OnceLock::new());
        let fault = terminated.clone();
        thread::Builder::new().name("GPU preview".into()).spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                worker::run(renderer, &jobs, &send, &ctx)
            }));
            let message = match outcome {
                Ok(Ok(())) => return,
                Ok(Err(e)) => format!("{e:#}"),
                Err(_) => "Unexpected rendering error. Try Reload preview.".to_owned(),
            };
            eprintln!("Preview error: {message}");
            let _ = fault.set(message.chars().take(6000).collect());
            drop(send);
            ctx.request_repaint();
        })?;
        Ok(Self {
            terminated,
            canvas_plane: false,
            edit_grid: true,
            hardware: true,
            pressure: 0,
            reduced: false,
            motion: Instant::now(),
            reload: 0,
            updates: 0,
            #[cfg(debug_assertions)]
            presented_epoch: None,
            revision: None,
            counts: Loads::default(),
            ctx: notify,
            disk_gib: 4,
            rolling: true,
            idle: true,
            generation: 0,
            disk: BTreeSet::new(),
            hits: 0,
            texture_hits: 0,
            prepared: 0,
            last_tick: -1,
            waiting: Instant::now(),
            displayed: None,
            ready_ms: 0.,
            suppressed: false,
            start: None,
            until: None,
            next_storage: 0,
            current: false,
            reviewing: false,
            capacity: 0,
            gpu,
            name,
            wake,
            replace,
            result,
            slots: BTreeMap::new(),
            inflight: None,
            signature: None,
            id: None,
            display: None,
            tick: None,
            fault: None,
            elapsed: 0.,
            shown: None,
            shown_world: None,
            warm: false,
            ahead: 0,
            failed: None,
        })
    }
    pub fn invalidate_media(&mut self) {
        self.reload = self.reload.wrapping_add(1);
        self.reset();
        if self.terminated.get().is_some() {
            match Self::start(self.gpu.clone(), self.ctx.clone()) {
                Ok(mut next) => {
                    next.hardware = self.hardware;
                    next.edit_grid = self.edit_grid;
                    next.canvas_plane = self.canvas_plane;
                    next.rolling = self.rolling;
                    next.idle = self.idle;
                    next.disk_gib = self.disk_gib;
                    next.reload = self.reload;
                    *self = next;
                }
                Err(err) => self.fault = Some(format!("Unable to restart preview. {err}")),
            }
        }
    }
    pub fn reset(&mut self) {
        self.disk.clear();
        self.hits = 0;
        self.texture_hits = 0;
        self.prepared = 0;
        self.ahead = 0;
        self.start = None;
        self.until = None;
        self.generation = self.generation.wrapping_add(1);
        self.last_tick = -1;
        self.signature = None;
        self.current = false;
        self.shown = None;
        self.shown_world = None;
        self.slots.clear();
        self.inflight = None;
        self.reviewing = false;
        self.display = None;
        self.tick = None;
        self.fault = None;
        self.failed = None;
        if let Some(id) = self.id.take() {
            self.gpu.renderer.write().free_texture(&id)
        }
    }
    pub fn frame(&self) -> Option<&Rendered> {
        self.display.as_deref()
    }
    pub fn id(&self) -> Option<egui::TextureId> {
        self.id
    }
    pub fn cached(&self) -> impl Iterator<Item = i32> + '_ {
        self.slots.keys().copied()
    }
    // The active library card can share the displayed GPU texture, including
    // during playback. Never draw a previous Scene or the camera gizmos.
    pub fn scene_card(&self, e: &Editor, is_set: bool) -> Option<(egui::TextureId, f32)> {
        let key = self.signature.as_ref()?;
        if !self.current
            || key.epoch != e.epoch
            || key.scene != e.focus.source
            || key.surface.is_some()
            || key.lens.is_some() != is_set
            || !key.placements.is_empty()
        {
            return None;
        }
        let frame = self.frame()?;
        Some((
            self.id()?,
            frame.texture.width() as f32 / frame.texture.height().max(1) as f32,
        ))
    }
    pub fn valid(&self, e: &Editor) -> bool {
        self.current
            && self.signature.as_ref().is_some_and(|s| {
                s.epoch == e.epoch
                    && s.scene == e.focus.source
                    && self.tick == Some(e.focus.time)
                    && s.placements.as_slice()
                        == if e.focus.workspace.previewing() {
                            &e.focus.parents[..]
                        } else {
                            &[][..]
                        }
            })
    }
    fn show(&mut self, t: i32, frame: Arc<Rendered>, key: &Signature, world: Option<Arc<Source>>) {
        self.current = self.signature.as_ref() == Some(key);
        if self.display.as_ref().is_some_and(|x| Arc::ptr_eq(x, &frame)) {
            return;
        }
        let texture = frame.texture.create_view(&Default::default());
        let mut ui = self.gpu.renderer.write();
        if let Some(id) = self.id {
            ui.update_egui_texture_from_wgpu_texture(
                &self.gpu.device,
                &texture,
                wgpu::FilterMode::Linear,
                id,
            );
        } else {
            self.id = Some(ui.register_native_texture(&self.gpu.device, &texture, wgpu::FilterMode::Linear));
        }
        self.revision = Some(key.revision);
        self.updates += 1;
        #[cfg(debug_assertions)]
        {
            self.presented_epoch = Some(key.epoch);
        }
        self.displayed = Some(Instant::now());
        self.ready_ms = self.waiting.elapsed().as_secs_f32() * 1000.;
        self.shown = key.lens;
        self.shown_world = world;
        self.tick = Some(t);
        self.fault = frame.warnings.first().cloned();
        self.display = Some(frame);
    }
    pub fn manage(&mut self, action: CacheAction) {
        use CacheAction::*;
        match action {
            Start => {
                self.suppressed = false;
                self.warm = true;
                self.start = None;
                self.until = None;
            }
            Stop => {
                self.warm = false;
                self.suppressed = true;
                self.start = None;
            }
            Clear => {
                self.reset();
                self.warm = false;
                self.suppressed = true;
            }

            Idle(on) => {
                self.idle = on;
                self.suppressed = false;
            }
            Playing(on) => self.rolling = on,
            Budget(limit) => {
                let budget = limit.gib();
                if budget == self.disk_gib {
                    return;
                }
                self.disk_gib = budget;
                self.warm = false;
                self.reset();
            }
        }
        self.ctx.request_repaint();
    }
    pub fn frame_counts(&self) -> (usize, usize) {
        (self.slots.len(), self.disk.len())
    }
    pub fn disk_capacity(&self, gb: u32) -> Option<i32> {
        storage::capacity(gb, self.signature.as_ref()?.bytes())
    }
    pub fn disk_ranges(&self) -> Vec<[i32; 2]> {
        let mut spans: Vec<[i32; 2]> = vec![];
        for &t in &self.disk {
            if let Some(r) = spans.last_mut()
                && r[1] + 1 == t
            {
                r[1] = t;
            } else {
                spans.push([t, t]);
            }
        }
        spans
    }
    pub fn monitor(&mut self, e: &Editor, size: [u32; 2]) -> [u32; 2] {
        if e.quality != super::MonitorQuality::Auto {
            self.pressure = 0;
            self.reduced = false;
        } else if e.focus.playing || e.in_gesture() || self.last_tick != e.focus.time {
            self.motion = Instant::now();
        } else if self.motion.elapsed() > Duration::from_millis(320) {
            self.pressure = 0;
            self.reduced = false;
        } else if self.reduced {
            self.ctx
                .request_repaint_after(Duration::from_millis(325).saturating_sub(self.motion.elapsed()));
        }
        e.quality.size(size, self.reduced)
    }
    pub fn update(
        &mut self,
        e: &Editor,
        size: [u32; 2],
        monitor: Monitor<'_>,
        review: Option<Arc<Rendered>>,
    ) -> Result<()> {
        let Some(scene) = e.active() else {
            if self.id.is_some() {
                self.reset();
            }
            return Ok(());
        };
        if !e.live && self.display.is_some() {
            return Ok(());
        }

        let mut key = self.signature_for(e, scene, size, monitor);
        self.change_frame(e.focus.time, &mut key);
        self.start_manual(e, scene, &key, monitor);

        let intermediate = self.receive(e, &key, monitor);
        if self.terminated.get().is_some() {
            return Ok(());
        }
        let t = e.focus.time;
        let stop = scene.ticks.min(t + self.capacity as i32);
        let missing = schedule::first_missing(&self.slots, t, stop);
        self.ahead = (missing - t - 1).max(0);
        self.present(e, &key, missing > t, review, intermediate);
        self.schedule(e, scene, key, monitor, missing)
    }

    fn signature_for(
        &mut self,
        e: &Editor,
        scene: &Source,
        size: [u32; 2],
        monitor: Monitor<'_>,
    ) -> Signature {
        let camera_only = !matches!(monitor, Monitor::Editor);
        let world = e.focus.workspace == Workspace::World && !camera_only;
        let mut key = Signature {
            surface: match monitor {
                Monitor::Surface(id, tool) => Some((id.to_owned(), tool)),
                _ => None,
            },
            canvas_plane: world && !scene.is_set && self.canvas_plane,
            grid_light: world && self.edit_grid && e.theme_light,
            edit_grid: world && self.edit_grid,
            hardware: self.hardware,
            reload: self.reload,
            revision: e.revision,
            generation: self.generation,
            epoch: e.epoch,
            root: e.root.clone(),
            scene: scene.id.clone(),
            placements: if e.focus.workspace.previewing() {
                e.focus.parents.clone()
            } else {
                Vec::new()
            },
            size,
            lens: world.then_some(e.focus.inspect),
            selected: if world { e.focus.selected.clone() } else { vec![] },
        };
        // During a live resize keep rendering at the previous size until the
        // worker completes its current picture. The viewport crops that texture
        // with the same vertical field of view, and keeps the handles aligned.
        if (world || camera_only)
            && let Some(req) = &self.inflight
            && req.key.size != size
            && self.signature.as_ref() == Some(&req.key)
            && req.key.scene == key.scene
            && req.key.root == key.root
        {
            key.size = req.key.size;
            self.ctx.request_repaint_after(Duration::from_millis(16));
        }
        // Picks are CPU geometry references, so keep a much shorter queue
        // for the free viewport than for the final canvas.
        let cap = if world {
            (48_000_000 / key.bytes().max(1)).clamp(2, 5) as usize
        } else {
            (320_000_000 / key.bytes().max(1)).clamp(2, 180) as usize
        };
        self.capacity = cap;

        key
    }

    /// Any frame from a different signature loses its cache slot. Keep the
    /// display in place across edits, but clear it when changing shots.
    fn change_frame(&mut self, t: i32, key: &mut Signature) {
        if self.signature.as_ref() != Some(&*key) {
            let discard = self.signature.as_ref().is_none_or(|sig| {
                sig.root != key.root
                    || sig.surface != key.surface
                    || sig.scene != key.scene
                    || sig.placements != key.placements
                    || sig.lens.is_some() != key.lens.is_some()
            });
            if self.start.is_some() {
                self.warm = false;
            }
            if discard {
                self.reset();
                key.generation = self.generation;
            }
            self.slots.clear();
            self.disk.clear();
            self.start = None;
            self.until = None;
            self.suppressed = false;
            self.prepared = 0;
            self.hits = 0;
            self.texture_hits = 0;
            self.signature = Some(key.clone());
            self.failed = None;
            self.current = false;
            self.waiting = Instant::now();
        }
        if t != self.last_tick {
            if self.slots.contains_key(&t) {
                self.texture_hits += 1;
            }
            self.last_tick = t;
            self.waiting = Instant::now();
            self.suppressed = false;
            if self.start.is_some() {
                self.warm = false;
                self.start = None;
            }
        }
    }

    /// Hit testing uses the picture that was actually drawn. When that input
    /// edits a layer, start rendering it now instead of one redraw later.
    pub fn after_drag(&mut self, e: &Editor) -> Result<()> {
        let Some(mut key) = self.signature.clone() else {
            return Ok(());
        };
        if !e.live
            || key.epoch == e.epoch
            || key.revision != e.revision
            || key.scene != e.focus.source
            || key.root != e.root
            || !e.gesture_contains(e.epoch)
            || self.last_tick != e.focus.time
        {
            return Ok(());
        }
        key.epoch = e.epoch;
        if key.lens.is_some() {
            key.lens = Some(e.focus.inspect);
            key.selected.clone_from(&e.focus.selected);
        }
        self.request(e, key, e.focus.time, e.focus.time, 0)
    }

    fn request(&mut self, e: &Editor, key: Signature, missing: i32, last: i32, storage: u64) -> Result<()> {
        let request = Request {
            key: key.clone(),
            project: e.shown_project().clone(),
            tick: missing,
            last,
            disk: storage,
            playing: e.focus.playing,
        };
        match self.wake.try_send(request) {
            Ok(()) => (),
            Err(TrySendError::Full(r)) => {
                let _ = self.replace.try_recv();
                let _ = self.wake.try_send(r);
            }
            Err(TrySendError::Disconnected(_)) => anyhow::bail!("GPU preview thread unavailable"),
        }
        self.inflight = Some(Target {
            key,
            tick: missing,
            last,
        });
        Ok(())
    }
}
