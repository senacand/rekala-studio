// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    audio::{self, Join, settings},
    clips::{self, MediaEdit},
};

pub(super) fn list(e: &Editor, a: &Value) -> Result<Value> {
    let p = &e.project;
    let sc = e.scene()?;
    let t = e.focus.time;
    let origin = scope::Scope::current(e)?.origin;
    let start = int(a, "offset", 0).max(0) as usize;
    let limit = int(a, "limit", 64).clamp(1, 128) as usize;
    let layers = sc.layers.iter().filter(|l| l.audio()).collect::<Vec<_>>();
    let transitions=layers.iter().filter_map(|l|{
        let m=settings(l);let r=sc.layer(s(m,"next"))?;let j=Join::between(p,l,r)?;
        Some(json!({"outgoing":l.id,"incoming":r.id,"kind":j.curve,"align":int(m,"align",0),
            "requested":int(m,"duration",0),"start":j.start,"duration":j.end-j.start,"dip":j.dip,"fallback":j.dip&&j.curve!="dip"}))
    }).collect::<Vec<_>>();
    let items=layers.iter().skip(start).take(limit).map(|l|{
        let m=settings(l);
        let kind=if l.kind=="audio"&&l.asset.is_empty(){"sceneAudio"}else{l.kind.as_str()};
        json!({"group":l.id,"name":l.name,"kind":kind,"asset":l.asset,"source":l.source,"stream":audio::stream(l),
            "streamCount":p.asset(&l.asset).map_or(0,clips::streams),"start":l.start,"duration":l.length,"mediaIn":l.offset,
            "speed":l.speed,"repeat":l.repeat,"ramp":l.ramp().map_or_else(||json!({"name":"","phase":0.,"span":0.,"points":[]}),|r|json!(r)),"sourceDuration":p.media_span(l),
            "hasAudio":audio::has_audio(p,l)&&(!matches!(kind,"scene"|"sceneAudio")||p.audible_source(&l.source,0)),
            "inRange":l.start<=t&&t<l.end(),"projectFirst":l.start+origin,"projectLast":l.end()-1+origin,
            "guide":b(m,"guide"),"solo":b(m,"solo"),"detached":b(m,"detached"),"linkedTo":s(m,"link"),
            "linkedAudio":layers.iter().filter(|k|s(settings(k),"link")==l.id).map(|k|&k.id).collect::<Vec<_>>(),
            "gainDb":l.v("gainDb",t,0.),"trimDb":l.v("trimDb",t,0.),"duckDb":l.v("duckDb",t,0.),"hasDucking":l.ducked(),"pan":l.v("pan",t,0.),
            "mute":l.v("mute",t,0.)>0.5,"locked":l.locked,"fadeIn":int(m,"fadeIn",0),"fadeOut":int(m,"fadeOut",0),
            "inCurve":s(m,"inCurve"),"outCurve":s(m,"outCurve")})
    }).collect::<Vec<_>>();
    Ok(
        json!({"clips":items,"transitions":transitions,"total":layers.len(),"next":if start+limit<layers.len(){(start+limit)as i64}else{-1},
        "guide":audio::guide(p,&e.focus).map(|(l,_)|&l.id),"scene":sc.id,"frame":t+origin,"localFrame":t,
        "solos":layers.iter().filter(|l|b(settings(l),"solo")).map(|l|&l.id).collect::<Vec<_>>(),"meters":if e.meters.is_null(){json!({"leftDbfs":-60.,"rightDbfs":-60.,"heldDbfs":-60.,"peakFrame":-1,"over":false,"playing":e.focus.playing})}else{e.meters.clone()},
        "curves":audio::CURVES.iter().map(|(id,_)|id).collect::<Vec<_>>(),"curveLabels":audio::CURVES.iter().map(|(_,name)|name).collect::<Vec<_>>() }),
    )
}
pub(super) fn edit(e: &mut Editor, a: &Value) -> Result<Value> {
    let op = s(a, "op");
    let action = s(a, "action");
    let id = group(e, a).to_owned();
    let enabled = b(a, "enabled");
    let asset = s(a, "asset");
    let stream = int(a, "stream", 0).max(0) as usize;
    let frame = int(a, "frame", e.focus.time);
    let first = int(a, if op == "edit_video" { "first" } else { "start" }, frame);
    let duration = int(a, "duration", 0);
    let title = match op {
        "edit_audio" => "Edit audio",
        "set_audio_transition" => "Audio transition",
        "set_soundtrack" => "Music guide",
        _ => "Edit video",
    };
    e.edit(title, |p, f, lib| {
        let sid = f.source.clone();
        let mut out = json!({"group":id});
        match op {
            "set_soundtrack" => {
                let audio = p.set_soundtrack(lib, asset, s(a, "mode") == "fit")?;
                out["group"] = json!(audio);
            }
            "set_audio_transition" => {
                p.sound_transition(
                    &sid,
                    s(a, "outgoing"),
                    s(a, "incoming"),
                    crate::clips::Fade {
                        kind: s(a, "kind"),
                        ticks: int(a, "duration", 30),
                        align: int(a, "align", 0),
                        overlap: b(a, "overlap"),
                    },
                )?;
            }
            "edit_audio" if action == "place" => {
                let layer = p.place_sound(
                    lib,
                    &sid,
                    asset,
                    crate::clips::AudioPlacement {
                        start: first,
                        offset: int(a, "sourceIn", 0),
                        length: duration,
                        stream,
                    },
                )?;
                f.select(vec![layer.clone()]);
                out["group"] = json!(layer);
            }
            "edit_audio" if action == "clear_solos" => p.source_mut(&sid)?.mix_flag("", "solo", false)?,
            "edit_audio" | "edit_video" => {
                let sc = p.source(&sid).context("Choose a Scene")?;
                let r = active_group(sc, &id)?;
                ensure!(
                    if op == "edit_audio" {
                        r.audio()
                    } else {
                        r.kind == "video"
                    },
                    "Choose a {} clip",
                    if op == "edit_video" { "video" } else { "sound" }
                );
                match action {
                    "split" => {
                        let ids = p.split(&sid, std::slice::from_ref(&id), frame)?;
                        out["group"] = json!(ids.first());
                        out["members"] = json!(ids);
                        f.select(ids);
                    }
                    "detach" | "extract_all" => {
                        let ids = p.detach(lib, &sid, &id, action == "extract_all", b(a, "linked"))?;
                        out["group"] = json!(ids.first());
                        out["members"] = json!(ids);
                        f.select(ids);
                    }
                    "clear_ducking" if op == "edit_audio" => {
                        p.source_mut(&sid)?.layer_mut(&id)?.clear_ducking()?
                    }
                    "guide" | "solo" | "restore" => p.source_mut(&sid)?.mix_flag(&id, action, enabled)?,
                    "link" | "unlink" => {
                        let ids = if a.get("members").is_some() {
                            members(a)?
                        } else {
                            vec![]
                        };
                        p.source_mut(&sid)?.link(&id, &ids, action == "link")?;
                    }
                    "stream" => p.choose_stream(&sid, &id, stream)?,
                    _ => {
                        let edit = match action {
                            "speed" => MediaEdit::Speed(n(a, "speed", 1.)),
                            "reverse" => MediaEdit::Reverse,
                            "loop" => MediaEdit::Repeat(b(a, "repeat")),
                            "timing" => MediaEdit::Timing {
                                first,
                                duration,
                                media_in: n(a, "mediaIn", 0.),
                                speed: n(a, "speed", 1.),
                                repeat: b(a, "repeat"),
                            },
                            "ramp" => MediaEdit::Ramp(a.clone()),
                            "move" => MediaEdit::Move(first),
                            "trim" => MediaEdit::Trim(first, duration),
                            "reset" => MediaEdit::Reset,
                            "freeze" => MediaEdit::Freeze(frame, if duration == 0 { 60 } else { duration }),
                            "resume" => MediaEdit::Resume(frame),
                            _ => bail!("Unknown clip edit"),
                        };
                        p.media_edit(&sid, &id, edit)?;
                    }
                }
            }
            _ => bail!("Unknown audio operation"),
        }
        Ok(out)
    })
}
