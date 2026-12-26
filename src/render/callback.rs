// SPDX-License-Identifier: MPL-2.0
//! Python draws on straight-alpha byte images. Only effect and transition callbacks
//! need to flush and read GPU work. Ordinary Rekala Looks never enter this module.
use super::*;
use crate::{extensions, geometry::Geometry};
use serde_json::{Value, json};
use std::collections::VecDeque;

#[derive(Clone)]
enum Generated {
    Image(Texture),
    Mesh(Arc<[Arc<world::Part>]>),
}
#[derive(Default)]
pub(super) struct Cache(VecDeque<(String, Value, Generated)>);
impl Cache {
    fn lookup(&mut self, layer: &Layer, key: &Value) -> Option<Generated> {
        let index = self.0.iter().position(|(id, q, _)| id == &layer.id && q == key)?;
        let item = self.0.remove(index)?;
        let value = item.2.clone();
        self.0.push_front(item);
        Some(value)
    }
    fn store(&mut self, layer: &Layer, key: Value, entry: Generated) {
        self.0.retain(|(id, _, _)| id != &layer.id);
        self.0.push_front((layer.id.clone(), key, entry));
        let mut total = 0u64;
        self.0.retain(|(_, _, obj)| {
            total += match obj {
                Generated::Image(t) => u64::from(t.width()) * u64::from(t.height()) * 4,
                Generated::Mesh(_) => 16 << 20,
            };
            total <= 128 << 20
        });
    }
}
fn query(v: &View<'_>, l: &Layer, time: Option<f32>, mesh: bool) -> Result<Value> {
    let asset = v.project.asset(&l.asset).context("Missing Scripted Object")?;
    extensions::check(v.project, v.root, asset)?;
    let mut args = json!({});
    for p in arr(asset, "parameters") {
        let id = s(p, "id");
        let key = format!("param_{id}");
        args[id] = if s(p, "kind") == "text" {
            json!(l.text(&key))
        } else {
            json!(l.v(&key, v.tick, n(p, "start", 0.)))
        };
    }
    let [w, h] = if mesh { [1, 1] } else { v.size };
    let t = time.map_or_else(
        || {
            if b(asset, "parametersOnly") {
                0.
            } else {
                f64::from(v.tick) / 60.
            }
        },
        f64::from,
    );
    Ok(json!({"asset":l.asset,"version":s(asset,"hash"),"args":args,"t":t,"w":w,"h":h}))
}
fn adjust_alpha(bytes: &mut [u8], premultiply: bool) {
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let a = u32::from(pixel[3]);
        if a == 255 {
            continue;
        }
        for x in &mut pixel[..3] {
            let c = u32::from(*x);
            *x = if a == 0 {
                0
            } else if premultiply {
                ((c * a + 127) / 255) as u8
            } else {
                ((c * 255 + a / 2) / a).min(255) as u8
            };
        }
    }
}
impl Renderer {
    pub(super) fn callback_mesh(&mut self, v: &View<'_>, row: &Layer) -> Result<Arc<[Arc<world::Part>]>> {
        let q = query(v, row, None, true)?;
        if let Some(Generated::Mesh(mesh)) = self.generated.lookup(row, &q) {
            return Ok(mesh);
        }
        let data = self
            .callback
            .run(v.project, v.root, &row.asset, q.clone(), vec![])?;
        let mesh = self.upload_parts(Geometry::packed(&data, false)?)?;
        self.generated.store(row, q, Generated::Mesh(mesh.clone()));
        Ok(mesh)
    }
    pub(super) fn callback_image(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        row: &Layer,
        time: Option<f32>,
        textures: &[&Texture],
    ) -> Result<Texture> {
        let q = query(v, row, time, false)?;
        if textures.is_empty()
            && let Some(Generated::Image(tex)) = self.generated.lookup(row, &q)
        {
            return Ok(tex);
        }
        let mut pixels = vec![];
        if !textures.is_empty() {
            let pending = std::mem::replace(
                &mut f.cmd,
                self.gpu.device.create_command_encoder(&Default::default()),
            );
            self.draws.upload(&self.gpu.queue, false);
            self.gpu.submit(pending.finish());
            for src in textures {
                let mut data = self.gpu.pixels(src)?.into_raw();
                adjust_alpha(&mut data, false);
                pixels.push(data);
            }
        }
        let mut result = self
            .callback
            .run(v.project, v.root, &row.asset, q.clone(), pixels)?;
        adjust_alpha(&mut result, true);
        let tex = upload(&self.gpu, v.size[0], v.size[1], &result)?;
        if textures.is_empty() {
            self.generated.store(row, q, Generated::Image(tex.clone()));
        }
        Ok(tex)
    }
}
