// SPDX-License-Identifier: MPL-2.0
//! Seekable video with bounded decoded history. Keep pipes hot across nearby requests.
//! Forward reads fill the gaps, so reverse playback and adjacent seeks reuse RGBA
//! samples even when changing effects has invalidated the composed GPU frames.
use super::*;
use std::collections::{BTreeSet, VecDeque};

fn accelerator(adapter: &str) -> Option<&'static str> {
    if adapter.to_ascii_lowercase().contains("nvidia") {
        Some("cuda")
    } else if cfg!(windows) {
        Some("d3d11va")
    } else if cfg!(target_os = "macos") {
        Some("videotoolbox")
    } else if cfg!(target_os = "linux") && Path::new("/dev/dri/renderD128").exists() {
        Some("vaapi")
    } else {
        None
    }
}

// Keep alpha and unusual pixel formats on the CPU. FFmpeg hands back RGBA
// in host memory for wgpu upload even when it decodes the source on the GPU.
fn hw_candidate(asset: &Value) -> bool {
    matches!(
        s(asset, "videoCodec"),
        "h264" | "hevc" | "av1" | "vp9" | "mpeg2video"
    ) && !asset["hasAlpha"].as_bool().unwrap_or(false)
        && matches!(
            s(asset, "pixelFormat"),
            "" | "nv12" | "p010le" | "yuv420p" | "yuvj420p" | "yuv420p10le"
        )
        && int(asset, "width", 0).max(int(asset, "height", 0)) >= 960
}

struct Stream {
    hardware: bool,
    pipe: DecoderPipe,
    next: i32,
    width: u32,
    height: u32,
    buf: Vec<u8>,
    last: u64,
}
impl Stream {
    fn start(path: &Path, frame: i32, [width, height]: [u32; 2], accelerator: Option<&str>) -> Result<Self> {
        // Seeking to an in-between PTS discards the frame still on screen.
        // Start a little earlier, resample to the editor clock and trim by tick.
        let seek = (frame / 60 - 1).max(0);
        let trim = frame - seek * 60;
        let mut command = file_decoder()?;
        command.args(["-filter_threads", "2"]);
        if let Some(backend) = accelerator {
            command.args(["-hwaccel", backend, "-threads", "2"]);
        } else {
            command.args(["-threads", "5"]);
        }
        if seek > 0 {
            command.args(["-ss", &seek.to_string()]);
        }
        command.arg("-i").arg(path)
            .args(["-an","-sn","-dn","-vf",&format!("fps=60:round=near,trim=start_frame={trim},setpts=PTS-STARTPTS,scale={width}:{height}:flags=bicubic"),"-threads","2","-fps_mode","passthrough","-pix_fmt","rgba","-f","rawvideo","pipe:1"]);
        Ok(Self {
            hardware: accelerator.is_some(),
            pipe: DecoderPipe::open(&mut command)?,
            width,
            height,
            next: frame,
            buf: vec![0; width as usize * height as usize * 4],
            last: 0,
        })
    }
    fn read(&mut self, frame: i32) -> Result<&[u8]> {
        while self.next <= frame {
            self.pipe
                .read_exact(&mut self.buf)
                .with_context(|| format!("No video image at frame {frame}"))?;
            self.next += 1;
        }
        Ok(&self.buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_and_unusual_formats_stay_software() {
        let mut source = json!({"videoCodec":"hevc","width":1920,"height":1080,"pixelFormat":"p010le"});
        assert!(hw_candidate(&source));
        source["hasAlpha"] = json!(true);
        assert!(!hw_candidate(&source));
        source["hasAlpha"] = json!(false);
        source["pixelFormat"] = json!("yuv444p");
        assert!(!hw_candidate(&source));
        source["videoCodec"] = json!("prores");
        source["pixelFormat"] = json!("yuv420p");
        assert!(!hw_candidate(&source));
    }
    #[test]
    #[ignore = "uses the distribution FFmpeg and FFprobe"]
    fn failing_device_retries_once_per_file_and_matches_software() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.mp4");
        let ok = ffmpeg()?
            .args([
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=960x540:rate=30000/1001",
                "-t",
                "4",
                "-c:v",
                "libx264",
                "-g",
                "48",
                "-preset",
                "ultrafast",
            ])
            .arg(&path)
            .status()?;
        ensure!(ok.success(), "Could not create test video");
        let asset = analyze(&path)?;
        assert!(hw_candidate(&asset));
        let mut d = Decoders {
            device: Some("unavailable-test-backend"),
            ..Default::default()
        };
        d.seekable();
        let dims = [288, 162];
        let mut reference = Decoders::default();
        let ref0 = reference.clip(&asset, &path, 0, dims)?.to_vec();
        assert_eq!(ref0, d.clip(&asset, &path, 0, dims)?);
        assert_eq!(d.stats.hw_fallbacks, 1);
        assert_eq!(d.stats.hw_opens, 1);
        assert_eq!(d.proxy_size(&path, 1, [192, 108]), dims);
        assert_eq!(d.proxy_size(&path, 1, [192, 192]), [192, 192]);
        let last = reference.clip(&asset, &path, 176, dims)?.to_vec();
        assert_ne!(ref0, last);
        assert_eq!(last, d.clip(&asset, &path, 176, dims)?);
        assert_eq!(ref0, d.clip(&asset, &path, 0, dims)?);
        assert_eq!(d.stats.hw_opens, 1);
        assert_eq!(d.stats.hits, 1);
        d.configure_hardware(None);
        assert_eq!(d.stats.bytes, 0);
        assert!(d.live.is_empty());
        assert_eq!(last, d.clip(&asset, &path, 176, dims)?);
        assert_eq!(d.stats.hw_opens, 1);
        Ok(())
    }
}

const MIB: usize = 1024 * 1024;
#[derive(Clone, Copy, Debug, Default)]
pub struct DecodeStats {
    pub hits: u64,
    pub misses: u64,
    pub opens: u64,
    pub decodes: u64,
    pub hw_opens: u64,
    pub hw_fallbacks: u64,
    pub hw_frames: u64,
    pub sw_frames: u64,
    pub last_decoder: Option<&'static str>,
    pub bytes: usize,
}
struct Proxy {
    tick: i32,
    path: Arc<PathBuf>,
    size: [u32; 2],
    pixels: Vec<u8>,
}
struct Active {
    path: Arc<PathBuf>,
    decoder: Stream,
}
#[derive(Default)]
pub struct Decoders {
    device: Option<&'static str>,
    unsupported: BTreeSet<PathBuf>,
    live: Vec<Active>,
    buffer: VecDeque<Proxy>,
    clock: u64,
    budget: usize,
    pub stats: DecodeStats,
}
impl Decoders {
    pub(crate) fn release_readers(&mut self) {
        self.live.clear();
    }
    pub fn clear(&mut self) {
        self.release_readers();
        self.buffer.clear();
        self.unsupported.clear();
        self.stats.bytes = 0;
    }
    pub fn seekable(&mut self) {
        self.budget = 192 * MIB;
    }
    pub fn configure_hardware(&mut self, adapter: Option<&str>) {
        let next = adapter.and_then(accelerator);
        if self.device != next {
            self.clear();
            self.device = next;
        }
    }
    // Preserve the decoder when the automatic preview temporarily drops to
    // a smaller resolution. The video can be sampled at its current size.
    pub fn proxy_size(&self, path: &Path, frame: i32, dims: [u32; 2]) -> [u32; 2] {
        if self.budget == 0 {
            return dims;
        }
        self.live
            .iter()
            .rev()
            .find_map(|a| {
                let d = &a.decoder;
                let size = [d.width, d.height];
                (a.path.as_path() == path
                    && (d.next - 3..=d.next + 72).contains(&frame)
                    && size.iter().zip(dims).all(|(&a, b)| a >= b && a * 3 <= b * 5)
                    && size[0]
                        .saturating_mul(dims[1])
                        .abs_diff(size[1].saturating_mul(dims[0]))
                        <= d.width.max(d.height) * 2)
                    .then_some(size)
            })
            .unwrap_or(dims)
    }
    fn remember(&mut self, index: usize) -> Result<()> {
        let Active { path, decoder } = self.live.get_mut(index).context("Decoder was closed")?;
        let tick = decoder.next - 1;
        let size = [decoder.width, decoder.height];
        if self
            .buffer
            .iter()
            .rev()
            .any(|f| f.tick == tick && f.size == size && f.path == *path)
        {
            return Ok(());
        }
        let len = decoder.buf.len();
        if len > self.budget {
            return Ok(());
        }
        let mut recycle = None;
        while self.stats.bytes.saturating_add(len) > self.budget || self.buffer.len() >= 900 {
            let Some(f) = self.buffer.pop_front() else { break };
            self.stats.bytes = self.stats.bytes.saturating_sub(f.pixels.len());
            if f.pixels.len() == len {
                recycle = Some(f.pixels);
            }
        }
        let pixels = std::mem::replace(&mut decoder.buf, recycle.unwrap_or_else(|| vec![0; len]));
        self.buffer.push_back(Proxy {
            tick,
            path: path.clone(),
            size,
            pixels,
        });
        self.stats.bytes += len;
        Ok(())
    }
    pub fn sample(&mut self, _id: &str, path: &Path, frame: i32, dims: [u32; 2]) -> Result<&[u8]> {
        self.read_frame(path, frame, dims, None)
    }
    pub fn clip(&mut self, asset: &Value, path: &Path, frame: i32, dims: [u32; 2]) -> Result<&[u8]> {
        let backend = self
            .device
            .filter(|_| hw_candidate(asset) && !self.unsupported.contains(path));
        self.read_frame(path, frame, dims, backend)
    }
    fn read_frame(
        &mut self,
        path: &Path,
        frame: i32,
        dims: [u32; 2],
        backend: Option<&'static str>,
    ) -> Result<&[u8]> {
        ensure!(
            dims.iter().all(|n| (1..=8192).contains(n)) && (0..=MAX_TICKS).contains(&frame),
            "Invalid video sample"
        );
        self.clock = self.clock.wrapping_add(1);
        let bytes = dims[0] as usize * dims[1] as usize * 4;
        // Small preview images benefit from wider seek windows. Never predecode
        // dozens of 4K frames to reach a single scrub target.
        let keep = self.budget >= bytes;
        if keep
            && let Some(index) = self
                .buffer
                .iter()
                .rposition(|f| f.tick == frame && f.size == dims && f.path.as_path() == path)
        {
            self.stats.hits += 1;
            if let Some(f) = self.buffer.remove(index) {
                self.buffer.push_back(f);
            }
            return self
                .buffer
                .back()
                .map(|f| f.pixels.as_slice())
                .context("Sample expired");
        }
        if !keep
            && let Some(i) = self.live.iter().position(|a| {
                a.path.as_path() == path
                    && [a.decoder.width, a.decoder.height] == dims
                    && a.decoder.next == frame + 1
            })
        {
            self.stats.hits += 1;
            return self
                .live
                .get(i)
                .map(|a| a.decoder.buf.as_slice())
                .context("Decoder closed");
        }
        self.stats.misses += 1;
        #[cfg(debug_assertions)]
        let start_read = std::time::Instant::now();
        let span = if keep {
            ((56 * MIB / bytes).clamp(1, 60)) as i32
        } else {
            1
        };
        let index = match self.pull(path, frame, dims, backend, span, keep) {
            Ok(index) => index,
            Err(error) if backend.is_some() => {
                // A device or codec may not be available. Retry the requested
                // frame once in software and remember this file until reload.
                self.live
                    .retain(|a| a.path.as_path() != path || !a.decoder.hardware);
                self.stats.hw_fallbacks += 1;
                self.unsupported.insert(path.to_owned());
                self.pull(path, frame, dims, None, span, keep)
                    .with_context(|| format!("Video decode failed with the GPU ({error}) and CPU"))?
            }
            Err(error) => return Err(error),
        };
        #[cfg(debug_assertions)]
        if start_read.elapsed().as_millis() >= 25 && std::env::var_os("REKALA_STUDIO_VIDEO_TRACE").is_some() {
            eprintln!(
                "Video tick={frame} {}x{} {}ms opens={} hw={} fallback={}",
                dims[0],
                dims[1],
                start_read.elapsed().as_millis(),
                self.stats.opens,
                self.stats.hw_opens,
                self.stats.hw_fallbacks
            );
        }
        if keep {
            self.buffer
                .back()
                .filter(|f| f.tick == frame && f.path.as_path() == path && f.size == dims)
                .map(|f| f.pixels.as_slice())
                .context("Frame unavailable")
        } else {
            Ok(&self.live.get(index).context("Video unavailable")?.decoder.buf)
        }
    }
    fn pull(
        &mut self,
        path: &Path,
        frame: i32,
        dims: [u32; 2],
        backend: Option<&'static str>,
        span: i32,
        keep: bool,
    ) -> Result<usize> {
        let candidate = self
            .live
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let s = &a.decoder;
                [s.width, s.height] == dims
                    && a.path.as_path() == path
                    && s.hardware == backend.is_some()
                    && (s.next..=s.next + if keep { 72 } else { 8 }).contains(&frame)
            })
            .max_by_key(|(_, v)| v.decoder.next)
            .map(|(i, _)| i);
        let index = if let Some(i) = candidate {
            i
        } else {
            if self.live.len() >= 4
                && let Some((old, _)) = self.live.iter().enumerate().min_by_key(|(_, a)| a.decoder.last)
            {
                self.live.swap_remove(old);
            }
            let start = frame / span * span;
            let decoder = Stream::start(path, start, dims, backend)?;
            if decoder.hardware {
                self.stats.hw_opens += 1;
            }
            self.stats.opens += 1;
            self.stats.decodes += 1;
            let i = self.live.len();
            self.live.push(Active {
                path: Arc::new(path.to_owned()),
                decoder,
            });
            i
        };
        loop {
            let stream = &mut self.live.get_mut(index).context("Video unavailable")?.decoder;
            stream.last = self.clock;
            let tick = stream.next;
            if let Err(e) = stream.read(tick) {
                self.live.swap_remove(index);
                return Err(e);
            }
            if stream.hardware {
                self.stats.hw_frames += 1;
                self.stats.last_decoder = backend
            } else {
                self.stats.sw_frames += 1;
                self.stats.last_decoder = Some("software");
            }
            if keep {
                self.remember(index)?;
            }
            if tick >= frame {
                break;
            }
        }
        Ok(index)
    }
}
