// SPDX-License-Identifier: MPL-2.0
//! Lossless, session-only spill for a long manual preview. The file is anonymous
//! and is released on invalidation or close. Worker-side I/O never blocks egui.
use super::{Gpu, Rendered, Signature};
use anyhow::{Result, ensure};
use rekala_studio::render::CanvasItem;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
};

const FRAME_LIMIT: u64 = 48_000;

pub(super) fn capacity(gib: u32, frame_bytes: u64) -> Option<i32> {
    let frames = (u64::from(gib) << 30).checked_div(frame_bytes)?;
    Some(frames.min(FRAME_LIMIT) as i32)
}
struct Entry {
    offset: u64,
    triangles: u64,
    items: Vec<CanvasItem>,
    warnings: Vec<String>,
}
pub(super) struct Spool {
    key: Signature,
    file: File,
    offset: u64,
    entries: BTreeMap<i32, Entry>,
}
impl Spool {
    pub fn matches(&self, key: &Signature) -> bool {
        &self.key == key
    }
    pub fn new(key: Signature) -> Result<Self> {
        Ok(Self {
            key,
            file: tempfile::tempfile()?,
            offset: 0,
            entries: Default::default(),
        })
    }
    pub fn store(&mut self, gpu: &Gpu, tick: i32, frame: &Rendered, budget: u64) -> Result<()> {
        if self.entries.contains_key(&tick) {
            return Ok(());
        }
        let len = self.key.bytes();
        ensure!(
            self.offset + len <= budget && (self.entries.len() as u64) < FRAME_LIMIT,
            "The preview cache is full"
        );
        let image = gpu.pixels(&frame.texture)?;
        ensure!(image.len() as u64 == len, "Unexpected preview size");
        self.file.seek(SeekFrom::Start(self.offset))?;
        self.file.write_all(image.as_raw())?;
        self.entries.insert(
            tick,
            Entry {
                offset: self.offset,
                triangles: frame.triangles,
                items: frame.items.clone(),
                warnings: frame.warnings.clone(),
            },
        );
        self.offset += len;
        Ok(())
    }
    pub fn read(&mut self, gpu: &Gpu, tick: i32) -> Result<Option<Rendered>> {
        let Some(entry) = self.entries.get(&tick) else {
            return Ok(None);
        };
        self.file.seek(SeekFrom::Start(entry.offset))?;
        let mut pixels = vec![0; usize::try_from(self.key.bytes())?];
        self.file.read_exact(&mut pixels)?;
        let [w, h] = self.key.size;
        let tex = gpu.target(w, h);
        gpu.queue.write_texture(
            tex.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            tex.size(),
        );
        Ok(Some(Rendered {
            sheet: None,
            texture: tex,
            triangles: entry.triangles,
            picks: vec![],
            items: entry.items.clone(),
            warnings: entry.warnings.clone(),
        }))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn preview_capacity_never_overstates_worker_limit() {
        assert_eq!(super::capacity(4, 0), None);
        assert_eq!(super::capacity(16, 1), Some(48_000));
        assert_eq!(super::capacity(1, 1 << 24), Some(64));
        assert_eq!(super::capacity(0, 1), Some(0));
    }
}
