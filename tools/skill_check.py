# SPDX-License-Identifier: MPL-2.0
"""Black box. Use the published assistant skill against a new project in the desktop build."""
import argparse, json, sys, time, wave, struct, math, base64
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec

def check_guide_images(session, root, private_media, write, complete, sid):
    """Review guides on a real Scene and verify that the live viewer stays put."""
    from PIL import Image, ImageChops
    before=session.context()
    support=set(before["reviewGuides"])
    for tool in ("review_scene","review_set","preview_frame"):
        options=session.schemas[tool]["properties"]["guide"]["enum"]
        assert set(options)==support | {"off","current"}
    assert "guide" not in session.schemas["render_range"]["properties"]
    def shot(**options):
        return session._review("review_scene", dict(source=sid,frame=25,**options))
    chosen=shot(guide="current")
    assert chosen["guide"]==before["canvasGuide"], chosen
    social=shot(guide="shorts")
    assert social["guideEstimated"] and len(social["guidePolygon"])==6, social
    (root/"shorts.jpg").write_bytes(private_media(social["output"]).read_bytes())
    pair=session._review("review_scene", dict(baseline=social["reviewId"]))
    assert pair["guide"]=="shorts" and pair["guidePolygon"]==social["guidePolygon"],pair
    assert pair["beforeTake"]=="baseline" and pair["frames"]==[25]
    (root/"guide-pair.jpg").write_bytes(private_media(pair["output"]).read_bytes())
    def png(**opts):
        job=complete(write("preview_frame",source=sid,frame=25,width=960,**opts))
        assert job["guide"]==opts.get("guide","off"),job
        with Image.open(job["output"]) as image:
            return image.convert("RGB")
    clean=png()
    guided=png(guide="thirds")
    clean_after=png(guide="off")
    assert ImageChops.difference(clean,clean_after).getbbox() is None
    diff=ImageChops.difference(clean,guided)
    assert diff.crop((319,0,322,160)).getbbox()
    assert diff.crop((25,25,300,155)).getbbox() is None
    after=session.context()
    for key in ("frame","revision","canvasGuide","canvasGuides","group","view","scene"):
        assert before[key]==after[key], (key,before[key],after[key])
    print("Selected guide, social mask, baseline, PNG pixels and unchanged workspace OK.",flush=True)


def check_motion_blur(session, root, private_media, write, complete):
    """Discover, animate and export an effect through the bundled stdio API."""
    catalog = session.client.call("list_effects", {"kind": "motionBlur"})
    definition, = catalog["effects"]
    params = {p["id"]: p for p in definition["parameters"]}
    assert set(params) == {"strength", "shutter", "samples", "direction"}
    assert params["direction"]["choices"] == ["Both","Backward","Forward"]
    assert params["shutter"]["display"] == "percent" and params["shutter"]["max"] == 360
    assert [p["value"] for p in params["samples"]["presets"]] == [8,16,32]
    text = {
        "new": "title", "name": "Title", "kind": "text", "text": "MOTION",
        "values": {"height": 0.38, "width": 1.65, "weight": 900, "r": 1, "g": 0.78, "b": 0.36},
        "keys": {"x": [[0, -0.8], [6, -0.8], [18, 0.8], [30, 0.8], [42, -0.8], [59, -0.8]]},
        "curves": {"x": "linear"}
    }
    shutter = {
        "new": "trail", "kind": "motionBlur",
        "values": {"scope": "@title", "samples": 20, "shutter": 270},
        "keys": {"strength": [[0, 0], [6, 1], [42, 1], [50, 0]], "direction": [[0, 1], [30, 0]]}
    }
    source = {
        "new": "sample", "name": "Motion test", "duration": 60, "width": 1280, "height": 720,
        "output": {"values": {"r": 0.08, "g": 0.08, "b": 0.18}},
        "layers": [text], "effects": [shutter]
    }
    snapshot = session.read()
    plan = session.edit(snapshot, action="preview", scenes=[source])
    sid = plan["created"]["sources"]["@sample"]
    ticks = [0, 12, 25, 36, 56]
    sheet = session.inspect(plan, source=sid, frames=ticks)
    assert sheet["frames"] == ticks and not sheet["warnings"], sheet
    (root/"motion.jpg").write_bytes(private_media(sheet["output"]).read_bytes())
    guided=session.inspect(plan,source=sid,frames=ticks,guide="thirds")
    assert sheet["guide"]=="off" and guided["guide"]=="thirds" and guided["frames"]==ticks
    (root/"motion-guides.jpg").write_bytes(private_media(guided["output"]).read_bytes())
    session.finish(plan, action="apply")
    def lookup():
        return next((s for s in session.read(mode="full")["document"]["scenes"]
                     if s["source"] == sid), None)
    scene = lookup()
    effect, = scene["effects"]
    assert effect["kind"] == "motionBlur" and len(effect["keys"]["strength"]) == 4, effect
    assert effect["values"]["shutter"] == 270 and effect["values"]["samples"] == 20, effect
    assert len(effect["keys"]["direction"]) == 2, effect
    check_guide_images(session, root, private_media, write, complete, sid)
    job = complete(write("render_range", source=sid, first=0, last=59, width=960, fps=60))
    assert job["done"] == 60 and "guide" not in job, job
    write("history", action="undo")
    assert lookup() is None
    print("Motion blur discovery, keyed preview, apply, 60 frames and undo OK.", flush=True)


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("project",type=Path);parser.add_argument("runtime",type=Path)
    parser.add_argument("--skill",type=Path,default=Path.home()/".codex/skills/rekala-studio")
    parser.add_argument("--visual",action="store_true")
    opts=parser.parse_args();root=opts.project.resolve();runtime=opts.runtime.resolve()
    spec=spec_from_file_location("duet",opts.skill/"examples/duet/preview.py")
    demo=module_from_spec(spec);spec.loader.exec_module(demo)
    with demo.Session(root,runtime=runtime) as session:
        print(len(session.schemas),"tools;",session.start["revision"],session.start["title"],flush=True)
        assert not (root/".mvstudio-link").exists()
        def private_media(value):
            path = Path(value).resolve(strict=True)
            assert path.is_file() and not path.is_relative_to(root), path
            assert not (root/".mvstudio-reviews").exists()
            return path
        assert "export_document" in session.schemas
        for name in ("read_project", "read_scene"):
            assert "file" not in session.schemas[name]["properties"]
            session.client.call(name,{})
            session.client.call(name,{})
        assert not (root/"Scene Edits").exists()
        payload=demo.build(session)
        assert payload["proposal"] and payload["created"]["sources"]["@bounce"]
        token=payload["proposal"]
        snap=session.read(mode="full",proposal=token,file=True)
        assert len(snap["document"]["scenes"])==3 and len(snap["document"]["sets"])==1
        assert len(list((root/"Scene Edits").glob("*.json"))) == 2
        assert not (root/".mvstudio-link").exists()
        assert not session.read()["document"]["scenes"]
        print("Preview validated. No live edits.",flush=True)
        if opts.visual:
            review=session.inspect(payload,frames=[0,30,119,120,150,239])
            print("Review",review["output"],flush=True)
            private_media(review["output"])
            assert not review["warnings"]
            assert review["frames"]==[0,30,119,120,150,239]
            (root/"staged.jpg").write_bytes(Path(review["output"]).read_bytes())
        result=session.finish(payload,action="apply")
        assert result["revision"]>payload["revision"]
        print("Applied",result["revision"],flush=True)
        def write(tool,**kw):
            return session.client.call(tool,dict(revision=session.context()["revision"],**kw))
        def test_read():
            d=session.read(mode="full")
            assert len(d["document"]["scenes"])==3 and len(d["document"]["sets"])==1
            return d
        test_read()
        write("history",action="undo")
        assert not session.read()["document"]["scenes"]
        write("history",action="redo")
        after=test_read()
        print("Undo + redo OK.",flush=True)
        def call(tool,**kw):return session.client.call(tool,kw)
        outline=call("scene_overview",mode="outline",source="main")
        assert outline["total"]==2 and outline["reviewTool"]=="review_scene",outline
        path=outline["rows"][1]["placement"]
        assert any(x["id"]==path for x in call("list_scenes")["scenes"])
        page=call("scene_overview",source=path,mode="layers")
        assert (page["first"],page["last"],page["sourceIn"])==(120,239,0),page
        motion=call("scene_overview",source=path,mode="animation")
        assert motion["total"]>0 and motion["rows"][0]["keys"]>0,motion
        print("Outline, placement paths and motion summary OK.",flush=True)
        def complete(status):
            for _ in range(220):
                if not status["running"]:break
                time.sleep(.12);status=call("job_status")
            assert status["state"]=="done" and not status["error"] and Path(status["output"]).is_file(),status
            return status
        if opts.visual:
            check=call(outline["reviewTool"],**outline["review"])
            assert check["frames"]==[59,179],check
            snap=write("capture_workspace")
            private_media(snap["path"])
            (root/"interface.png").write_bytes(Path(snap["path"]).read_bytes())
            complete(write("preview_frame",source=path,frame=140,width=960))
            print("Workspace and nested preview saved.",flush=True)
        src=after['document']['sets'][0]
        read=session.client.call('read_scene',dict(source=src["source"]))
        body={k:read["document"][k] for k in ("source","base","version")}
        ball=next(l for l in src['layers'] if l['name']=="Ball")
        body["layers"]=[{"id":ball["id"],"values":{"r":0.15,"g":0.84,"b":0.78}}]
        change=write("propose_scene",document=body,title="Teal ball")
        assert change["proposal"] and change["reviewTool"]=="review_set"
        if opts.visual:
            view=session.client.call("review_set",dict(source=src["source"],frames=[0,15,30],eye=[0,1.1,-4.2],aim=[0,1.1,0],fov=38,guide="center"))
            compare=session.client.call("review_set",dict(proposal=change["proposal"],baseline=view["reviewId"]))
            assert compare["frames"]==[0,15,30] and compare["state"]=="done"
            assert view["guide"]==compare["guide"]=="center"
            (root/"compare.jpg").write_bytes(private_media(compare["output"]).read_bytes())
            print("Set angle and before/after OK.",flush=True)
        write("apply_scene",proposal=change["proposal"],action="discard")
        live=test_read()
        assert live["document"]==after["document"]
        if opts.visual:
            with wave.open(str(root/"cue.wav"),"wb") as wav:
                wav.setparams((2,2,48000,0,"NONE",""))
                wav.writeframes(b"".join(struct.pack("<hh",round(8200*math.sin(2*math.pi*440*i/48000)),0) for i in range(96000)))
            track=session.edit(live,action="preview",assets={"tone":"cue.wav"},scenes=[dict(source="main",layers=[dict(new="cue",kind="audio",asset="@tone",keys={"gainDb":[[0,0],[60,-18]]})])])
            reply=session.client.rpc("tools/call",{"name":"review_audio","arguments":dict(proposal=track["proposal"],source="main",first=0,last=89,delivery="inline")})
            d=json.loads(reply["content"][0]["text"]);assert d["ok"],d
            audio=base64.b64decode(reply["content"][1]["data"],validate=True)
            assert audio[:4]==b"RIFF" and len(audio)==90*3200+44
            assert -13<d["peakDbfs"]<-11 and d["rmsDbfs"][0]-d["rmsDbfs"][-1]>17,d
            saved=call("review_audio",proposal=track["proposal"],source="main",first=0,last=89,delivery="file")
            assert private_media(saved["path"]).read_bytes() == audio
            print("Reviews, workspace PNG and WAV stayed outside the project.",flush=True)
            print("WAV validated, measured fade",round(d["rmsDbfs"][0]-d["rmsDbfs"][-1],2),"dB",flush=True)
            session.finish(track,action="apply")
            wide=outline["rows"][0]["placement"]
            kid=call("scene_overview",source=wide)["scene"]
            cue=next(x["asset"] for x in call("scene_overview",source="main",mode="layers")["rows"] if x["kind"]=="audio")
            nested=session.edit(test_read(),action="preview",scenes=[dict(source=kid,layers=[dict(new="nestedCue",kind="audio",asset=cue,values={"gainDb":-8})])])
            session.finish(nested,action="apply")
            job=complete(write("render_range",source=wide,first=12,last=71,width=960,fps=29.97,stems=True))
            assert job["done"]==30 and 12<=job["audioPeakFrame"]<=71,job
            tracks=sorted(Path(job["stemsPath"]).glob('*.wav'))
            assert len(tracks)==3,tracks
            def decode(p):
                raw=p.read_bytes()
                start=raw.index(b'data')+8
                assert len(raw)-start==48000*8
                return [f[0] for f in struct.iter_unpack("<f",raw[start:])]
            mix,dry,child=map(decode,tracks)
            assert max(map(abs,dry))>.05 and max(map(abs,child))>.05
            assert max(abs(a-b-c) for a,b,c in zip(mix,dry,child))<.000001
            print("Nested audio + 2 stems = mix, 48000 samples, encoder",job["encoder"],flush=True)
            write("open_scene",scene="main")
            clips=call("list_audio")["clips"]
            placement=next(x for x in clips if x["source"]==kid)
            assert placement["hasAudio"]
            who=placement["group"]
            separated=write("edit_audio",action="detach",group=who,linked=True,frame=0)["members"][0]
            clips=call("list_audio")["clips"]
            assert any(x["group"]==separated and x["linkedTo"]==who and x["kind"]=="sceneAudio" for x in clips),clips
            assert next(x["detached"] for x in clips if x["group"]==who)
            write("edit_audio",action="unlink",group=separated,frame=0)
            write("edit_audio",action="solo",group=separated,frame=0,enabled=True)
            assert call("list_audio")["solos"]==[separated]
            write("edit_audio",action="clear_solos",frame=0)
            write("set_audio_transition",kind="smooth",incoming=separated,frame=0,duration=10)
            clips=call("list_audio")["clips"]
            assert any(x["group"]==separated and x["fadeIn"]==10 for x in clips)
            write("edit_audio",action="restore",group=who,frame=0)
            extra=write("edit_audio",action="place",asset=cue,frame=0,start=120,duration=60)["group"]
            write("set_audio_transition",kind="power",outgoing=separated,incoming=extra,frame=0,duration=10,overlap=True)
            clips=call("list_audio")
            assert any(not j["dip"] and j["duration"]==10 for j in clips["transitions"]),clips
            write("edit_audio",action="ramp",mode="rush",group=extra,frame=0)
            write("edit_audio",action="reverse",group=extra,frame=0)
            write("edit_audio",action="split",group=extra,frame=145)
            print("Detached nested mix, link / solo / restore, overlap, real crossfade and speed ramp OK",flush=True)
            write("edit_beats",action="grid",bpm=120,frame=0)
            found=call("list_beats")
            assert found["frames"][:4]==[0,30,60,90],found
            write("edit_beats",action="remove",frame=30)
            assert 30 not in call("list_beats")["frames"]
            def scan(**args):
                data=call("analyze_audio",**args)
                for _ in range(100):
                    if data["state"]=="done":return data
                    time.sleep(.06)
                    data=call("analyze_audio",reviewId=data["reviewId"])
                raise TimeoutError(data)
            measure=scan(action="peak",group=separated,targetDb=-5)
            assert measure["inRange"] and abs(measure["targetDb"]-measure["peakDb"]-measure["deltaDb"])<.001,measure
            write("edit_audio",action="level",group=separated,reviewId=measure["reviewId"],frame=0)
            assert abs(scan(action="peak",group=separated)["peakDb"]+5)<.01
            duck=scan(action="duck",group=separated,source=next(x["group"] for x in clips["clips"] if x["asset"]==cue and x["group"]!=extra and x["start"]==0))
            assert duck["keyCount"]>=2 and duck["regions"]>0,duck
            write("edit_audio",action="level",group=separated,reviewId=duck["reviewId"],frame=0)
            def mixed_clip():
                return next(x for x in call("list_audio")["clips"] if x["group"]==separated)
            prior=mixed_clip()
            assert prior["hasDucking"]
            write("edit_audio",action="clear_ducking",group=separated,frame=0)
            clean=mixed_clip()
            assert not clean["hasDucking"] and clean["duckDb"]==0
            assert (prior["gainDb"],prior["trimDb"])==(clean["gainDb"],clean["trimDb"])
            write("history",action="undo")
            assert mixed_clip()["hasDucking"]
            print("Applied a 120 BPM grid, adjusted mix to -5 dBFS, removed and restored ducking",flush=True)
            check_motion_blur(session, root, private_media, write, complete)
        write("save_project")
        print("Source preview, discard and save OK.",flush=True)
if __name__=="__main__":main()
