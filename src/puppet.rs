// SPDX-License-Identifier: MPL-2.0
//! Pin bindings are structural. Every change to a pose or influence is a normal track.
use crate::model::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
pub const PIN_LIMIT: usize = 24;
pub const PIN_FIELDS: [(&str, &str, f64, f64, f64, f64); 7] = [
    ("x", "X", -4., 5., 0., 0.001),
    ("y", "Y", -4., 5., 0., 0.001),
    ("angle", "Rotation", -3600., 3600., 0., 0.35),
    ("scale", "Scale", 0.01, 8., 1., 0.005),
    ("radius", "Reach", 0.01, 2., 0.25, 0.002),
    ("stiff", "Stiffness", 0., 1., 0., 0.005),
    ("depth", "Overlap", -10., 10., 0., 0.05),
];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pin {
    pub id: String,
    pub name: String,
    pub u: f64,
    pub v: f64,
}
impl Pin {
    pub fn key(&self, part: &str) -> String {
        format!("pin_{}_{part}", self.id)
    }
    pub fn describe(&self) -> Value {
        json!({"id":self.id,"name":self.name,"bind":[self.u,self.v]})
    }
    pub fn parse(row: &Value) -> Result<Self> {
        let bind = arr(row, "bind");
        ensure!(bind.len() == 2, "Use bind [u,v]");
        let id = s(row, "id");
        let name = row["name"].as_str().unwrap_or(id);
        Ok(Self {
            id: id.into(),
            name: name.into(),
            u: bind[0].as_f64().context("Missing pin X")?,
            v: bind[1].as_f64().context("Missing pin Y")?,
        })
    }
}

impl Layer {
    pub fn change_pin(
        &mut self,
        action: &str,
        pin: &str,
        title: &str,
        point: Option<[f64; 2]>,
        tick: i32,
    ) -> Result<String> {
        self.editable()?;
        let mut pins = self.pins();
        if action == "clear" {
            self.set_pins(&[])?;
            return Ok(String::new());
        }
        if action == "add" {
            let [u, v] = point.context("Select the bind point in the original artwork")?;
            let id = if pin.is_empty() { uid("p") } else { pin.to_owned() };
            let name = if title.is_empty() {
                if pin.is_empty() {
                    format!("Pin {}", pins.len() + 1)
                } else {
                    id.clone()
                }
            } else {
                title.to_string()
            };
            pins.push(Pin {
                id: id.clone(),
                name,
                u,
                v,
            });
            self.set_pins(&pins)?;
            return Ok(id);
        }
        let handle = pins
            .iter_mut()
            .find(|p| p.id == pin)
            .context("Choose a puppet pin")?;
        match action {
            "rename" => handle.name = title.to_owned(),
            "remove" => pins.retain(|p| p.id != pin),
            "key" | "reset" => {
                let [x, y] = if action == "reset" {
                    [handle.u, handle.v]
                } else {
                    point.context("Set the pin target")?
                };
                ensure!(
                    (-4.0..=5.).contains(&x) && (-4.0..=5.).contains(&y),
                    "Keep the pin pose between -4 and 5"
                );
                let mut parts = vec![("x", x), ("y", y)];
                if action == "reset" {
                    parts.extend([("angle", 0.), ("scale", 1.)]);
                }
                let start = self.start;
                for (key, value) in parts {
                    let p = self.prop_mut(&handle.key(key))?;
                    if tick > start && p.track.keys.is_empty() {
                        p.set(start, p.track.initial, true)?;
                    }
                    p.set(tick, value, true)?;
                }
                return Ok(pin.into());
            }
            _ => anyhow::bail!("Choose add, key, reset, rename, remove or clear"),
        }
        self.set_pins(&pins)?;
        Ok(pin.into())
    }
}
impl Layer {
    pub fn pin_target(&self) -> bool {
        matches!(
            &*self.kind,
            "scene" | "video" | "image" | "solid" | "ellipse" | "text" | "imagePlane"
        )
    }
    pub fn pins(&self) -> Vec<Pin> {
        arr(&self.meta, "pins")
            .iter()
            .take(PIN_LIMIT)
            .filter_map(|p| serde_json::from_value(p.clone()).ok())
            .collect()
    }
    pub fn set_pins(&mut self, new: &[Pin]) -> Result<()> {
        ensure!(
            self.pin_target(),
            "Use Puppet on artwork, a clip or an image plane"
        );
        ensure!(new.len() <= PIN_LIMIT, "Use at most {PIN_LIMIT} pins");
        let mut seen = BTreeSet::new();
        for (i, p) in new.iter().enumerate() {
            ensure!(
                !p.id.is_empty()
                    && p.id.len() <= 24
                    && p.id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                    && seen.insert(p.id.to_lowercase()),
                "Use a unique short ID for each pin"
            );
            ensure!(
                valid_name(&p.name) && p.name.chars().count() <= 32,
                "Use a pin name with 1–32 characters"
            );
            ensure!(
                (0.0..=1.).contains(&p.u) && (0.0..=1.).contains(&p.v),
                "Bind pins inside the artwork"
            );
            ensure!(
                new.iter().take(i).all(|q| (p.u - q.u).hypot(p.v - q.v) >= 0.002),
                "{} is too close to another pin",
                p.name
            );
        }
        let old = self.pins();
        if old == new {
            return Ok(());
        }
        self.editable()?;
        let mut fields = BTreeSet::new();
        if !new.is_empty() {
            fields.insert("puppetMix".into());
            if !self.props.contains_key("puppetMix") {
                self.add_prop("puppetMix", "Puppet mix", 1., 0., 1., "number");
            }
        }
        for p in new {
            let prev = old.iter().find(|x| x.id == p.id);
            for (key, title, min, max, initial, step) in PIN_FIELDS {
                let id = p.key(key);
                let label = format!("{} · {title}", p.name);
                let value = match key {
                    "x" => p.u,
                    "y" => p.v,
                    _ => initial,
                };
                if let Some(c) = self.props.get_mut(&id) {
                    let delta = match (key, prev) {
                        ("x", Some(o)) => p.u - o.u,
                        ("y", Some(o)) => p.v - o.v,
                        _ => 0.,
                    };
                    c.label = label;
                    if delta != 0. {
                        ensure!(!c.track.locked, "Pin position is locked");
                        c.track.initial += delta;
                        for k in &mut c.track.keys {
                            k.value += delta;
                        }
                    }
                } else {
                    self.add_control(&id,&json!({"label":label,"kind":if key=="angle"{"angle"}else{"number"},"min":min,"max":max,"start":value,"step":step,"curve":"smooth"}),None);
                }
                fields.insert(id);
            }
        }
        let retain = |k: &String| (!k.starts_with("pin_") && k != "puppetMix") || fields.contains(k);
        ensure!(
            !self.props.iter().any(|(k, c)| !retain(k) && c.track.locked),
            "A pin channel is locked"
        );
        self.props.retain(|k, _| retain(k));
        self.order.retain(retain);
        self.meta_mut()["pins"] = json!(new);
        Ok(())
    }
}
