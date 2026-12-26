// SPDX-License-Identifier: MPL-2.0
//! Cube interchange stores red first, then green and blue. Preserve extended
//! values until interpolation so domain-adjusted tables don't lose precision.
use anyhow::{Result, bail, ensure};
use std::path::Path;
pub struct Table {
    pub dims: u32,
    pub size: u32,
    pub low: [f32; 3],
    pub high: [f32; 3],
    pub colors: Vec<[f32; 4]>,
}
fn num(s: &str) -> Result<f32> {
    let v = s.parse::<f32>()?;
    ensure!(v.is_finite() && v.abs() < 1e16, "Invalid value in color table");
    Ok(v)
}
impl Table {
    pub fn read(file: &Path) -> Result<Self> {
        ensure!(
            file.metadata()?.len() <= 32 * 1024 * 1024,
            "Color table exceeds 32 MiB"
        );
        Self::parse(&std::fs::read_to_string(file)?)
    }
    pub fn parse(text: &str) -> Result<Self> {
        let mut t = Self {
            size: 0,
            dims: 0,
            low: [0.; 3],
            high: [1.; 3],
            colors: vec![],
        };
        let mut count = 0;
        for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let v = line
                .split('#')
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .collect::<Vec<_>>();
            match v.as_slice() {
                [] | ["TITLE", ..] => (),
                [kind @ ("LUT_1D_SIZE" | "LUT_3D_SIZE"), value] => {
                    ensure!(t.size == 0, "Use one LUT per file");
                    t.dims = if *kind == "LUT_1D_SIZE" { 1 } else { 3 };
                    t.size = value.parse()?;
                    ensure!(
                        (2..=if t.dims == 3 { 65 } else { 16384 }).contains(&t.size),
                        "Unsupported LUT size"
                    );
                    count = usize::try_from(t.size.pow(t.dims))?;
                }
                [field @ ("DOMAIN_MIN" | "DOMAIN_MAX"), x, y, z] => {
                    let val = [num(x)?, num(y)?, num(z)?];
                    if *field == "DOMAIN_MIN" {
                        t.low = val
                    } else {
                        t.high = val
                    }
                }
                ["LUT_1D_INPUT_RANGE" | "LUT_3D_INPUT_RANGE", x, y] => {
                    t.low = [num(x)?; 3];
                    t.high = [num(y)?; 3];
                }
                [x, y, z] => {
                    ensure!(t.colors.len() < count, "Extra colors on row {}", i + 1);
                    t.colors.push([num(x)?, num(y)?, num(z)?, 1.]);
                }
                _ => bail!("Invalid .cube row {}", i + 1),
            }
        }
        ensure!(
            count > 0 && t.colors.len() == count,
            "Expected {count} RGB values, found {}",
            t.colors.len()
        );
        ensure!(
            t.low.iter().zip(t.high).all(|(&a, b)| b > a),
            "Invalid LUT domain"
        );
        Ok(t)
    }
}
