// SPDX-License-Identifier: MPL-2.0
//! Worker-local font catalog and face cache. Keep the bytes and parsed indices
//! together. FontRef borrows the bytes for the duration of a single operation.
use super::{Key, bitmap::Bitmap};
use crate::model::resolve;
use anyhow::{Context, Result, ensure};
use fontdb::{Database, Family, Query, Style, Weight};
use harfrust::{GlyphBuffer, ShaperData, ShaperInstance, UnicodeBuffer};
use skrifa::{FontRef, MetadataProvider, charmap::MappingIndex, raw::TableProvider};
use std::{collections::HashMap, io::Read, path::Path, sync::Arc};

const MAX_FONT_BYTES: usize = 64 * 1024 * 1024;
const MAX_FACES: usize = 15;

pub(super) struct FaceData {
    data: Vec<u8>,
    index: u32,
    mapping: MappingIndex,
    shaper: ShaperData,
}

/// Project files use the renderer's parser both at import and when reopened.
/// Only system font discovery requires fontdb.
fn read_face(path: &Path) -> Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    ensure!(file.metadata()?.len() <= MAX_FONT_BYTES as u64, "Oversized font");
    let mut data = Vec::new();
    file.take(MAX_FONT_BYTES as u64 + 1).read_to_end(&mut data)?;
    ensure!(data.len() <= MAX_FONT_BYTES, "Oversized font");
    Ok(data)
}
pub(crate) fn verify_typeface(path: &Path) -> Result<()> {
    let data = read_face(path)?;
    checked_font(&data, 0)?;
    Ok(())
}

fn checked_font(data: &[u8], index: u32) -> Result<FontRef<'_>> {
    let font = FontRef::from_index(data, index).context("Invalid typeface")?;
    let em = font.head().context("Missing font header")?.units_per_em();
    ensure!((16..=16384).contains(&em), "Invalid font units");
    font.hhea().context("Missing horizontal font metrics")?;
    font.cmap().context("Missing character map")?;
    ensure!(
        font.maxp().context("Missing font profile")?.num_glyphs() > 0,
        "No glyphs in font"
    );
    Ok(font)
}

/// Shape and rasterize a variable face at the same normalized location.
pub(super) fn weight_location(font: &FontRef<'_>, weight: u16) -> skrifa::instance::Location {
    font.axes().location([("wght", weight as f32)])
}

impl FaceData {
    fn new(data: Vec<u8>, index: u32) -> Result<Self> {
        let font = checked_font(&data, index)?;
        Ok(Self {
            mapping: MappingIndex::new(&font),
            shaper: ShaperData::new(&font),
            data,
            index,
        })
    }
    pub(super) fn font(&self) -> Result<FontRef<'_>> {
        FontRef::from_index(&self.data, self.index).context("Invalid font")
    }
    fn supports(&self, c: char) -> bool {
        c.is_whitespace()
            || self
                .font()
                .is_ok_and(|f| self.mapping.charmap(&f).map(c).is_some())
    }
    /// Always consume the first scalar, even for the last-resort missing glyph.
    /// Stop before the first character that requires a different face.
    pub(super) fn shape_prefix<'a>(&self, text: &'a str, weight: u16) -> Result<Run<'a>> {
        let font = self.font()?;
        let chars = self.mapping.charmap(&font);
        let len = text
            .char_indices()
            .skip(1)
            .find(|(_, c)| !c.is_whitespace() && chars.map(*c).is_none())
            .map_or(text.len(), |(i, _)| i);
        let (span, rest) = text.split_at(len);
        let location = weight_location(&font, weight);
        let instance = ShaperInstance::from_coords(&font, location.coords().iter().copied());
        let shaper = self.shaper.shaper(&font).instance(Some(&instance)).build();
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(span);
        buffer.guess_segment_properties();
        Ok(Run {
            span,
            rest,
            scale: 1. / shaper.units_per_em().max(1) as f32,
            glyphs: shaper.shape(buffer, Default::default()),
        })
    }
}

pub(super) struct Run<'a> {
    pub span: &'a str,
    pub rest: &'a str,
    pub scale: f32,
    pub glyphs: GlyphBuffer,
}

pub struct Fonts {
    custom: HashMap<String, Arc<FaceData>>,
    bitmaps: HashMap<String, Bitmap>,
    db: &'static Database,
    loaded: HashMap<fontdb::ID, Arc<FaceData>>,
}

impl Fonts {
    pub fn new() -> Self {
        let db = crate::appearance::device_fonts();
        Self {
            db,
            custom: HashMap::new(),
            bitmaps: HashMap::new(),
            loaded: HashMap::new(),
        }
    }

    pub(super) fn bitmap(&mut self, key: &Key, root: &Path) -> Result<&Bitmap> {
        if !self.bitmaps.contains_key(&key.path) {
            let file = resolve(root, &key.path)?;
            let atlas = Bitmap::read(&file)?;
            if self.bitmaps.len() >= 6 {
                self.bitmaps.clear();
            }
            self.bitmaps.insert(key.path.clone(), atlas);
        }
        self.bitmaps
            .get(&key.path)
            .context("Bitmap font no longer available")
    }
    pub(super) fn load_project_font(&mut self, path: &str, root: &Path) -> Result<()> {
        if path.is_empty() || self.custom.contains_key(path) {
            return Ok(());
        }
        let face = FaceData::new(read_face(&resolve(root, path)?)?, 0)?;
        if self.custom.len() >= MAX_FACES {
            self.custom.clear();
        }
        self.custom.insert(path.to_string(), Arc::new(face));
        Ok(())
    }
    pub(super) fn face(&mut self, key: &Key, c: char) -> Result<Arc<FaceData>> {
        if let Some(face) = self.custom.get(&key.path)
            && face.supports(c)
        {
            return Ok(face.clone());
        }
        let mut seen = vec![];
        let mut backup = None;
        for family in [
            key.family.as_str(),
            "Segoe UI",
            "Segoe UI Symbol",
            "Yu Gothic UI",
            "Meiryo",
            "Microsoft YaHei",
            "Malgun Gothic",
            "Noto Sans CJK JP",
            "Noto Sans",
            "DejaVu Sans",
            "Plus Jakarta Sans",
        ] {
            let Some(id) = self.db.query(&Query {
                families: &[Family::Name(family)],
                weight: Weight(if family == "Segoe UI" {
                    key.weight.min(700)
                } else {
                    key.weight
                }),
                style: if key.italic { Style::Italic } else { Style::Normal },
                ..Default::default()
            }) else {
                continue;
            };
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            if !self.loaded.contains_key(&id) {
                let Some(Some(face)) = self.db.with_face_data(id, |bytes, index| {
                    if bytes.len() > MAX_FONT_BYTES {
                        return None;
                    }
                    let font = checked_font(bytes, index).ok()?;
                    if backup.is_some() && !c.is_whitespace() && font.charmap().map(c).is_none() {
                        return None;
                    }
                    FaceData::new(bytes.to_vec(), index).ok()
                }) else {
                    continue;
                };
                if self.loaded.len() >= MAX_FACES {
                    self.loaded.clear();
                }
                self.loaded.insert(id, Arc::new(face));
            }
            if let Some(face) = self.loaded.get(&id) {
                if face.supports(c) {
                    return Ok(face.clone());
                }
                if backup.is_none() {
                    backup = Some(face.clone());
                }
            }
        }
        backup.context("Could not find a font")
    }
}
