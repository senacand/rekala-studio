// SPDX-License-Identifier: MPL-2.0
//! Tile decoding samples twice a second. Dropping the other frames before
//! scaling them avoids resampling 60 full-size frames for two thumbnails.
//! A short window also lets reverse clips reuse the same decoder.
use super::*;
use std::collections::VecDeque;
const WIDTH: u32 = 180;
const HEIGHT: u32 = 102;
const PERIOD: i32 = 30;
const WINDOW: i32 = 16;
struct Flow {
    pipe: media::DecoderPipe,
    path: PathBuf,
    next: i32,
    last: i32,
}
impl Flow {
    fn open(path: &Path, sample: i32) -> Result<Self> {
        let start = sample / WINDOW * WINDOW;
        let end = start + WINDOW;
        let filter = format!(
            "fps=60:round=near,select=not(mod(n\\,{PERIOD})),scale={WIDTH}:{HEIGHT}:flags=fast_bilinear:force_original_aspect_ratio=increase,crop={WIDTH}:{HEIGHT}"
        );
        let mut command = media::file_decoder()?;
        command
            .args(["-threads", "3", "-ss", &format!("{:.3}", start as f64 / 2.)])
            .arg("-i")
            .arg(path)
            .args([
                "-an",
                "-sn",
                "-dn",
                "-vf",
                &filter,
                "-threads",
                "1",
                "-frames:v",
                &WINDOW.to_string(),
                "-fps_mode",
                "passthrough",
                "-pix_fmt",
                "rgba",
                "-f",
                "rawvideo",
                "pipe:1",
            ]);
        Ok(Self {
            pipe: media::DecoderPipe::open(&mut command).context("Could not open the filmstrip")?,
            path: path.to_path_buf(),
            next: start,
            last: end,
        })
    }
    fn next_image(&mut self) -> Result<RgbaImage> {
        let mut result = vec![0; (WIDTH * HEIGHT * 4) as usize];
        self.pipe.read_exact(&mut result)?;
        self.next += 1;
        RgbaImage::from_raw(WIDTH, HEIGHT, result).context("Invalid filmstrip frame")
    }
}
#[derive(Default)]
pub(super) struct Filmstrip {
    live: Option<Flow>,
    recent: VecDeque<(PathBuf, i32, RgbaImage)>,
}
impl Filmstrip {
    pub fn idle(&mut self) {
        self.live = None;
    }
    pub fn tile(&mut self, path: &Path, t: i32) -> Result<RgbaImage> {
        let sample = t.max(0) / PERIOD;
        if let Some((_, _, img)) = self
            .recent
            .iter()
            .rev()
            .find(|(k, i, _)| k == path && *i == sample)
        {
            return Ok(img.clone());
        }
        if self
            .live
            .as_ref()
            .is_none_or(|s| s.path != path || !(s.next..s.last).contains(&sample))
        {
            self.idle();
            self.live = Some(Flow::open(path, sample)?);
        }
        let mut live = self.live.take().context("No active filmstrip")?;
        while live.next <= sample {
            let tick = live.next;
            let img = live.next_image()?;
            if self.recent.len() >= 80 {
                self.recent.pop_front();
            }
            if tick == sample {
                self.recent.push_back((path.to_owned(), tick, img.clone()));
                if live.next < live.last {
                    self.live = Some(live)
                }
                return Ok(img);
            }
            self.recent.push_back((path.to_owned(), tick, img));
        }
        bail!("The source has no frame at this time")
    }
}
