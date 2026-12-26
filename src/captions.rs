// SPDX-License-Identifier: MPL-2.0
//! Subtitle interchange. Each cue is an ordinary, trimmable text layer.
use crate::{animation::MAX_TICKS, model::*};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Cue {
    pub first: i32,
    pub last: i32,
    pub text: String,
}
fn time(v: &str) -> Result<i32> {
    let mut iter = v.split_whitespace().next().unwrap_or_default().split(':').rev();
    let s = iter
        .next()
        .context("No timestamp")?
        .replace(',', ".")
        .parse::<f64>()?;
    let m = iter.next().context("Missing minutes")?.parse::<u32>()?;
    let h = iter.next().unwrap_or("0").parse::<u32>()?;
    ensure!(
        iter.next().is_none() && s.is_finite() && (0.0..60.).contains(&s) && h <= 6 && m < 60,
        "Invalid timestamp"
    );
    Ok(((f64::from(h * 3600 + m * 60) + s) * 60.).round() as i32)
}
fn format_time(t: i32, web: bool) -> String {
    let ms = (t.max(0) as i64 * 1000 + 30) / 60;
    format!(
        "{:02}:{:02}:{:02}{}{:03}",
        ms / 3600000,
        ms / 60000 % 60,
        ms / 1000 % 60,
        if web { '.' } else { ',' },
        ms % 1000
    )
}
fn plain_text(input: &str) -> String {
    let mut buf = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(a) = rest.find('<') {
        buf.push_str(&rest[..a]);
        rest = &rest[a + 1..];
        if let Some(b) = rest.find('>').filter(|&x| x <= 256) {
            let tag = rest[..b]
                .trim_start_matches('/')
                .split([' ', '\t', '.'])
                .next()
                .unwrap_or("");
            if tag.eq_ignore_ascii_case("br") || tag.eq_ignore_ascii_case("br/") {
                buf.push('\n');
                rest = &rest[b + 1..];
                continue;
            }
            if matches!(
                tag.to_ascii_lowercase().as_str(),
                "c" | "ruby" | "rt" | "v" | "lang" | "i" | "u" | "b" | "font" | "strong" | "em" | "s"
            ) || tag.chars().next().is_some_and(|c| c.is_ascii_digit()) && tag.contains(':')
            {
                rest = &rest[b + 1..];
                continue;
            }
        }
        buf.push('<');
    }
    buf.push_str(rest);
    buf.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
pub fn read(text: &str) -> Result<Vec<Cue>> {
    ensure!(text.len() <= 8_000_000, "Caption file is too large");
    let clean = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut result = Vec::new();
    for paragraph in clean.split("\n\n") {
        let mut lines = paragraph.lines();
        let Some((start, end)) = lines.find_map(|x| x.split_once("-->")) else {
            continue;
        };
        let first = time(start)?;
        let last = time(end)?.saturating_sub(1);
        let text = plain_text(&lines.collect::<Vec<_>>().join("\n"));
        if text.trim().is_empty() {
            continue;
        }
        ensure!(
            last < MAX_TICKS && last >= first && result.len() < 5000,
            "Unsupported caption count or duration"
        );
        result.push(Cue { first, last, text });
    }
    ensure!(!result.is_empty(), "No captions found in the file");
    Ok(result)
}
pub fn write(cues: &[Cue], web: bool) -> String {
    let mut text = if web {
        "WEBVTT\n\n".to_string()
    } else {
        String::new()
    };
    for (i, c) in cues.iter().enumerate() {
        if !web {
            text.push_str(&format!("{}\n", i + 1));
        }
        let line = if web {
            c.text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        } else {
            c.text.clone()
        };
        text.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_time(c.first, web),
            format_time(c.last.saturating_add(1), web),
            line
        ))
    }
    text
}
pub fn list(sc: &Source, all: bool) -> Vec<(String, Cue)> {
    let mut out = sc
        .layers
        .iter()
        .filter(|l| l.kind == "text" && (all || b(&l.meta, "caption")))
        .map(|l| {
            (
                l.id.clone(),
                Cue {
                    first: l.start,
                    last: l.end() - 1,
                    text: l.caption().to_owned(),
                },
            )
        })
        .collect::<Vec<_>>();
    out.sort_by_key(|(_, c)| c.first);
    out
}
/// An edit applies to original text layers and keeps the same IDs, effects
/// and relative key times. Both the caption shelf and MCP use this command.
pub enum Edit<'a> {
    Mark(bool),
    Shift(i32),
    Replace { find: &'a str, with: &'a str },
}
/// All subtitle formats address an inclusive range on the 60 Hz editing clock.
/// A playhead timestamp has already been converted to the Scene's local clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Timing {
    Project,
    Scene,
    Playhead(i32),
    Extend,
}

impl Timing {
    pub fn place(self, view: &crate::scope::Scope, cue: &Cue) -> Option<(i32, i32)> {
        let offset = match self {
            Self::Project => view.origin.saturating_neg(),
            Self::Playhead(frame) => frame,
            Self::Scene | Self::Extend => 0,
        };
        let lo = view.local(view.first);
        let hi = if matches!(self, Self::Extend) && view.layers.is_empty() {
            MAX_TICKS - 1
        } else {
            view.local(view.last)
        };
        let first = lo.max(cue.first.saturating_add(offset));
        let last = hi.min(cue.last.saturating_add(offset));
        (last >= first).then_some((first, last))
    }
}

impl crate::editor::Editor {
    pub fn import_cues(&mut self, input: &[Cue], timing: Timing, reveal: bool) -> Result<Vec<String>> {
        let scope = crate::scope::Scope::current(self)?;
        ensure!(
            !matches!(timing, Timing::Extend) || scope.layers.is_empty(),
            "Open the Scene on its own to extend it"
        );
        let cues = input
            .iter()
            .filter_map(|cue| {
                let (first, last) = timing.place(&scope, cue)?;
                Some(Cue {
                    first,
                    last,
                    text: cue.text.clone(),
                })
            })
            .collect::<Vec<_>>();
        let start = cues
            .first()
            .context("No caption falls inside this Scene. Choose a different start time.")?
            .first;
        self.edit("Import captions", |p, f, c| {
            let sc = p.source_mut(&f.source)?;
            ensure!(
                !sc.output().is_some_and(|l| l.locked),
                "Unlock Scene Output before importing captions"
            );
            let ids = add(sc, c, &cues, "Captions")?;
            if reveal {
                f.time = start;
            }
            f.select(ids.first().cloned().into_iter().collect());
            Ok(ids)
        })
    }
    pub fn edit_captions(&mut self, ids: &[String], change: Edit<'_>) -> Result<()> {
        ensure!(!ids.is_empty(), "Select a text layer");
        let unique = ids.iter().collect::<std::collections::BTreeSet<_>>();
        ensure!(unique.len() == ids.len(), "Each caption can be selected once");
        self.edit("Edit captions", |p, f, _| {
            let sc = p.source_mut(&f.source)?;
            let len = sc.ticks;
            for id in ids {
                let l = sc.layer_mut(id)?;
                l.editable()?;
                ensure!(l.kind == "text", "Select text layers");
                match change {
                    Edit::Mark(value) => l.meta_mut()["caption"] = json!(value),
                    Edit::Shift(delta) => {
                        ensure!(
                            delta.unsigned_abs() <= MAX_TICKS as u32,
                            "Enter a smaller time shift"
                        );
                        l.shift(delta)?;
                        ensure!(
                            l.start >= 0 && l.end() <= len,
                            "Keep the captions inside this Scene"
                        );
                    }
                    Edit::Replace { find, with } => {
                        ensure!(!find.is_empty(), "Enter the words to find");
                        let content = l.caption().replace(find, with);
                        ensure!(!content.trim().is_empty(), "A caption needs text");
                        l.set_text("text", &content)?;
                    }
                }
            }
            Ok(())
        })
    }
    pub fn insert_caption(&mut self) -> Result<String> {
        let clock = crate::scope::Scope::current(self)?;
        self.edit("Add caption", |p, f, c| {
            let sc = p.source_mut(&f.source)?;
            let first = f.time;
            ensure!(
                !sc.is_set && first >= 0 && first < sc.ticks,
                "Place the playhead inside a Scene"
            );
            let end = sc
                .layers
                .iter()
                .filter(|l| l.kind == "text" && b(&l.meta, "caption") && l.start > first)
                .map(|l| l.start)
                .min()
                .unwrap_or(sc.ticks);
            let last = (first + 119).min(end - 1).min(clock.local(clock.last));
            let mut ids = add(
                sc,
                c,
                &[Cue {
                    first,
                    last,
                    text: "Caption".into(),
                }],
                "Captions",
            )?;
            let id = ids.pop().context("Could not create caption")?;
            f.select(vec![id.clone()]);
            f.channel = "text".to_owned();
            Ok(id)
        })
    }
}

pub fn add(sc: &mut Source, c: &Catalog, cues: &[Cue], name: &str) -> Result<Vec<String>> {
    ensure!(!sc.is_set, "Import captions into a Scene");
    let max = cues
        .iter()
        .map(|x| x.last.saturating_add(1))
        .max()
        .context("No captions")?;
    if max > sc.ticks {
        sc.resize(max)?
    }
    let mut ids = vec![];
    for (i, x) in cues.iter().enumerate() {
        ensure!(
            x.first >= 0 && x.last >= x.first && x.last < sc.ticks && !x.text.trim().is_empty(),
            "Invalid caption {}",
            i + 1
        );
        let mut row = c.create("text", &format!("Caption {}", i + 1), x.last - x.first + 1)?;
        row.start = x.first;
        row.set_text("text", &x.text)?;
        row.meta_mut()["caption"] = json!(true);
        if let Some(style) = c.entry("styles", "subtitle") {
            row.style(style, x.first)?;
        }
        row.set("y", 0, -0.72)?;
        row.set("height", 0, 0.135)?;
        row.set("width", 0, 3.0)?;
        ids.push(row.id.clone());
        sc.insert(row);
    }
    sc.group(&ids, name)?;
    Ok(ids)
}

fn lrc(text: &str) -> Result<Vec<Cue>> {
    use std::collections::BTreeMap;
    let mut fragments = vec![];
    let mut offset = 0i64;
    let stamp = |x: &str| -> Option<i64> {
        let (m, s) = x.split_once(':')?;
        if m.len() > 4 || !m.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let seconds = s.replace(':', ".").parse::<f64>().ok()?;
        if !(0.0..60.).contains(&seconds) {
            return None;
        }
        Some(m.parse::<i64>().ok()? * 60000 + (seconds * 1000.).round() as i64)
    };
    for line in text.trim_start_matches('\u{feff}').lines() {
        let mut more = line.trim();
        let mut tags = vec![];
        while let Some((tag, rest)) = more.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(v) = tag.to_ascii_lowercase().strip_prefix("offset:") {
                offset = v.parse()?;
                ensure!(offset.unsigned_abs() <= 9999999, "Invalid lyric offset");
            } else if let Some(t) = stamp(tag) {
                tags.push(t);
            } else {
                break;
            }
            more = rest;
        }
        if tags.is_empty() {
            continue;
        }
        let mut words = String::new();
        for (i, part) in more.split('<').enumerate() {
            if i == 0 {
                words.push_str(part);
            } else if let Some((tag, rest)) = part.split_once('>')
                && stamp(tag).is_some()
            {
                words.push_str(rest);
            } else {
                words.push('<');
                words.push_str(part);
            }
        }
        ensure!(
            words.len() <= 4096 && tags.len() + fragments.len() <= 8192,
            "LRC file too large"
        );
        fragments.extend(tags.into_iter().map(|t| (t, words.trim().to_string())));
    }
    let mut groups = BTreeMap::<i32, Vec<String>>::new();
    for (stamp, words) in fragments {
        let at = (((stamp - offset) * 60 + 500) / 1000).max(0) as i32;
        ensure!(at < MAX_TICKS, "Caption outside timeline");
        let g = groups.entry(at).or_default();
        if !words.is_empty() {
            g.push(words);
        }
    }
    let mut rows = groups.into_iter().peekable();
    let mut out = vec![];
    while let Some((first, words)) = rows.next() {
        if words.is_empty() {
            continue;
        }
        let last = rows.peek().map_or((first + 240).min(MAX_TICKS), |x| x.0) - 1;
        out.push(Cue {
            first,
            last,
            text: words.join("\n"),
        });
    }
    ensure!(
        !out.is_empty() && out.len() <= 4096,
        "Choose 1 to 4,096 lyric lines"
    );
    Ok(out)
}
pub fn from_file(path: &std::path::Path) -> Result<Vec<Cue>> {
    ensure!(path.metadata()?.len() <= 8_000_000, "Subtitle file too large");
    let text = std::fs::read_to_string(path)?;
    if path.extension().is_some_and(|v| v.eq_ignore_ascii_case("lrc")) {
        lrc(&text)
    } else {
        read(&text)
    }
}
pub fn encode(cues: &[Cue], kind: &str) -> Result<String> {
    let clean = cues
        .iter()
        .map(|c| Cue {
            first: c.first,
            last: c.last,
            text: c.text.replace('\u{200b}', "").replace('|', "\n"),
        })
        .collect::<Vec<_>>();
    let cues = clean.as_slice();
    ensure!(!cues.is_empty(), "No visible captions in this range");
    match kind {
        "vtt" | "srt" => Ok(write(cues, kind == "vtt")),
        "lrc" => {
            let stamp = |t: i32| {
                let cs = (i64::from(t) * 100 + 30) / 60;
                format!("[{:02}:{:02}.{:02}]", cs / 6000, cs / 100 % 60, cs % 100)
            };
            let mut buf = String::new();
            for (i, c) in cues.iter().enumerate() {
                buf.push_str(&stamp(c.first));
                buf.push_str(&c.text.lines().collect::<Vec<_>>().join(" "));
                buf.push('\n');
                if cues.get(i + 1).is_none_or(|v| v.first > c.last + 1) {
                    buf.push_str(&stamp(c.last + 1));
                    buf.push('\n');
                }
            }
            Ok(buf)
        }
        _ => anyhow::bail!("Use SRT, VTT or LRC"),
    }
}
pub fn visible(p: &Project, sc: &Source, first: i32, last: i32, children: bool) -> Result<Vec<Cue>> {
    fn gather(
        p: &Project,
        sc: &Source,
        children: bool,
        depth: usize,
        remaining: &mut usize,
    ) -> Result<Vec<Cue>> {
        ensure!(depth < 32, "Too many nested Scenes");
        let mut out = vec![];
        for row in sc
            .layers
            .iter()
            .filter(|x| x.kind == "text" && b(&x.meta, "caption") || children && x.kind == "scene")
        {
            *remaining = remaining
                .checked_sub(1)
                .context("Too many repeated layers for one export")?;
            let left = row.start.max(0);
            let right = row.end().min(sc.ticks);
            if right <= left {
                continue;
            }
            let mut edges = vec![left, right];
            if let Some(c) = row.prop(row.visibility()) {
                edges.extend(
                    c.track
                        .keys
                        .iter()
                        .map(|k| k.frame)
                        .filter(|t| *t > left && *t < right),
                );
            }
            edges.sort_unstable();
            edges.dedup();
            let mut runs: Vec<(i32, i32)> = vec![];
            for pair in edges.windows(2) {
                if row.visible(pair[0]) {
                    if let Some(current) = runs.last_mut()
                        && current.1 == pair[0]
                    {
                        current.1 = pair[1];
                    } else {
                        runs.push((pair[0], pair[1]));
                    }
                }
            }
            if runs.is_empty() {
                continue;
            }
            let mut append = |first: i32, last: i32, text: &str| -> Result<()> {
                if last >= first && !text.trim().is_empty() {
                    ensure!(out.len() < 32768, "Too many visible captions");
                    out.push(Cue {
                        first,
                        last,
                        text: text.replace('|', "\n"),
                    });
                }
                Ok(())
            };
            if row.kind == "text" {
                for (a, b) in runs {
                    append(a, b - 1, row.caption())?;
                }
            } else {
                let src = p.source(&row.source).context("Missing caption source")?;
                let child = gather(p, src, children, depth + 1, remaining)?;
                if child.is_empty() {
                    continue;
                }
                for (a, b) in runs {
                    if !row.repeat && row.speed == 1. && row.offset.fract() == 0. {
                        let origin = row.start.saturating_sub(row.offset as i32);
                        for c in &child {
                            append(
                                a.max(c.first.saturating_add(origin)),
                                (b - 1).min(c.last.saturating_add(origin)),
                                &c.text,
                            )?;
                        }
                    } else {
                        // Use exactly the same time mapping as picture playback.
                        let mut enter = std::collections::BTreeMap::new();
                        let mut exit = std::collections::BTreeMap::new();
                        for (i, c) in child.iter().enumerate() {
                            enter.entry(c.first).or_insert_with(Vec::new).push(i);
                            exit.entry(c.last + 1).or_insert_with(Vec::new).push(i);
                        }
                        let mut active = std::collections::BTreeMap::new();
                        let mut prev = -2;
                        for t in a..b {
                            let local = row.time(t, src.ticks);
                            if local == prev {
                                continue;
                            }
                            if local == prev + 1 {
                                if let Some(ids) = exit.get(&local) {
                                    for id in ids {
                                        if let Some(start) = active.remove(id) {
                                            append(start, t - 1, &child[*id].text)?;
                                        }
                                    }
                                }
                                if let Some(ids) = enter.get(&local) {
                                    for id in ids {
                                        active.insert(*id, t);
                                    }
                                }
                            } else {
                                *remaining = remaining
                                    .checked_sub(child.len())
                                    .context("Export a shorter part of this retimed Scene")?;
                                for (i, c) in child.iter().enumerate() {
                                    if (c.first..=c.last).contains(&local) {
                                        active.entry(i).or_insert(t);
                                    } else if let Some(start) = active.remove(&i) {
                                        append(start, t - 1, &c.text)?;
                                    }
                                }
                            }
                            prev = local;
                        }
                        for (i, start) in active {
                            append(start, b - 1, &child[i].text)?;
                        }
                    }
                }
            }
        }
        Ok(out)
    }
    let mut items = gather(p, sc, children, 0, &mut 8_000_000)?;
    items.retain_mut(|c| {
        c.first = c.first.max(first) - first;
        c.last = c.last.min(last) - first;
        c.first <= c.last
    });
    items.sort_by_key(|c| c.first);
    Ok(items)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_caption_timing_uses_inclusive_source_bounds() {
        use crate::scope::Scope;
        let mut view = Scope {
            source: "child".into(),
            clock: "main".into(),
            path: "main/title".into(),
            first: 120,
            last: 179,
            origin: 100,
            layers: vec!["title".into()],
        };
        let cue = |first, last| Cue {
            first,
            last,
            text: "words".into(),
        };
        assert_eq!(Timing::Project.place(&view, &cue(100, 123)), Some((20, 23)));
        assert_eq!(Timing::Project.place(&view, &cue(179, 180)), Some((79, 79)));
        assert_eq!(Timing::Project.place(&view, &cue(180, 188)), None);
        assert_eq!(Timing::Scene.place(&view, &cue(0, 20)), Some((20, 20)));
        assert_eq!(Timing::Playhead(58).place(&view, &cue(10, 42)), Some((68, 79)));
        assert_eq!(Timing::Playhead(58).place(&view, &cue(22, 58)), None);
        view.origin = -43;
        view.first = 0;
        assert_eq!(Timing::Project.place(&view, &cue(0, 23)), Some((43, 66)));
        assert_eq!(Timing::Scene.place(&view, &cue(0, 42)), None);
    }
    #[test]
    fn captions_roundtrip() -> Result<()> {
        let a = read("1\r\n00:00:01,500 --> 00:00:03,333\r\nTitle\r\nSubtitle\r\n")?;
        assert_eq!(a[0].first, 90);
        assert_eq!(a[0].last, 199);
        for q in [false, true] {
            assert_eq!(a, read(&write(&a, q))?);
        }
        Ok(())
    }
}
