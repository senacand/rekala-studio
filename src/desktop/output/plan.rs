// SPDX-License-Identifier: MPL-2.0
//! One export plan chooses the picture clock and the sound clock together.
//! Edits to these options are temporary until the user presses Export MP4.
use super::*;
use crate::desktop::sheet::{Choice, List, ratio};
use rekala_studio::{audio, export, scope::Scope};
#[derive(Clone)]
pub(super) enum Field {
    Scene(String),
    Size(u32),
    Rate(i32),
    Quality(u8),
    Encoder(&'static str),
}
#[derive(Clone)]
pub(in crate::desktop) struct Options {
    pub image: bool,
    pub file: PathBuf,
    pub(super) scope: Scope,
    pub(super) marked: Option<[i32; 2]>,
    pub(super) range: bool,
    pub(super) edge: u32,
    pub(super) rate: i32,
    pub(super) encoder: String,
    pub(super) quality: u8,
    pub(super) audio: bool,
    pub(super) stems: bool,
    pub(super) named: bool,
    pub(super) select: Option<List<Field>>,
    pub(super) solo: bool,
    pub(super) routes: usize,
    pub(super) sound_key: Option<(u64, String, i32, i32)>,
}
impl Options {
    pub(super) fn new(e: &Editor, image: bool, encoder: String) -> Result<Self> {
        let scene = e
            .active()
            .filter(|s| !s.is_set)
            .or_else(|| e.project.source("main"))
            .context("Add a Scene first")?;
        let file = e.root.join("exports").join(file_name(&e.project, scene, image));
        let scope = Scope::resolve(&e.project, &scene.id)?;
        let marked = scope.marked(e);
        Ok(Self {
            image,
            file,
            scope,
            range: marked.is_some(),
            marked,
            edge: 0,
            rate: e.project.rate,
            encoder,
            quality: 20,
            audio: true,
            stems: false,
            named: false,
            select: None,
            solo: false,
            routes: 0,
            sound_key: None,
        })
    }
    pub(super) fn size(&self, e: &Editor) -> Result<[u32; 2]> {
        let scene = e
            .project
            .source(&self.scope.source)
            .context("The Scene is no longer available.")?;
        export::dimensions(scene.dimensions(&e.project), self.edge)
    }
    pub(super) fn limits(&self, e: &Editor) -> [i32; 2] {
        if self.image {
            return [self
                .scope
                .origin
                .saturating_add(e.focus.time)
                .clamp(self.scope.first, self.scope.last); 2];
        }
        if self.range
            && let Some(bounds) = self.marked
        {
            return bounds;
        }
        [self.scope.first, self.scope.last]
    }
    pub(super) fn plan(&self, e: &Editor, replacement: Option<export::Replacement>) -> Result<Spec> {
        let target = Scope::resolve(&e.project, &self.scope.path)?;
        ensure!(
            target.source == self.scope.source
                && target.origin == self.scope.origin
                && target.first == self.scope.first
                && target.last == self.scope.last,
            "The placement changed. Reopen the export dialog."
        );
        let [first, last] = self.limits(e);
        Ok(Spec {
            scene: target.source.clone(),
            first: target.local(first),
            last: target.local(last),
            path: self.file.clone(),
            size: self.size(e)?,
            rate: self.rate,
            encoder: self.encoder.clone(),
            audio: !self.image && self.audio,
            stems: !self.image && self.audio && self.stems,
            audio_source: Some((target.clock, first)),
            image: self.image,
            replacement,
            quality: self.quality,
        })
    }
    pub(super) fn sound(&mut self, e: &Editor) -> Result<()> {
        let [first, last] = self.limits(e);
        let key = (e.epoch, self.scope.clock.clone(), first, last);
        if self.sound_key.as_ref() == Some(&key) {
            return Ok(());
        }
        let (routes, solo) = audio::routed_stems(&e.project, &self.scope.clock, Some((first, last + 1)))?;
        self.solo = solo;
        self.routes = routes.len();
        self.sound_key = Some(key);
        if self.routes == 0 {
            self.stems = false;
        }
        Ok(())
    }
    pub(super) fn change(&mut self, e: &Editor, field: Field) -> Result<()> {
        match field {
            Field::Size(edge) => self.edge = edge,
            Field::Rate(rate) => self.rate = rate,
            Field::Encoder(s) => self.encoder = s.into(),
            Field::Quality(v) => self.quality = v,
            Field::Scene(path) => {
                let target = Scope::resolve(&e.project, &path)?;
                let scene = e.project.source(&target.source).context("Missing Scene")?;
                if !self.named {
                    self.file.set_file_name(file_name(&e.project, scene, self.image));
                }
                self.marked = target.marked(e);
                self.range = self.marked.is_some();
                self.scope = target;
            }
        }
        Ok(())
    }
    pub(super) fn scenes(&mut self, e: &Editor) {
        let mut rows = vec![];
        if let Some(view) = Scope::in_context(e)
            && let Some(sc) = e.project.source(&view.source)
            && let Some(root) = e.project.source(&view.clock)
        {
            rows.push(Choice::new(
                &sc.name,
                format!("In edit   ·   {} audio", root.name),
                Icon::Clips,
                self.scope.path == view.path,
                Field::Scene(view.path),
            ));
        }
        for sc in e.project.sources.iter().filter(|s| !s.is_set) {
            let size = sc.dimensions(&e.project);
            let icon = if size[0] > size[1] {
                Icon::Landscape
            } else if size[0] < size[1] {
                Icon::Portrait
            } else {
                Icon::Square
            };
            rows.push(Choice::new(
                &sc.name,
                format!("{}   ·   {}   ·   Scene audio", ratio(size), timecode(sc.ticks)),
                icon,
                self.scope.path == sc.id,
                Field::Scene(sc.id.clone()),
            ));
        }
        self.select = Some(List::new("Choose scene", rows));
    }
    pub(super) fn sizes(&mut self, e: &Editor, sc: &Source) -> Result<()> {
        let mut rows = vec![];
        for edge in [0, 960, 1280, 1920, 2560, 3840] {
            let size = export::dimensions(sc.dimensions(&e.project), edge)?;
            let [w, h] = size;
            let title = if edge == 0 {
                "Match project".into()
            } else {
                format!("{}p", w.min(h))
            };
            rows.push(Choice::new(
                title,
                format!("{w} × {h}   ·   {}", ratio(size)),
                Icon::Fit,
                self.edge == edge,
                Field::Size(edge),
            ));
        }
        self.select = Some(List::new("Resolution", rows));
        Ok(())
    }
    pub(super) fn rates(&mut self, e: &Editor) {
        let rows = animation::RATES
            .into_iter()
            .map(|n| {
                let detail = if n == e.project.rate {
                    "Project rate".into()
                } else {
                    Rate::from_code(n)
                        .map(|q| format!("{}/{}", q.num, q.den))
                        .unwrap_or_default()
                };
                Choice::new(
                    format!("{} fps", display_rate(n)),
                    detail,
                    Icon::Clock,
                    self.rate == n,
                    Field::Rate(n),
                )
            })
            .collect();
        self.select = Some(List::new("Frame rate", rows));
    }
    pub(super) fn advanced(&mut self) {
        let mut rows = vec![];
        for (name, id) in [
            ("Automatic", "Auto"),
            ("CPU", "CPU"),
            ("NVIDIA", "NVIDIA"),
            ("AMD", "AMD"),
            ("Intel", "Intel"),
        ] {
            rows.push(Choice::new(
                name,
                "Encoder",
                Icon::Export,
                self.encoder == id,
                Field::Encoder(id),
            ));
        }
        for (name, n) in [("Compact", 26), ("High", 20), ("Very high", 16)] {
            rows.push(Choice::new(
                name,
                "Video quality",
                Icon::Fit,
                self.quality == n,
                Field::Quality(n),
            ));
        }
        self.select = Some(List::new("Encoding options", rows));
    }
    pub(in crate::desktop) fn height(&self) -> f32 {
        self.select
            .as_ref()
            .map_or(if self.image { 360. } else { 595. }, List::height)
    }
    pub(in crate::desktop) fn sub_menu(&self) -> bool {
        self.select.is_some()
    }
}
