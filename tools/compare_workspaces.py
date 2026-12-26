# SPDX-License-Identifier: MPL-2.0
"""Capture the same UI states from two local editors with their public MCP servers.
Use fresh, independent copies of the public demo. No preferences or input injection.
"""
import argparse
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path
from zipfile import ZipFile

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("source",type=Path)
    ap.add_argument("website",type=Path)
    ap.add_argument("build",type=Path)
    ap.add_argument("label",type=str)
    ap.add_argument("--plane",action="store_true")
    ap.add_argument("--controls",action="store_true")
    ap.add_argument("--preview",action="store_true")
    ap.add_argument("--review",action="store_true")
    ap.add_argument("--guides",action="store_true")
    ap.add_argument("--extended",action="store_true")
    ap.add_argument("--size",nargs=2,type=int,default=[1500,940])
    ap.add_argument("--themes",nargs="+",default=["dark","light"],choices=["dark","light"])
    args=ap.parse_args()
    if not (args.build/"Rekala Studio.exe").is_file():
        ap.error("This harness requires stage_checks.py. Use check_release.ps1 or --screenshot for a packaged build.")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    harness = workspace(args.build, args.source / "Tools/verify")
    from check_editing import wait_live
    dest=Path("work").resolve()/args.label
    dest.mkdir(parents=True,exist_ok=True)
    receipt=json.loads((args.website/"production/receipt.json").read_text(encoding="utf8"))
    source=receipt["sources"]["@first"]
    controls=receipt["layers"][source]
    clip=receipt["layers"][receipt["sources"]["@cut"]]["@shot0"]
    print(dest,flush=True)
    for theme in args.themes:
        scratch=Path(tempfile.mkdtemp(dir=dest,prefix="session-"))
        with ZipFile(args.website/"src/samples/Mixtape.zip") as z:
            z.extractall(scratch)
        # Both players here are test builds. Only the debug Rust build
        # supports the 0.9.9 harness's readiness and finish signals.
        class PlayerOptions:
            @staticmethod
            def Popen(argv,**kwargs):
                import subprocess
                return subprocess.Popen([*argv,"-studioTheme",theme],**kwargs)
        harness.subprocess=PlayerOptions()
        with harness.player(args.build.resolve(),scratch,False,project_name="Mixtape",dimensions=tuple(args.size)) as app:
            rev=app.context()["revision"]
            def save(view,at,prop,title=None,ref='@first'):
                app.call("open_view",view=view,frame=at)
                target,key=prop.split(".")
                controls=receipt["layers"][receipt["sources"][ref]]
                if view != "shot":
                    app.call("inspect_control",channel=controls["@"+target]+"."+key)
                if view=="scene":
                    app.call("set_editor_view",frame=at,mode="pose",eye=[2.84,1.11,-3.65],aim=[0,-.17,-1.37],roll=0)
                wait_live(app,25)
                time.sleep(1.25)
                image=app.call("capture_workspace")
                if image["frame"]!=at or image["revision"]!=rev or image.get("previewFrame",at)!=at:
                    raise ValueError(str(image)[:400])
                actual=Path(image["output"]).resolve()
                if not actual.is_relative_to(scratch): raise ValueError("Unexpected workspace")
                output=dest/(theme+"-"+(title or view)+".png")
                shutil.copyfile(actual,output)
                print(output.name,output.stat().st_size,flush=True)
            app.call("open_scene",scene="main")
            app.call("open_view",view="canvas",frame=0)
            app.call("open_scene",scene=clip)
            save("canvas",34,"deck.rz")
            if args.guides:
                for guide in ("safe","thirds","center","golden","tiktok","reels","shorts","combined"):
                    app.call("set_editor_view",frame=34,mode="guides",guide=guide,enabled=True)
                    ctx=app.context()
                    if ctx.get("canvasGuide")!=guide or not ctx.get("canvasGuides"):
                        raise ValueError("Guide missing: "+guide+" "+str({k:v for k,v in ctx.items() if "guide" in k.lower()})[:236])
                    save("canvas",34,"deck.rz",guide)
                app.call("set_editor_view",frame=34,mode="guides",guide="combined",enabled=False)
                ctx=app.context()
                assert not ctx.get("canvasGuides") and ctx.get("canvasGuide")=="combined"
                save("canvas",34,"deck.rz","clear")
                app.call("set_editor_view",frame=34,mode="canvas",zoom=1.65,panX=.16,panY=-.11)
                save("canvas",34,"deck.rz","zoom")
                ctx=app.context()
                for field, val in (("canvasPanX",.16),("canvasPanY",-.11),("canvasZoom",1.65)):
                    if abs(ctx[field]-val)>.001:
                        raise ValueError(f"Unexpected {field} {ctx[field]}")
                app.call("set_editor_view",frame=34,mode="canvas",zoom=1,panX=0,panY=0)
            save("scene",74,"lensA.x")
            if args.preview:
                save("shot",74,"lensA.x","preview")
                save("canvas",74,"lensA.x","back")
                app.call("open_scene",scene="main")
                app.call("propose_keys",title="Check preview framing",
                         keys=[dict(channel=clip+".scale", frame=74, value=.5)])
                app.call("apply_draft",action="keep")
                rev=app.context()["revision"]
                save("canvas",74,"shot0.scale","half","@cut")
                app.call("open_scene",scene=clip)
                save("canvas",74,"lensA.x","child")
                save("shot",74,"lensA.x","composed")
                print("Preview view",app.context().get("view"),flush=True)
                save("canvas",74,"lensA.x","returned")
            if args.controls:
                save("scene",74,"sun.intensity","sun")
                save("scene",74,"rim.intensity","rim")
                save("canvas",74,"lensA.x","output")
                save("scene",74,"deck.sizeX","size")
            if args.plane:
                app.call("set_editor_view",frame=74,mode="plane",enabled=True)
                save("scene",74,"kicker.x","plane")
                ctx=app.context()
                assert ctx["showCanvas"] and ctx["canvasDistance"]>0
                app.call("set_editor_view",frame=74,mode="plane",enabled=False)
            if args.extended:
                app.call("open_scene",scene="main")
                save("canvas",54,"shot0.scale","main","@cut")
                save("canvas",320,"music.gainDb","audio","@cut")
                app.call("open_view",view="canvas",frame=240)
                app.call("open_scene",scene=receipt["layers"][receipt["sources"]["@cut"]]["@shot2"])
                save("canvas",276,"line0.scale","type","@print")
                save("canvas",310,"line1.text","edit","@print")
            if args.review:
                app.call("open_scene",scene="main")
                app.call("open_view",view="canvas",frame=54)
                def wait_for(test):
                    end=time.monotonic()+28
                    while time.monotonic()<end:
                        ctx=app.context()
                        if test(ctx): return ctx
                        time.sleep(.1)
                    raise RuntimeError({k:ctx.get(k) for k in ("view","shotSource","preview","previewWidth","reviewEnabled","displayScene","displayFrame")})
                app.call("set_preview",revision=rev,mode="auto",quality="draft")
                wait_for(lambda c:c.get("reviewEnabled") and c["view"]=="canvas" and c["previewWidth"]<=640)
                app.call("preview_frame",revision=rev,frame=54,width=1280)
                def done(c):
                    status=app.call("job_status")
                    if status["state"]=="failed": raise RuntimeError(str(status)[:320])
                    return status["state"]=="done" and c["shotSource"]=="review"
                c=wait_for(done)
                assert c["previewWidth"]==1280 and c["view"]=="canvas"
                app.call("open_view",view="canvas",frame=55)
                wait_for(lambda c:c["shotSource"]=="live" and c["previewWidth"]<=640)
                app.call("open_view",view="canvas",frame=54)
                wait_for(lambda c:c["shotSource"]=="review" and c["previewWidth"]==1280)
                app.call("set_preview",revision=rev,mode="live")
                wait_for(lambda c:not c["reviewEnabled"] and c["view"]=="canvas" and c["shotSource"]=="live" and c["previewWidth"]<=640)
                app.call("set_preview",revision=rev,mode="auto")
                wait_for(lambda c:c["shotSource"]=="review")
                app.call("propose_keys",title="Invalidate still",keys=[dict(channel=clip+".scale", frame=54, value=.65)])
                app.call("apply_draft",action="keep")
                rev=app.context()["revision"]
                wait_for(lambda c:c["shotSource"]=="live" and c["previewWidth"]<=640)
                print("Review follows the same project, source, frame and mode",flush=True)
            assert app.context()["revision"]==rev
if __name__=="__main__":main()
