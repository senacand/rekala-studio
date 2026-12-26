// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::{
    animation::Rate,
    captions,
    export::{Progress, Replacement, Spec},
};
mod form;
mod plan;
pub(super) use plan::Options;
fn file_name(p: &Project, s: &Source, image: bool) -> String {
    let title = if p.title.trim() == s.name.trim() {
        p.title.clone()
    } else {
        format!("{} - {}", p.title, s.name)
    };
    let leaf = slug(&title);
    let ext = if image { "png" } else { "mp4" };
    format!(
        "{}.{}",
        leaf.chars()
            .take(130)
            .collect::<String>()
            .trim_end_matches([' ', '.']),
        ext
    )
}
impl App {
    pub(super) fn export_dialog(&mut self, image: bool) -> Result<()> {
        let options = Options::new(&self.e, image, self.prefs.encoder.clone())?;
        self.dialogs.push(Dialog::Export(Box::new(options)));
        Ok(())
    }
    pub(super) fn begin_export(&mut self, o: &Options, replacement: Option<Replacement>) -> Result<()> {
        let spec = o.plan(&self.e, replacement)?;
        self.e.focus.playing = false;
        self.job.launch(
            self.e.project.clone(),
            self.e.root.clone(),
            self.preview.gpu(),
            spec,
        )?;
        self.user_export = self.job.status().id;
        Ok(())
    }
    pub(super) fn monitor_export(&mut self, ctx: &egui::Context) {
        let progress = self.job.status();
        if progress.id.is_empty() || self.user_export != progress.id {
            return;
        }
        if progress.running {
            let detail = format!(
                "{}   {}    ·   {}/{}",
                progress.phase, progress.encoder, progress.done, progress.total
            );
            if self.kit.task_status(
                ctx,
                egui::Id::unique("export status"),
                "Exporting",
                &detail,
                progress.done as f32 / progress.total.max(1) as f32,
                Button::new("cancel", "Cancel export"),
            ) {
                self.job.cancel()
            }
            ctx.request_repaint_after(Duration::from_millis(80));
        } else {
            self.user_export.clear();
            if progress.phase == "Complete" {
                self.dialogs.push(Dialog::Done(Box::new(progress)));
                let volume = self.e.volume * 0.24;
                if volume > 0. {
                    std::thread::spawn(move || {
                        use rodio::Source;
                        if let Ok((_stream, handle)) = rodio::OutputStream::try_default()
                            && let Ok(sink) = rodio::Sink::try_new(&handle)
                        {
                            for f in [659.25, 987.77] {
                                sink.append(
                                    rodio::source::SineWave::new(f)
                                        .amplify(volume)
                                        .take_duration(Duration::from_millis(115))
                                        .fade_in(Duration::from_millis(15)),
                                );
                            }
                            sink.sleep_until_end();
                        }
                    });
                }
            } else if progress.phase == "Failed" {
                self.notify(&progress.error, true)
            } else {
                self.notify("Export cancelled", false)
            }
        }
    }
    pub(super) fn import_captions(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Import subtitles")
            .add_filter("Captions and lyrics", &["srt", "vtt", "lrc"])
            .pick_file()
        else {
            return;
        };
        let result = self.add_captions(&path);
        self.finish(result);
    }
    pub(super) fn import_recipe(&mut self, path: &Path) -> Result<()> {
        self.e.import_composition(path, false)?;
        self.panels.library = true;
        self.browser.tab = Tab::Scenes;
        self.browser.query.clear();
        self.tracks.reset();
        self.ask_scripts();
        Ok(())
    }
}

pub(super) fn done_height(job: &Progress) -> f32 {
    if job.peak > 1. || !job.fallback.is_empty() {
        276.
    } else {
        244.
    }
}
pub(super) fn completed(ui: &mut Ui, kit: &Kit, job: &Progress, close: &mut bool) -> Result<()> {
    let height = done_height(job);
    let f = sheet::Form::new(ui, kit, vec2(574., height), "Export complete", Icon::Check, close);
    let leaf = job.file.file_name().unwrap_or_default().to_string_lossy();
    let folder = job.file.parent().unwrap_or(Path::new("."));
    let full = pretty_path(&job.file);
    f.text(0., 73., 526., &leaf, 16., f.c.ink);
    f.text(0., 100., 526., &pretty_path(folder), 13., f.c.secondary);
    region(ui, f.at(0., 73., 526., 53.), "result path", Sense::hover()).on_hover_text(full);
    let mut detail = format!("{} × {}", job.width, job.height);
    if job
        .file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        detail.push_str("    ·    PNG");
    } else {
        let fps = format!("{:.3}", job.fps);
        detail += &format!(
            "    ·    {} fps    ·    {}",
            fps.trim_end_matches('0').trim_end_matches('.'),
            job.encoder
        );
        if job.stem_count > 0 {
            detail += &format!(
                "    ·    {} audio stem{}",
                job.stem_count,
                if job.stem_count == 1 { "" } else { "s" }
            );
        }
    }
    f.text(0., 129., 526., &detail, 13., f.c.secondary);
    if height > 244. {
        let warning = if job.peak > 1. {
            format!(
                "Audio peaks at {:+.2} dBFS. Check the mix for clipping.",
                20. * job.peak.log10()
            )
        } else {
            job.fallback.clone()
        };
        f.text(0., 157., 526., &warning, 13., f.c.amber);
        region(ui, f.at(0., 157., 526., 27.), "export issue", Sense::hover()).on_hover_text(warning);
    }
    f.rule(height - 69.);
    if kit
        .button(
            ui,
            f.at(250., height - 52., 177., 34.),
            Button::new(
                "show-file",
                if cfg!(windows) {
                    "Show in Explorer"
                } else {
                    "Show in folder"
                },
            )
            .icon(Icon::Open)
            .hint("Select the exported file"),
        )
        .clicked()
    {
        ensure!(job.file.is_file(), "The exported file was moved or removed.");
        actions::open_folder(folder, Some(&job.file))?;
        *close = true;
    }
    if kit
        .button(
            ui,
            f.at(436., height - 52., 90., 34.),
            Button::new("done", "Done").primary().large(),
        )
        .clicked()
    {
        *close = true;
    }
    Ok(())
}

pub(super) struct Subtitles {
    kind: &'static str,
    nested: bool,
    range: bool,
}
impl Default for Subtitles {
    fn default() -> Self {
        Self {
            kind: "srt",
            nested: true,
            range: false,
        }
    }
}
impl Subtitles {
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, e: &Editor, close: &mut bool) -> bool {
        let f = sheet::Form::new(ui, kit, vec2(576., 332.), "Export captions", Icon::Type, close);
        let c = f.c;
        f.tag(71., "Scene");
        if let Some(sc) = e.active() {
            f.text(115., 71., 413., &sc.name, 14., c.secondary);
        }
        f.tag(115., "Format");
        f.kit.segmented(
            ui,
            f.at(115., 111., 413., 34.),
            "captions-format",
            &[
                ("srt", "SubRip · SRT"),
                ("vtt", "WebVTT"),
                ("lrc", "Lyrics · LRC"),
            ],
            &mut self.kind,
        );
        f.kit.checkbox(
            ui,
            f.at(0., 159., 528., 30.),
            "nested",
            "Include captions in nested Scenes",
            &mut self.nested,
        );
        if let Some([a, b]) = e.focus.range {
            let offset = rekala_studio::scope::Scope::current(e).map_or(0, |q| q.origin);
            let (a, b) = (a.saturating_add(offset), b.saturating_add(offset));
            f.kit.checkbox(
                ui,
                f.at(0., 191., 528., 30.),
                "range",
                &format!("Start at zero for the range {} – {}", timecode(a), timecode(b)),
                &mut self.range,
            );
        }
        f.text(
            0.,
            225.,
            528.,
            "Only text marked as a caption will appear in the file.",
            13.,
            c.secondary,
        );
        f.footer(ui, "", c.secondary, "Save as…", close)
    }
    pub(super) fn save(&self, e: &mut Editor) -> Result<bool> {
        let sc = e.scene()?;
        let scope = rekala_studio::scope::Scope::current(e)?;
        let all = [scope.local(scope.first), scope.local(scope.last)];
        let [a, b] = if self.range {
            e.focus.range.unwrap_or(all)
        } else {
            all
        };
        let (a, b) = (a.max(all[0]), b.min(all[1]));
        ensure!(a <= b, "Mark a range inside this Scene placement");
        let cues = captions::visible(&e.project, sc, a, b, self.nested)?;
        let text = captions::encode(&cues, self.kind)?;
        let name = PathBuf::from(file_name(&e.project, sc, false)).with_extension(self.kind);
        let Some(path) = rfd::FileDialog::new()
            .set_title("Save captions")
            .set_directory(&e.root)
            .add_filter("Subtitles", &[self.kind])
            .set_file_name(name.to_string_lossy())
            .save_file()
        else {
            return Ok(false);
        };
        ensure!(
            path.extension()
                .is_some_and(|x| x.eq_ignore_ascii_case(self.kind)),
            "Choose a .{} file",
            self.kind
        );
        atomic_write(&path, text.as_bytes())?;
        e.note = format!(
            "Exported {} captions  ·  {}",
            cues.len(),
            rekala_studio::project_io::display_path(&path)
        );
        Ok(true)
    }
}
