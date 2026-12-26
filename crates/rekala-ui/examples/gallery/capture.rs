// SPDX-License-Identifier: MPL-2.0
//! Optional gallery snapshots for theme and layout review. Never replaces a file.
use anyhow::{Context as _, Result, ensure};
use image::ImageEncoder as _;
use std::{
    fs::File,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Options {
    pub narrow: bool,
    pub light: bool,
    pub picker: bool,
    pub settings: bool,
    pub capture: Option<Screenshot>,
}

impl Options {
    pub fn parse() -> Result<Self> {
        let mut opts = Self::default();
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--narrow") => opts.narrow = true,
                Some("--light") => opts.light = true,
                Some("--picker") => opts.picker = true,
                Some("--settings") => opts.settings = true,
                Some("--capture") => {
                    let path = PathBuf::from(args.next().context("--capture needs an output PNG path")?);
                    ensure!(
                        path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")),
                        "Expected a PNG"
                    );
                    ensure!(!path.try_exists()?, "Output already exists");
                    opts.capture = Some(Screenshot { path, wait: None });
                }
                _ => anyhow::bail!("Options: --light --narrow --picker --settings --capture output.png"),
            }
        }
        ensure!(!(opts.settings && opts.picker), "Choose one popup");
        Ok(opts)
    }
}
pub struct Screenshot {
    pub path: PathBuf,
    wait: Option<(Instant, Receiver<Result<()>>)>,
}
impl Screenshot {
    /// A result consumes the request. Some backends paint once more before
    /// closing, so the caller drops the receiver before requesting close.
    pub fn poll(&mut self, ctx: &egui::Context) -> Option<Result<()>> {
        ctx.request_repaint_after(Duration::from_millis(32));
        if ctx.cumulative_frame_nr() < 6 {
            return None;
        }
        if let Some((started, channel)) = &self.wait {
            return match channel.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(anyhow::anyhow!("Capture closed without a screenshot")))
                }
                Err(mpsc::TryRecvError::Empty) if started.elapsed() >= Duration::from_secs(15) => {
                    Some(Err(anyhow::anyhow!("Timed out waiting for a screenshot")))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
        }
        let (sender, receiver) = mpsc::channel();
        self.wait = Some((Instant::now(), receiver));
        let path = self.path.clone();
        ctx.request_screenshot(move |img| {
            let _ = sender.send(save(path, &img));
        });
        None
    }
}

fn save(path: PathBuf, img: &egui::ColorImage) -> Result<()> {
    let file = File::create_new(path)?;
    let px = img
        .pixels
        .iter()
        .flat_map(|c| c.to_srgba_unmultiplied())
        .collect::<Vec<_>>();
    image::codecs::png::PngEncoder::new(file).write_image(
        &px,
        img.width().try_into()?,
        img.height().try_into()?,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}
