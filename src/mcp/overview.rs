// SPDX-License-Identifier: MPL-2.0
//! Sparse timeline data for planning reviews. Reading never changes editor state.
use super::{scope::Scope, *};
use std::collections::{BTreeMap, BTreeSet};

fn compact(t: &str) -> String {
    t.chars().take(88).collect()
}
fn data_type(l: &Layer) -> &str {
    if l.effect() {
        "fx"
    } else if matches!(l.kind.as_str(), "set" | "audio" | "scene") {
        &l.kind
    } else if !s(&l.meta, "artKind").is_empty() {
        s(&l.meta, "artKind")
    } else {
        tracks::summary::kind(l)
    }
}
fn spread(n: usize, wanted: usize) -> impl Iterator<Item = usize> {
    let size = wanted.min(n);
    (0..size).map(move |i| {
        if size == 1 {
            n / 2
        } else {
            i * (n - 1) / (size - 1)
        }
    })
}
fn visit(p: &Project, q: Scope, rows: &mut Vec<Value>) -> Result<()> {
    let sc = p.source(&q.source).context("Invalid scene path")?;
    ensure!(
        rows.len() < 8192,
        "Too many nested placements. Read one scene at a time with scene_overview."
    );
    rows.push(json!({"id":q.path,"name":sc.name,"sourceId":sc.id,"clock":q.clock,"source":sc.id,"first":q.first,"last":q.last,"sourceIn":q.local(q.first),
        "sourceFrames":sc.ticks,"isSet":sc.is_set,"folders":sc.folders,"folderLayout":true,"hierarchyOrder":true,
        "beatGrid":sc.beats(),"description":s(&sc.meta,"description"),"frameWidth":sc.width,"frameHeight":sc.height,"followVideo":b(&sc.meta,"followVideo"),
        "targets":sc.layers.iter().filter(|l|!sc.is_set&&l.receives_fx()).map(|l|&l.id).collect::<Vec<_>>(),
        "feeds":sc.layers.iter().filter(|l|matches!(l.kind.as_str(),"output"|"camera")).map(|l|&l.id).collect::<Vec<_>>(),"groups":sc.layers.iter().map(|l|&l.id).collect::<Vec<_>>()}));
    let mut clips = sc
        .layers
        .iter()
        .filter(|l| l.kind == "scene" && q.range(l).is_some())
        .collect::<Vec<_>>();
    clips.sort_by_key(|l| l.start);
    for l in clips {
        if let Ok(child) = Scope::resolve(p, &format!("{}/{}", q.path, l.id)) {
            visit(p, child, rows)?;
        }
    }
    Ok(())
}
pub(super) fn scenes(e: &Editor) -> Result<Value> {
    let mut rows = vec![];
    let cur = Scope::current(e)?;
    if !crate::documents::pristine(&e.project) {
        let q = Scope::resolve(&e.project, &cur.clock)?;
        visit(&e.project, q, &mut rows)?;
    }
    Ok(
        json!({"current":cur.path,"editing":cur.path,"frame":cur.origin.saturating_add(e.focus.time),"sceneFrame":e.focus.time,"scenes":rows}),
    )
}
pub(super) fn sources(p: &Project) -> Value {
    let mut refs: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for a in &p.sources {
        for l in &a.layers {
            if !matches!(l.kind.as_str(), "scene" | "set") {
                continue;
            }
            refs.entry(&l.source).or_default().push(json!({"scene":a.id,"clock":a.id,"group":l.id,"first":l.start,"last":l.end()-1,
                "sourceIn":l.offset,"path":if l.kind=="set"{l.source.clone()}else{format!("{}/{}",a.id,l.id)}}));
        }
    }
    let hide_starter = crate::documents::pristine(p);
    let targets = p.duration_targets();
    let scenes=p.sources.iter().filter(|_|!hide_starter).map(|sc|{
        let fit=targets.get(sc.id.as_str());
        let [w,h]=if sc.is_set{[0,0]}else{sc.dimensions(p)};
        let mut data=json!({"id":sc.id,"source":sc.id,"sourceId":sc.id,"scene":sc.id,"name":sc.name,"isSet":sc.is_set,"kind":if sc.is_set{"set"}else{"scene"},
            "frames":sc.ticks,"duration":sc.ticks,"sourceFrames":sc.ticks,"first":0,"last":sc.ticks-1,"width":w,"height":h,"layers":sc.layers.len(),"objects":sc.layers.len().saturating_sub(1),
            "autoDuration":b(&sc.meta,"autoDuration"),"fitFrames":fit.map_or(0,|t|t.0),"fitReason":fit.map_or("No timed layers or keys",|t|t.1.as_str())});
        data["followsProject"]=json!(!sc.is_set&&sc.width==0);
        let clip=s(&sc.meta,"id");
        data["clips"]=if clip.is_empty()||clip==sc.id{json!([])}else{json!([clip])};
        data["placements"]=Value::Array(refs.remove(sc.id.as_str()).unwrap_or_default());data["instances"]=json!(arr(&data,"placements").iter().map(|r|s(r,"group")).collect::<Vec<_>>());data["uses"]=json!(arr(&data,"placements").len());data
    }).collect::<Vec<_>>();
    json!({"workspace":true,"sources":scenes,"folders":p.collections("scenes").into_iter().chain(p.collections("sets")).collect::<Vec<_>>(),"setFolders":p.collections("sets")})
}
#[derive(Default)]
struct Cue {
    changes: Vec<String>,
    more: u32,
}
impl Cue {
    fn add(&mut self, name: &str, action: &str) {
        if self.changes.len() < 3 {
            self.changes.push(format!("{} {action}", compact(name)))
        } else {
            self.more += 1
        }
    }
    fn json(&self, t: i32) -> Value {
        json!({"tick":t,"changes":self.changes,"more":self.more})
    }
}
fn row(p: &Project, sc: &Source, q: &Scope, l: &Layer, bounds: [i32; 2], peek: bool) -> Value {
    let at = q.local(bounds[0]);
    let mut row = json!({"group":l.id,"name":compact(&l.name),"kind":data_type(l),"space":l.space,
        "range":bounds,"enabled":l.visible(at),"hasAudio":crate::audio::has_audio(p,l)});
    let fields = l
        .order
        .iter()
        .filter(|k| l.prop(k).is_some_and(|p| !p.track.keys.is_empty()))
        .collect::<Vec<_>>();
    if !fields.is_empty() {
        row["animated"] = json!(fields.iter().take(5).collect::<Vec<_>>());
    }
    if fields.len() > 5 {
        row["moreProperties"] = json!(fields.len() - 5);
    }
    if b(&row, "hasAudio") {
        row["audio"] = json!(if l.f("mute", at, 0.) >= 0.5 {
            "muted"
        } else if b(crate::audio::settings(l), "guide") {
            "guide"
        } else {
            "linked"
        });
    }
    if b(&l.meta, "caption") {
        row["caption"] = json!(true);
    }
    if !arr(&l.meta, "pins").is_empty() {
        row["pins"] = json!(l.pins().iter().map(|p| &p.id).collect::<Vec<_>>());
    }
    if l.kind == "text" {
        row["words"] = json!(compact(l.caption()));
        row["text"] = json!(l.caption().replace('|', " ").chars().take(50).collect::<String>());
    }
    if l.effect() {
        row["target"] = json!(sc.effect_owner(l, at));
        row["effect"] = l.meta["effectType"].clone();
        row["fx"] = row["effect"].clone();
        row["appliesTo"] = row["target"].clone();
    }
    if !l.asset.is_empty() {
        row["asset"] = json!(l.asset);
    }
    if !l.source.is_empty() {
        row["source"] = json!(l.source);
    }
    if l.kind == "scene" {
        row["placement"] = json!(format!("{}/{}", q.path, l.id));
        row["sourceIn"] = json!(l.layer_time(at));
    }
    if peek
        && matches!(l.kind.as_str(), "scene" | "set")
        && let Some(child) = p.source(&l.source)
    {
        let sample = |tick: i32| {
            let local = q.local(tick);
            let phase = if child.is_set {
                l.f("phase", local, 0.).round() as i32
            } else {
                0
            };
            (l.time(local, child.ticks) + phase).rem_euclid(child.ticks.max(1))
        };
        let mut types = BTreeMap::<&str, usize>::new();
        for item in child.layers.iter().filter(|l| l.kind != "output") {
            *types.entry(data_type(item)).or_default() += 1;
        }
        row["inside"] = json!({"types":types,"loopTicks":child.ticks,"firstSample":sample(bounds[0]),"lastSample":sample(bounds[1]),"name":compact(&child.name),"layers":child.layers.len(),"ticks":child.ticks,"words":child.layers.iter().filter(|r|r.kind=="text").take(2).map(|r|compact(r.caption())).collect::<Vec<_>>()});
    }
    row
}
pub(super) fn digest(e: &Editor, a: &Value) -> Result<Value> {
    let stage = proposals::take(e, a)?;
    let doc = stage.map_or(&*e.project, |p| &p.project);
    let mut q = if !s(a, "source").is_empty() {
        Scope::resolve(doc, s(a, "source"))?
    } else if let Some(p) = stage {
        Scope::resolve(doc, &p.focus.location())?
    } else {
        Scope::current(e)?
    };
    let sc = doc.source(&q.source).context("Select a scene")?;
    let mode = match s(a, "mode") {
        "" => "overview",
        m => m,
    };
    let start = int(a, "first", q.first);
    let end = int(a, "last", q.last);
    ensure!(
        start >= q.first && end <= q.last && start <= end,
        "Range must fall within {}–{}",
        q.first,
        q.last
    );
    q.first = start;
    q.last = end;
    let max_page = if mode == "outline" { 32 } else { 18 };
    let offset = int(a, "offset", 0).max(0) as usize;
    let count = int(a, "count", if mode == "outline" { 32 } else { 8 });
    ensure!(
        (1..=max_page).contains(&count),
        "Choose a page size between 1 and {max_page}"
    );
    let count = count as usize;
    let group = s(a, "group");
    ensure!(
        group.is_empty() || sc.layer(group).is_some(),
        "Unknown group in this Scene"
    );
    let mut counts = BTreeMap::<&str, usize>::new();
    let mut events = BTreeMap::<i32, Cue>::new();
    let mut layers = vec![];
    let mut clips = vec![];
    let mut motion = vec![];
    let mut keys = 0usize;
    let mut animated = 0usize;
    for l in &sc.layers {
        if !group.is_empty() && l.id != group {
            continue;
        }
        let Some(bounds) = q.range(l) else { continue };
        let [a, b] = bounds;
        layers.push((l.as_ref(), bounds));
        *counts.entry(data_type(l)).or_default() += 1;
        if matches!(l.kind.as_str(), "video" | "scene") {
            clips.push((l.as_ref(), bounds));
        }
        if a > start || l.start.saturating_add(q.origin) == a {
            events.entry(a).or_default().add(&l.name, "starts");
        }
        if b < end {
            events.entry(b + 1).or_default().add(&l.name, "ends");
        }
        let lo = q.local(a);
        let hi = q.local(b);
        for (k, prop) in &l.props {
            let t = &prop.track;
            if t.keys.is_empty() {
                continue;
            }
            let i = t.keys.partition_point(|key| key.frame < lo);
            let j = t.keys.partition_point(|key| key.frame <= hi);
            if i == j && prop.at(lo) == prop.at(hi) {
                continue;
            }
            if mode == "animation" && animated >= offset && motion.len() < count {
                motion.push(json!({"group":l.id,"name":compact(&l.name),"channel":t.id,"property":k,"label":prop.label,
                    "keys":j-i,"curve":t.curve,"range":bounds,"samples":[prop.at(lo),prop.at(lo+(hi-lo)/2),prop.at(hi)]}));
            }
            keys += j - i;
            animated += 1;
            if k == l.visibility() || k == "source" || k == "scope" {
                for key in t.keys.iter().take(j).skip(i) {
                    events
                        .entry(key.frame.saturating_add(q.origin))
                        .or_default()
                        .add(&l.name, if key.value > 0.5 { "on" } else { "off" });
                }
            } else if i < j {
                if let Some(key) = t.keys.get(i) {
                    events
                        .entry(key.frame.saturating_add(q.origin))
                        .or_default()
                        .add(&l.name, "key");
                }
                if j - i > 1
                    && let Some(key) = t.keys.get(j - 1)
                {
                    events
                        .entry(key.frame.saturating_add(q.origin))
                        .or_default()
                        .add(&l.name, "key");
                }
            }
        }
    }
    let audio_joins = layers
        .iter()
        .filter(|(l, _)| {
            let Some(other) = sc.layer(s(crate::audio::settings(l), "next")) else {
                return false;
            };
            crate::audio::Join::between(doc, l, other).is_some_and(|j| {
                j.start.saturating_add(q.origin) <= end && j.end.saturating_add(q.origin) > start
            })
        })
        .count();
    let mut transitions = 0;
    for c in doc.cuts() {
        if c.first > end.saturating_sub(q.origin)
            || c.last < start.saturating_sub(q.origin)
            || !layers.iter().any(|(l, _)| c.includes(&l.id))
        {
            continue;
        }
        let t = c.first.saturating_add(q.origin).max(start);
        events.entry(t).or_default().add(&c.kind, "transition");
        transitions += 1;
    }
    let mut samples = BTreeSet::new();
    events.remove(&start);
    let cues = events.iter().collect::<Vec<_>>();
    let has_clips = !clips.is_empty();
    let (length, rows): (usize, Vec<Value>) = match mode {
        "outline" if has_clips => {
            clips.sort_by_key(|(_, b)| b[0]);
            let page = clips.iter().skip(offset).take(count).collect::<Vec<_>>();
            for i in spread(page.len(), 6) {
                let [a, b] = page[i].1;
                samples.insert(a + (b - a) / 2);
            }
            (clips.len(),page.into_iter().map(|(l,[a,b])|{
                let mut r=json!({"first":a,"last":b,"name":compact(&l.name),"group":l.id,"enabled":l.visible(q.local(*a))});
                if l.kind=="scene"{r["placement"]=json!(format!("{}/{}",q.path,l.id));}else{r["video"]=json!(l.id);}r
            }).collect())
        }
        "events" | "outline" => (
            cues.len(),
            cues.iter()
                .skip(offset)
                .take(count)
                .map(|(tick, c)| c.json(**tick))
                .collect(),
        ),
        "animation" => (animated, motion),
        "overview" | "layers" => {
            if mode == "overview" {
                layers.sort_by_key(|(l, b)| {
                    (
                        b[0],
                        !matches!(l.kind.as_str(), "scene" | "video"),
                        l.kind != "camera",
                        l.kind != "text",
                        !matches!(l.kind.as_str(), "audio" | "video" | "scene"),
                        l.kind == "output",
                    )
                });
                // Show the first and last starts, then bisect the largest
                // time gap. Keep ties stable, even under pagination.
                let mut times = layers.clone();
                times.dedup_by_key(|(_, b)| b[0]);
                if let Some(last) = times.len().checked_sub(1) {
                    let mut selected = vec![times[0]];
                    if last > 0 {
                        selected.push(times[last]);
                    }
                    let mut gaps = vec![(0, last)];
                    while selected.len() < 16 {
                        let Some((i, _)) = gaps
                            .iter()
                            .enumerate()
                            .filter(|&(_, &(a, b))| b - a >= 2)
                            .min_by_key(|&(_, &(a, b))| {
                                std::cmp::Reverse(times[b].1[0].abs_diff(times[a].1[0]))
                            })
                        else {
                            break;
                        };
                        let (a, b) = gaps.remove(i);
                        let center = i64::from(times[a].1[0]) + i64::from(times[b].1[0]);
                        let Some(mid) =
                            ((a + 1)..b).min_by_key(|&i| center.abs_diff(i64::from(times[i].1[0]) * 2))
                        else {
                            break;
                        };
                        selected.push(times[mid]);
                        gaps.extend([(a, mid), (mid, b)]);
                    }
                    let ids: BTreeSet<_> = selected.iter().map(|(l, _)| l.id.as_str()).collect();
                    selected.extend(layers.into_iter().filter(|(l, _)| !ids.contains(l.id.as_str())));
                    layers = selected;
                    let page_end = offset.saturating_add(count).min(layers.len());
                    if let Some(page) = layers.get_mut(offset..page_end) {
                        page.sort_by_key(|(_, b)| b[0]);
                    }
                }
            }
            (
                layers.len(),
                layers
                    .iter()
                    .skip(offset)
                    .take(count)
                    .map(|(l, b)| row(doc, sc, &q, l, *b, mode == "overview"))
                    .collect(),
            )
        }
        _ => bail!("Choose overview, layers, events, animation or outline"),
    };
    ensure!(offset <= length, "Offset past the last result");
    if samples.is_empty() {
        samples.extend(spread((end - start + 1) as usize, 6).map(|i| start + i as i32));
    }
    let mut review = json!({"source":q.path,"revision":e.revision,"frames":samples});
    if stage.is_some() {
        review["proposal"] = a["proposal"].clone();
    }
    let [w, h] = if sc.is_set { [0, 0] } else { sc.dimensions(doc) };
    let mut data = json!({"take":if stage.is_some(){"draft"}else{"original"},"mode":mode,"source":q.path,"scene":sc.id,"name":compact(&sc.name),"isSet":sc.is_set,
        "clock":if q.layers.is_empty(){"scene"}else{"placement"},"ticksPerSecond":60,"first":start,"last":end,"sourceIn":q.local(start),
        "width":w,"height":h,"counts":{"layers":layers.len(),"animation":animated,"keys":keys,"events":events.len(),"audioJoins":audio_joins,"types":counts,"transitions":transitions},
        "total":length,"rows":rows,"next":if offset+count<length{(offset+count)as i32}else{-1},
        "reviewTool":if sc.is_set{"review_set"}else{"review_scene"},"review":review});
    let beat = sc.beats();
    let positions = beat
        .ticks
        .iter()
        .map(|t| t.saturating_add(q.origin))
        .filter(|t| (start..=end).contains(t))
        .collect::<Vec<_>>();
    data["beats"] = json!({"count":positions.len(),"bpm":beat.bpm,"origin":beat.anchor.saturating_add(q.origin),"first":positions.first(),"last":positions.last()});
    if mode == "overview" {
        data["highlights"] = json!(
            spread(cues.len(), 6)
                .map(|i| cues[i].1.json(*cues[i].0))
                .collect::<Vec<_>>()
        );
    }
    if mode == "outline" {
        data["index"] = json!(if has_clips { "clips" } else { "events" });
    }
    if stage.is_some() {
        data["proposal"] = a["proposal"].clone();
    }
    Ok(data)
}

pub(super) fn find(e: &Editor, a: &Value) -> Result<Value> {
    let term = s(a, "content").trim().to_lowercase();
    ensure!(!term.is_empty(), "Enter a search term");
    let cur = Scope::current(e)?;
    let at = int(a, "frame", e.focus.time.saturating_add(cur.origin));
    let mut stack = vec![Scope::resolve(&e.project, &cur.clock)?];
    let mut seen = 0;
    let mut hits = Vec::<(i32, u32, Value)>::new();
    let mut total = 0;
    while let Some(q) = stack.pop() {
        seen += 1;
        ensure!(
            seen <= 8192,
            "Too many nested placements. Search one source at a time."
        );
        let sc = e.project.source(&q.source).context("Source removed")?;
        for l in &sc.layers {
            let Some([first, last]) = q.range(l) else {
                continue;
            };
            if l.kind == "scene"
                && let Ok(child) = Scope::resolve(&e.project, &format!("{}/{}", q.path, l.id))
            {
                stack.push(child);
            }
            let name = l.name.to_lowercase();
            let words = if l.kind == "text" { l.caption() } else { "" };
            let matches = |value: &str| value.to_lowercase().contains(&term);
            let score = if name == term || words.to_lowercase() == term {
                0
            } else if name.contains(&term) || matches(words) || matches(&l.id) {
                1
            } else if matches(&l.kind)
                || matches(s(&l.meta, "template"))
                || matches(s(&l.meta, "description"))
            {
                2
            } else {
                3
            };
            let channels = l
                .order
                .iter()
                .filter(|k| matches(k) || l.prop(k).is_some_and(|p| matches(&p.label)))
                .take(16)
                .map(|k| format!("{}.{k}", l.id))
                .collect::<Vec<_>>();
            if score == 3 && channels.is_empty() {
                continue;
            }
            let frame = at.clamp(first, last);
            let d = frame.abs_diff(at);
            total += 1;
            if hits.len() == 80 && hits.last().is_some_and(|v| (v.0, v.1) <= (score, d)) {
                continue;
            }
            let mut row = describe(l, q.local(frame));
            row["scene"] = json!(q.path);
            let best = channels
                .first()
                .and_then(|id| id.split_once('.').and_then(|(_, k)| l.prop(k)))
                .or_else(|| l.order.first().and_then(|k| l.prop(k)));
            row["channel"] = json!(best.map_or("", |p| p.track.id.as_str()));
            row["keyCount"] = json!(best.map_or(0, |p| p.track.keys.len()));
            row["label"] = json!(best.map_or("", |p| p.label.as_str()));
            row["value"] = json!(words);
            row["type"] = json!(tracks::summary::kind(l));
            row["sceneName"] = json!(sc.name);
            row["root"] = json!(l.id);
            row["frame"] = json!(frame);
            row["active"] = json!(at == frame);
            row["matching"] = json!(true);
            row["first"] = json!(first);
            row["last"] = json!(last);
            row["near"] = json!(frame);
            row["channels"] = json!(channels);
            row["text"] = json!(compact(words));
            let i = hits.partition_point(|v| (v.0, v.1) <= (score, d));
            hits.insert(i, (score, d, row));
            hits.truncate(80);
        }
    }
    Ok(
        json!({"query":s(a,"content"),"frame":at,"total":total,"results":hits.into_iter().map(|v|v.2).collect::<Vec<_>>()}),
    )
}
