// SPDX-License-Identifier: MPL-2.0
//! Desktop composition root. App owns the editor and its adapters. Each
//! panel owns its transient state. See shell.rs for the order of one frame.
mod actions;
mod command;
use command::{Action, AssetAction, NoteAction};
mod benchmark;
mod capture;
mod clips;
mod connect;
mod dialogs;
mod easing;
#[cfg(debug_assertions)]
mod exercise;
mod graph;
mod inspector;
mod keyboard;
mod kit;
mod library;
mod menus;
mod output;
mod panels;
mod preferences;
mod shell;
use panels::Layout;
use preferences::Prefs;
mod overview;
mod packaging;
mod posing;
mod preview;
mod properties;
mod recover_ui;
mod resources;
mod scripts;
mod shaders;
mod sheet;
mod sound;
mod stack;
mod startup;
pub use startup::{Launch, start};
mod subtitles;
mod tiles;
mod timeline;
mod timing;
#[cfg(windows)]
mod updates;
mod viewer;
mod watch;
#[cfg(debug_assertions)]
pub(crate) fn probe_audio(project: &Path, log: &Path, start: i32) -> Result<()> {
    sound::test_device(project, log, start)
}
mod tracking;
mod transport;

use anyhow::{Context, Result, bail, ensure};
use dialogs::*;
use eframe::egui;
use egui::{
    Align2, CursorIcon, Key, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};
use kit::*;
use menus::*;
use rekala_studio::{
    animation::{self, parse_duration, timecode},
    construct::*,
    editor::*,
    geometry::Lens,
    media,
    model::*,
    project_io::atomic_write,
    timeline::{Cut, Edge, KeyRef, TimingEdit},
    viewport::inspector::InspectorPage,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use rekala_studio::viewport::LibraryTab as Tab;
use rekala_studio::viewport::{
    self, CacheAction, CacheBudget, PropertyView, TrackFilter, TrackView, Transform,
};
pub struct App {
    #[cfg(debug_assertions)]
    exercise: Option<exercise::Exercise>,
    #[cfg(debug_assertions)]
    inject_error: bool,
    incident: Option<recover_ui::Incident>,
    last_error: Option<String>,
    recovery: rekala_studio::recovery::Recovery,
    watcher: watch::Watch,
    e: Editor,
    kit: Kit,
    tiles: tiles::Tiles,
    preview: preview::Preview,
    shot: Option<preview::Preview>,
    prefs: Prefs,
    #[cfg(windows)]
    updates: updates::Updates,
    shaders: shaders::Preparation,
    connection: connect::Connection,
    sound: sound::Soundtrack,
    job: rekala_studio::export::Job,
    user_export: String,
    panels: panels::State,
    menu: Option<Menu>,
    menu_press: Option<egui::Id>,
    dialogs: Vec<Dialog>,
    alert: Option<(String, bool, Instant)>,
    quit: bool,
    transport: transport::Clock,
    ui_start: Instant,
    tracking: tracking::Tracking,
    fields: inspector::Fields,
    tracks: timeline::Tracks,
    browser: library::Browser,
    canvas: viewer::Canvas,
    perf: benchmark::Benchmark,
    frame_costs: std::collections::VecDeque<f32>,
    launch: Launch,
    capture: Option<Arc<AtomicBool>>,
    isolated: bool,
}
impl App {
    fn finish(&mut self, result: Result<()>) {
        if let Err(error) = result {
            self.notify(&format!("{error:#}"), true)
        }
    }
    fn notify(&mut self, msg: &str, error: bool) {
        self.alert = Some((msg.into(), error, Instant::now()));
    }
    fn action(&mut self, a: Action) {
        self.menu = None;
        let result = self.dispatch(a);
        self.finish(result);
    }
}
impl eframe::App for App {
    #[cfg(debug_assertions)]
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        if let Some(ex) = &mut self.exercise {
            ex.raw(input);
        }
    }
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        panels::fit_workspace(ui.ctx());
        let start = Instant::now();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.guarded_ui(ui));
        if self.frame_costs.len() >= 120 {
            self.frame_costs.pop_front();
        }
        self.frame_costs.push_back(start.elapsed().as_secs_f32() * 1000.);
        #[cfg(debug_assertions)]
        if let Some(mut ex) = self.exercise.take() {
            ex.drive(self, ui.ctx());
            self.exercise = Some(ex);
        }
    }
    fn on_exit(&mut self) {
        self.preview.reset();
        if let Some(shot) = self.shot.as_mut() {
            shot.reset();
        }

        if !self.isolated
            && let Err(err) = self.prefs.persist(&self.e, &self.tracks, &self.preview)
        {
            eprintln!("Could not save preferences: {err}")
        }
    }
}
