// SPDX-License-Identifier: MPL-2.0
//! Asset waveforms are independent of the edit. A Scene's waveform is a
//! mix of its children and follows its revision. Both have a memory budget.
use super::*;
use std::sync::atomic::AtomicU64;

#[derive(Hash, PartialEq, Eq, Clone)]
enum Key {
    File(String, usize),
    Scene(String, u64),
}
enum Work {
    File(PathBuf, usize),
    Scene(Arc<Project>, PathBuf, String, u64),
}
impl Work {
    fn render(self, current: &AtomicU64) -> Result<Vec<f32>> {
        match self {
            Work::File(file, index) => audio::peaks(&file, index),
            Work::Scene(project, root, id, epoch) => {
                let scene = project.source(&id).context("Scene unavailable")?;
                if !project.audible_source(&id, 0) {
                    return Ok(vec![]);
                }
                let mut out = Vec::new();
                let mut mixer = Mixer::default();
                for t in (0..scene.ticks).step_by(90) {
                    ensure!(current.load(Ordering::Relaxed) == epoch, "The clip changed");
                    let block = mixer.mix(&Sound::new(&project, &root, &id, t, 90.min(scene.ticks - t)))?;
                    out.extend(
                        block
                            .as_chunks::<{ audio::TICK / audio::WAVE_PARTS }>()
                            .0
                            .iter()
                            .map(|v| {
                                v.iter()
                                    .fold(0f32, |p, s| p.max(s[0].abs()).max(s[1].abs()))
                                    .min(1.)
                            }),
                    );
                }
                Ok(out)
            }
        }
    }
}
type Response = (u64, Key, strip::Index);
struct Bands {
    generation: u64,
    last: u64,
    data: strip::Index,
}
pub(super) struct Waves {
    file: Sender<(u64, Key, Work)>,
    scenes: Sender<(u64, Key, Work)>,
    ready: Receiver<Response>,
    cache: HashMap<Key, Bands>,
    pending: HashSet<Key>,
    clock: u64,
    generation: u64,
    epoch: Arc<AtomicU64>,
    scene: u64,
    serial: u64,
    capacity: usize,
}
impl Waves {
    pub fn new(ctx: &egui::Context) -> Result<Self> {
        let (output, ready) = bounded::<Response>(20);
        let epoch = Arc::new(AtomicU64::new(0));
        let spawn = |name: &str| -> Result<Sender<(u64, Key, Work)>> {
            let (send, receive) = bounded::<(u64, Key, Work)>(18);
            let ctx = ctx.clone();
            let out = output.clone();
            let serial = epoch.clone();
            std::thread::Builder::new().name(name.to_owned()).spawn(move || {
                while let Ok((ticket, key, job)) = receive.recv() {
                    let peaks =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.render(&serial)))
                            .ok()
                            .and_then(Result::ok)
                            .unwrap_or_default();
                    if out.send((ticket, key, peaks.into())).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })?;
            Ok(send)
        };
        Ok(Self {
            file: spawn("Clip waveform")?,
            scenes: spawn("Scene waveform")?,
            ready,
            cache: Default::default(),
            pending: Default::default(),
            clock: 0,
            generation: 0,
            epoch,
            scene: 0,
            serial: 0,
            capacity: 0,
        })
    }
    pub fn clear(&mut self) {
        self.serial = self.serial.wrapping_add(1);
        self.pending.clear();
        self.cache.clear();
        self.capacity = 0;
        self.epoch.fetch_add(1, Ordering::Relaxed);
        self.scene = 0;
    }
    pub fn collect(&mut self, e: &Editor) {
        self.clock = self.clock.wrapping_add(1);
        if e.epoch != self.scene {
            self.scene = e.epoch;
            self.epoch.store(e.epoch, Ordering::Relaxed);
        }
        for (ticket, key, data) in self.ready.try_iter() {
            if ticket != self.serial {
                continue;
            }
            self.pending.remove(&key);
            if matches!(&key,Key::Scene(_,n) if *n!=self.scene) {
                continue;
            }
            let incoming = data.bytes();
            while self.capacity + incoming > 64 * 1024 * 1024 || self.cache.len() > 512 {
                let Some(old) = self
                    .cache
                    .iter()
                    .min_by_key(|(_, v)| v.last)
                    .map(|(id, _)| id.clone())
                else {
                    break;
                };
                if let Some(old) = self.cache.remove(&old) {
                    self.capacity = self.capacity.saturating_sub(old.data.bytes());
                }
            }
            self.capacity += incoming;
            self.generation = self.generation.wrapping_add(1);
            self.cache.insert(
                key,
                Bands {
                    data,
                    last: self.clock,
                    generation: self.generation,
                },
            );
        }
    }
    pub fn get(&mut self, e: &Editor, l: &Layer) -> Option<(u64, &strip::Index)> {
        let key = if !l.asset.is_empty() {
            Key::File(l.asset.clone(), audio::stream(l))
        } else if !l.source.is_empty() {
            Key::Scene(l.source.clone(), e.epoch)
        } else {
            return None;
        };
        if !self.cache.contains_key(&key) && !self.pending.contains(&key) {
            let (send, request) = match &key {
                Key::File(id, index) => {
                    let a = e.project.asset(id)?;
                    (
                        &self.file,
                        Work::File(e.project.asset_file(&e.root, a).ok()?, *index),
                    )
                }
                Key::Scene(id, serial) => {
                    if e.in_gesture() {
                        return None;
                    }
                    (
                        &self.scenes,
                        Work::Scene(e.project.clone(), e.root.clone(), id.clone(), *serial),
                    )
                }
            };
            if send.try_send((self.serial, key.clone(), request)).is_ok() {
                self.pending.insert(key.clone());
            }
        }
        let entry = self.cache.get_mut(&key)?;
        entry.last = self.clock;
        Some((entry.generation, &entry.data))
    }
}
