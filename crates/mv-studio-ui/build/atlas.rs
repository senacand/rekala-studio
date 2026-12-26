// SPDX-License-Identifier: MPL-2.0
//! Developer-supplied PNGs become alpha masks in the existing atlases.
//! Original slots keep their exact hand-tuned pixels.
use super::grid::*;
use image::{GrayImage, imageops};
use std::{error::Error, fs, path::Path};

pub struct Sheets {
    pub large: Vec<u8>,
    pub native: Vec<u8>,
}
impl Sheets {
    pub fn new(path: &Path, originals: usize) -> Result<Self, Box<dyn Error>> {
        let large = fs::read(path.join("icons.alpha"))?;
        let native = fs::read(path.join("icons-native.alpha"))?;
        if large.len() != len(originals, LARGE) || native.len() != len(originals * SIZES.len(), SMALL) {
            return Err("Base icon sheets do not match assets/icons.txt".into());
        }
        Ok(Self { large, native })
    }

    pub fn add(&mut self, index: usize, path: &Path) -> Result<(), Box<dyn Error>> {
        let (w, h) = image::image_dimensions(path)?;
        if w != h || !(16..=1024).contains(&w) {
            return Err(format!("Expected a square 16–1024 px PNG at {}", path.display()).into());
        }
        let mask = image::open(path)?.into_rgba8();
        let mask = GrayImage::from_fn(w, h, |x, y| image::Luma([mask[(x, y)][3]]));
        if !mask.iter().any(|a| *a > 0) || !mask.iter().any(|a| *a < 255) {
            return Err(format!("Expected a visible glyph with transparency at {}", path.display()).into());
        }
        write_cell(&mut self.large, index, LARGE, 0, LARGE, &mask);
        for (n, &size) in SIZES.iter().enumerate() {
            write_cell(&mut self.native, index * SIZES.len() + n, SMALL, PAD, size, &mask);
        }
        Ok(())
    }
}

fn len(n: usize, tile: usize) -> usize {
    n.div_ceil(COLS) * COLS * tile * tile
}

fn write_cell(data: &mut Vec<u8>, index: usize, tile: usize, pad: usize, size: usize, mask: &GrayImage) {
    let pixels = imageops::resize(mask, size as u32, size as u32, imageops::FilterType::Lanczos3);
    let stride = COLS * tile;
    let x = index % COLS * tile + pad;
    let y = index / COLS * tile + pad;
    data.resize(len(index + 1, tile), 0);
    for (row, alpha) in pixels.chunks_exact(size).enumerate() {
        let start = (y + row) * stride + x;
        data[start..start + size].copy_from_slice(alpha);
    }
}
