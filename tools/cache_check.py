# SPDX-License-Identifier: MPL-2.0
"""Black box. Use the published assistant skill against a new project in the desktop build."""
import argparse, json, sys, time, wave, struct, math, base64
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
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
        def write(tool,**kw):return session.client.call(tool,dict(revision=session.context()["revision"],**kw))
        def read(tool,**kw):return session.client.call(tool,kw)
        def obj(kind):return write("create_object",kind=kind)["group"]
        if not read("list_scene_sources")["sources"]:
            scene=write("edit_scene_source",action="create",name="Title shot",duration=360)["source"]
            write("open_scene",scene=scene)
        title=write("edit_text_style",frame=0,action="add",source="punch",content="Follow the movement")["group"]
        for key,u,v in [("origin",0.13,0.5),("tip",0.8,0.5)]:
            write("edit_puppet",action="add",group=title,pin=key,points=[u,v])
        for frame,v in [(0,.5),(59,.1),(119,.5)]:
            write("edit_puppet",action="key",group=title,pin="tip",points=[.8,v],frame=frame)
        write("edit_puppet",group=title,pin="tip",action="rename",name="Corner")
        ctx=read("get_context")
        pin=write("edit_pin",action="add",frame=ctx["frame"],content="Review pose")["group"]
        write("edit_pin",action="rename",group=pin,content="Review title")
        assert any(m["id"]==pin and m["note"]=="Review title" for m in read("get_context")["marks"])
        write("navigate_timeline",action="range",first=12,last=68)
        ctx=read("get_context")
        assert (ctx["timelineFirst"],ctx["timelineLast"])==(12,68),(ctx["timelineFirst"],ctx["timelineLast"])
        ch=title+".pin_tip_y"
        write("navigate_timeline",action="pin",channel=ch)
        assert ch in read("get_context")["pinnedProperties"]
        write("navigate_timeline",action="unpin",channel=ch)
        write("navigate_timeline",action="fit")
        write("edit_pin",action="delete",group=pin)
        print("Puppet binding, keying, review note, timeline range and control pinning OK",flush=True)
        write("preview_cache",action="idle_off")
        write("preview_cache",action="disk_4")
        session.context()
        read("open_view",view="canvas",frame=0)
        write("preview_cache",action="start",frame=0)
        begin=time.monotonic()
        fields=("gpuRanges","diskRanges","frameCacheLimit","preRendering","framesAhead","diskPreviewHits","previewDiskBytes")
        for i in range(260):
            ctx=read("get_context")
            if not ctx["preRendering"]:break
            time.sleep(.08)
        print("Manual preview",round(time.monotonic()-begin,2),"seconds",{k:ctx[k] for k in fields},flush=True)
        assert not ctx["preRendering"] and ctx["diskRanges"] and ctx["diskRanges"][-1]["last"]>=220
        tick=ctx["diskRanges"][0]["first"]+5
        session.context()
        read("open_view",view="canvas",frame=tick)
        for i in range(24):
            ctx=read("get_context")
            if ctx["diskPreviewHits"]>0:break
            time.sleep(.04)
        assert ctx["diskPreviewHits"]>0,{k:ctx[k] for k in fields}
        write("preview_cache",action="clear")
        ctx=read("get_context")
        assert ctx["previewDiskBytes"]==0 and ctx["diskRanges"]==[]
        print("Spool seek, read and eviction OK",flush=True)
if __name__=="__main__":main()
