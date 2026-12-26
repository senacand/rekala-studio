// SPDX-License-Identifier: MPL-2.0
use crate::{model::*, timeline::Cut};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

impl Source {
    pub fn joins(&self) -> Vec<Cut> {
        let mut layers = self
            .layers
            .iter()
            .filter(|l| l.canvas() && l.picture_clip())
            .collect::<Vec<_>>();
        if layers.is_empty() {
            layers.extend(
                self.layers
                    .iter()
                    .filter(|l| l.canvas() && l.kind != "camera" && l.kind != "feed"),
            );
        }
        layers.sort_by_key(|l| l.start);
        let mut joins = vec![];
        let pair = |a: &str, b: &str| Cut {
            outgoing: a.into(),
            incoming: b.into(),
            ..Default::default()
        };
        let mut prev: Option<&Layer> = None;
        for l in layers {
            if let Some(p) = prev {
                if p.start < l.start && p.end() >= l.start && p.end() < l.end() {
                    joins.push(pair(&p.id, &l.id));
                } else {
                    joins.push(pair(&p.id, ""));
                    joins.push(pair("", &l.id));
                }
            } else {
                joins.push(pair("", &l.id));
            }
            prev = Some(l);
        }
        if let Some(end) = prev {
            joins.push(pair(&end.id, ""));
        }
        joins
    }
    pub fn boundary(&self, cut: &Cut) -> Result<i32> {
        let a = self.layer(&cut.outgoing);
        let b = self.layer(&cut.incoming);
        ensure!(
            cut.outgoing.is_empty() || a.is_some(),
            "Choose an outgoing layer here"
        );
        ensure!(
            cut.incoming.is_empty() || b.is_some(),
            "Choose an incoming layer here"
        );
        match (a, b) {
            (Some(x), Some(y)) => {
                ensure!(
                    x.id != y.id && x.start < y.start && x.end() >= y.start && x.end() < y.end(),
                    "Choose two consecutive or overlapping clips"
                );
                Ok((x.end() + y.start) / 2)
            }
            (Some(x), None) => Ok(x.end()),
            (None, Some(y)) => Ok(y.start),
            _ => anyhow::bail!("Choose a clip boundary"),
        }
    }
    /// Longest valid window for this boundary and alignment. Both the editor
    /// and MCP use the same test, including space used by the opposite edge.
    pub fn transition_limit(&self, c: &Cut, cuts: &[Cut]) -> i32 {
        let mut probe = c.clone();
        let mut lo = 1;
        let mut hi = 3600;
        while lo < hi {
            let mid = (hi + lo + 1) / 2;
            if probe.anchor(self, mid).is_ok()
                && !cuts.iter().any(|x| {
                    !c.overlaps(x)
                        && x.first <= probe.last
                        && x.last >= probe.first
                        && (x.includes(&probe.incoming) || x.includes(&probe.outgoing))
                })
            {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        if lo == 1 { 0 } else { lo }
    }
    pub fn transition_info(&self, p: &Project, lib: &Catalog) -> Result<Value> {
        let cuts = p.cuts();
        let summarize = |i: i32, c: &Cut| -> Result<Value> {
            let frame = self.boundary(c)?;
            let active = cuts
                .iter()
                .find(|x| x.outgoing == c.outgoing && x.incoming == c.incoming);
            let max_duration = self.transition_limit(active.unwrap_or(c), &cuts);
            let held = active.map_or(0, |x| {
                self.layer(&x.incoming).map_or(0, |l| {
                    (f64::from(l.start - x.first) - l.offset).max(0.).ceil() as i32
                }) + self.layer(&x.outgoing).map_or(0, |l| {
                    let length = p
                        .source(&l.source)
                        .map(|s| s.ticks)
                        .or_else(|| p.asset(&l.asset).map(|a| int(a, "frames", 0)))
                        .unwrap_or(0);
                    if length > 0 {
                        (f64::from(x.last + 1 - l.start - length) + l.offset)
                            .max(0.)
                            .ceil() as i32
                    } else {
                        0
                    }
                })
            });
            Ok(
                json!({"edge":i,"frame":frame,"maxDuration":max_duration,"heldFrames":held,
                "outgoing":c.outgoing,"incoming":c.incoming,"transition":active.cloned().unwrap_or_else(Cut::empty)}),
            )
        };
        let edges = self
            .joins()
            .iter()
            .enumerate()
            .map(|(i, c)| summarize(i as i32, c))
            .collect::<Result<Vec<_>>>()?;
        let mut active = cuts
            .iter()
            .filter(|x| self.layer(&x.outgoing).is_some() || self.layer(&x.incoming).is_some())
            .map(|c| summarize(-1, c))
            .collect::<Result<Vec<_>>>()?;
        active.sort_by_key(|r| int(r, "frame", 0));
        let items = lib.all("transitions");
        let labels = |k: &str| items.iter().map(|v| s(v, k)).collect::<Vec<_>>();
        Ok(
            json!({"workspace":true,"transitions":items,"kinds":labels("id"),"labels":labels("name"),"categories":labels("category"),"boundaries":edges,"layerTransitions":active}),
        )
    }
}
impl Project {
    pub fn transition(&mut self, sid: &str, lib: &Catalog, mut c: Cut, duration: i32) -> Result<Option<Cut>> {
        let sc = self.source(sid).context("Choose a Scene")?;
        sc.boundary(&c)?;
        for l in [sc.layer(&c.outgoing), sc.layer(&c.incoming)]
            .into_iter()
            .flatten()
        {
            l.editable()?;
        }
        if c.kind == "cut" {
            let mut cuts = self.cuts();
            cuts.retain(|x| x.incoming != c.incoming || x.outgoing != c.outgoing);
            self.set_cuts(&cuts);
            return Ok(None);
        }
        if c.kind == "script" {
            let spec = self
                .asset(&c.asset_id)
                .filter(|a| s(a, "scriptType") == "transition")
                .context("Specify a transition script")?;
            if c.settings.is_empty() {
                c.settings = arr(spec, "parameters")
                    .iter()
                    .map(|a| json!({"id":s(a,"id"),"value":n(a,"start",n(a,"value",0.))}))
                    .collect();
            }
            ensure!(
                c.settings.len() == arr(spec, "parameters").len(),
                "Pass all the transition settings"
            );
            for (v, spec) in c.settings.iter().zip(arr(spec, "parameters")) {
                let x = v["value"].as_f64().context("Missing value")?;
                ensure!(
                    s(v, "id") == s(spec, "id") && x >= n(spec, "min", -1e6) && x <= n(spec, "max", 1e6),
                    "Check transition inputs"
                );
            }
        } else {
            ensure!(
                lib.entry("transitions", &c.kind).is_some(),
                "Choose a transition from the library"
            );
        }
        self.add_transition(sid, c, duration).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projecting_artwork_never_discards_a_canvas_transition() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Projection");
        let sid = p.add_source(&lib, "Cut", false, 150)?;
        let mut first = lib.create("text", "First", 60)?;
        first.length = 60;
        let mut second = lib.create("text", "Second", 90)?;
        second.start = 60;
        second.length = 90;
        let ids = [first.id.clone(), second.id.clone()];
        let sc = p.source_mut(&sid)?;
        sc.insert(first);
        sc.insert(second);
        let cut = Cut {
            outgoing: ids[0].clone(),
            incoming: ids[1].clone(),
            kind: "mix".into(),
            ..Default::default()
        };
        p.add_transition(&sid, cut, 12)?;
        let before = p.cuts();
        p.place_layers(&sid, &ids[..1], false)?;
        assert!(p.place_layers(&sid, &ids[..1], true).is_err());
        assert!(p.place_layers(&sid, &ids, true).is_err());
        assert_eq!(p.cuts(), before);
        let original = p.source(&sid).context("Scene")?;
        assert!(ids.iter().all(|k| original.layer(k).is_some_and(Layer::canvas)));

        let mut doc = json!({"version":2,"source":sid,"layers":[{"id":ids[0],"plane":true}]});
        let apply = |doc: &Value| crate::documents::apply(&p, &lib, std::path::Path::new("."), doc, false);
        let blocked = apply(&doc).err().context("Expected a transition error")?;
        assert!(format!("{blocked:#}").contains("canvas transition"));
        doc["transitions"] = json!([]);
        let next = apply(&doc)?.project;
        assert!(next.cuts().is_empty());
        assert!(
            next.source(&sid)
                .and_then(|s| s.layer(&ids[0]))
                .is_some_and(Layer::world)
        );
        assert_eq!(p.cuts(), before);

        p.set_cuts(&[]);
        p.source_mut(&sid)?.layer_mut(&ids[1])?.locked = true;
        assert!(p.place_layers(&sid, &ids, true).is_err());
        assert!(
            p.source(&sid)
                .and_then(|s| s.layer(&ids[0]))
                .is_some_and(Layer::canvas)
        );
        Ok(())
    }

    #[test]
    fn duration_limit_matches_aligned_and_occupied_edges() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Transition timing");
        let sid = p.add_source(&lib, "Cut", false, 150)?;
        let mut outgoing = lib.create("text", "First", 60)?;
        outgoing.length = 60;
        let mut incoming = lib.create("text", "Second", 90)?;
        incoming.start = 60;
        incoming.length = 90;
        let cut = Cut {
            outgoing: outgoing.id.clone(),
            incoming: incoming.id.clone(),
            ..Default::default()
        };
        let sc = p.source_mut(&sid)?;
        sc.insert(outgoing);
        sc.insert(incoming);
        let mut fade = Cut {
            incoming: cut.outgoing.clone(),
            ..Default::default()
        };
        fade.anchor(sc, 20)?;
        let sc = p.source(&sid).context("Scene")?;
        // A centered odd length may use one more tick on the right.
        for (align, before, after) in [(-1, 60, 40), (0, 121, 81), (1, 90, 90)] {
            let test = Cut { align, ..cut.clone() };
            assert_eq!(sc.transition_limit(&test, &[]), before);
            assert_eq!(sc.transition_limit(&test, std::slice::from_ref(&fade)), after);
            let mut edit = p.clone();
            edit.add_transition(&sid, fade.clone(), 20)?;
            edit.add_transition(&sid, test.clone(), after)?;
            assert!(edit.add_transition(&sid, test, after + 1).is_err());
        }
        Ok(())
    }
}
