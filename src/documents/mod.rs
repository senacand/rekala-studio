// SPDX-License-Identifier: MPL-2.0
//! Public version 2 authoring format. No private transport, runtime or editor
//! permissions are exposed. Both imports and MCP go through these operations.
mod compose;
mod describe;
mod fields;
mod materials;
use crate::{animation::*, model::*};
use anyhow::{Context, Result, bail, ensure};
pub use compose::{Outcome, apply, changes as differences};
pub use describe::{description, read_project, read_scene, schema};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};
pub const VERSION: i32 = 2;
pub const MAX_BYTES: u64 = 16 * 1024 * 1024;
type Aliases = BTreeMap<String, String>;
type Object = Map<String, Value>;

fn allow(v: &Value, names: &str) -> Result<()> {
    let object = v.as_object().context("Expected an object")?;
    for key in object.keys() {
        ensure!(
            names.split_ascii_whitespace().any(|x| x == key),
            "Unknown field {key:?}"
        );
    }
    Ok(())
}
fn name(v: &Value) -> Result<&str> {
    v.as_str()
        .filter(|v| valid_name(v))
        .context("Expected a name with 1–100 characters")
}
fn alias(v: &str) -> Result<String> {
    ensure!(
        !v.is_empty()
            && v != "output"
            && v.len() <= 128
            && v.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-')),
        "Invalid new alias {v:?}"
    );
    Ok(format!("@{v}"))
}
fn lookup(id: &str, names: &Aliases) -> Result<String> {
    if id.starts_with('@') {
        names
            .get(id)
            .cloned()
            .with_context(|| format!("Unknown reference {id}"))
    } else {
        Ok(id.into())
    }
}
fn list<'a>(v: &'a Value, key: &str) -> Result<&'a [Value]> {
    match v.get(key) {
        None => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        _ => bail!("{key} must be an array"),
    }
}
fn fields<'a>(v: &'a Value, key: &str) -> Result<impl Iterator<Item = (&'a String, &'a Value)>> {
    let o = v
        .get(key)
        .map(|d| d.as_object().with_context(|| format!("{key} must be an object")))
        .transpose()?;
    Ok(o.into_iter().flatten())
}
fn integer(v: &Value, lo: i32, hi: i32) -> Result<i32> {
    v.as_i64()
        .and_then(|i| i32::try_from(i).ok())
        .filter(|i| *i >= lo && *i <= hi)
        .with_context(|| format!("Use an integer from {lo} to {hi}"))
}
fn num(v: &Value) -> Result<f64> {
    v.as_f64()
        .filter(|x| x.is_finite())
        .context("Expected a finite number")
}
fn flag(v: &Value) -> Result<bool> {
    v.as_bool().context("Expected true or false")
}
fn kind_of(l: &Layer) -> &str {
    if l.effect() {
        s(&l.meta, "effectType")
    } else {
        &l.kind
    }
}
#[derive(Default)]
pub(crate) struct Bindings {
    feeds: Vec<String>,
    targets: Vec<String>,
}
impl Bindings {
    fn of(sc: &Source) -> Self {
        let build = |field: &str| {
            let mut ids = arr(&sc.meta, field)
                .iter()
                .map(|v| v.as_str().unwrap_or_default().to_owned())
                .collect::<Vec<_>>();
            for r in &sc.layers {
                if (matches!(&*r.kind, "camera" | "output") || field == "targets" && r.receives_fx())
                    && !ids.contains(&r.id)
                {
                    ids.push(r.id.clone());
                }
            }
            ids
        };
        Self {
            feeds: build("feeds"),
            targets: build("targets"),
        }
    }
    fn refs(&self, kind: &str, k: &str) -> Option<&[String]> {
        if k == "scope" && kind == "effect" {
            Some(&self.targets)
        } else if k == "source" && kind == "feed" || k == "inCamera" {
            Some(&self.feeds)
        } else {
            None
        }
    }
    fn literal(&self, l: &Layer, k: &str, v: f64, initial: bool) -> Value {
        if initial {
            if l.effect() && k == "scope" && !l.owner.is_empty() {
                return json!(&l.owner);
            }
            if l.kind == "feed" && k == "source" && !l.source.is_empty() {
                return json!(&l.source);
            }
        }
        if let Some(a) = self.refs(&l.kind, k) {
            if k == "inCamera" && v == 0. {
                return json!("canvas");
            }
            if let Some(id) = a.get(v.round() as usize) {
                return json!(id);
            }
        }
        json!(v)
    }
}
pub fn pristine(p: &Project) -> bool {
    p.sources.len() == 1
        && p.sources.first().is_some_and(|sc| {
            s(&p.meta, "starterScene") == sc.id
                && !sc.is_set
                && sc.folders.is_empty()
                && sc.width == 0
                && sc.height == 0
                && sc.layers.len() == 1
                && sc.name == "Main scene"
                && sc.ticks == 600
                && sc.output().is_some_and(|l| {
                    l.props.values().all(|c| {
                        c.track.keys.is_empty()
                            && c.track.initial == n(&c.meta, "start", n(&c.meta, "value", 0.))
                    })
                })
        })
    // Imported media remains available while the project is waiting for a first Scene.
}

pub mod recipe;

pub(crate) mod strict;
