// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::timeline::Cut;

impl Renderer {
    pub(super) fn isolated(&mut self, f: &mut Frame, v: &View<'_>, layer: Option<&Layer>) -> Result<Texture> {
        let tex = self.gpu.target(v.size[0], v.size[1]);
        if let Some(r) = layer.filter(|r| r.v(r.visibility(), v.tick, 1.) > 0.5) {
            let (src, q) = self.content(f, v, r)?;
            if f.stack.len() == 1 {
                self.add_item(f, r, &q);
            }
            self.draw(f, &tex, &src, &q, 0, Some(Color::TRANSPARENT))?;
            if r.kind != "camera" {
                return self.effects(f, v, &r.id, tex, Some(&q));
            }
        } else {
            let dest = tex.create_view(&Default::default());
            drop(f.cmd.begin_render_pass(&RenderPassDescriptor {
                label: Some("Empty transition edge"),
                color_attachments: &[attachment(&dest, Some(Color::TRANSPARENT))],
                ..Default::default()
            }));
        }
        Ok(tex)
    }
    pub(super) fn join(
        &mut self,
        f: &mut Frame,
        v: &View<'_>,
        r: &Layer,
        cuts: &[Cut],
        dest: &Texture,
    ) -> Result<bool> {
        for c in cuts.iter().filter(|c| c.includes(&r.id)) {
            let left = v.source.layer(&c.outgoing);
            let right = v.source.layer(&c.incoming);
            if v.tick < c.first {
                if left.is_some() && r.id == c.incoming {
                    return Ok(true);
                }
                continue;
            }
            if v.tick > c.last {
                if right.is_some() && r.id == c.outgoing {
                    return Ok(true);
                }
                continue;
            }
            let Some(top) = v.source.layers.iter().find(|l| c.includes(&l.id)) else {
                continue;
            };
            if top.id != r.id {
                return Ok(true);
            }
            let a = self.isolated(f, v, left)?;
            let b = self.isolated(f, v, right)?;
            if c.kind == "script" {
                let adef = v
                    .project
                    .asset(&c.asset_id)
                    .context("Missing transition script")?;
                let mut node = Layer {
                    asset: c.asset_id.clone(),
                    ..Default::default()
                };
                node.script_controls(adef);
                for p in &c.settings {
                    let key = format!("param_{}", s(p, "id"));
                    if p["text"].is_string() {
                        node.set_text(&key, s(p, "text"))?;
                    } else {
                        node.set(&key, v.tick, n(p, "value", 0.))?;
                    }
                }
                let tex = self.look_image_at(
                    f,
                    v,
                    &node,
                    "",
                    super::looks::Inputs {
                        source: Some(&a),
                        camera: Some(&b),
                        subject: Some(&b),
                        ..Default::default()
                    },
                    Some(c.progress(v.tick)),
                )?;
                self.draw(f, dest, &tex, &art::Quad::full(), 0, None)?;
                return Ok(true);
            }
            let index = self
                .lib
                .all("transitions")
                .iter()
                .position(|x| s(x, "id") == c.kind)
                .context("Missing transition")?;
            let mut state = fx::Effect::new(&a, v.tick, index);
            state.parameters[0] = [
                c.progress(v.tick),
                f32::from(left.is_none() || right.is_none()),
                1.,
                0.,
            ];
            let tex = self.pass(
                f,
                "Cut",
                &state,
                &a,
                super::fx::Inputs {
                    other: Some(&b),
                    ..Default::default()
                },
            )?;
            self.draw(f, dest, &tex, &art::Quad::full(), 0, None)?;
            return Ok(true);
        }
        Ok(false)
    }
}
