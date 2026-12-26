# SPDX-License-Identifier: MPL-2.0
"""Run legacy fixtures from a separate checkout. The optional wgpu_ prefix
uses a Rust-specific readiness check for tests which insist on 'unity' as the
backend. A scratch copy of the old test launcher waits for the new private
connection and routes explicit file requests to export_document. The original
checkout, fixture data, assertions, and editor replies are left untouched.
"""
import os, runpy, sys, traceback, time, tempfile, contextlib, importlib.util, json
from pathlib import Path

def ready_wgpu(s, at, after=0, minimum_loads=0):
    until=time.monotonic()+25
    while time.monotonic()<until:
        c=s.context()
        assert not c['previewError'], c['previewError']
        if (c['frame']==c['previewFrame']==c['shotFrame']==at and c['preview']=='live'
            and c['revision']==c['shotRevision'] and c['shotUpdates']>=after and c['assetLoads']>=minimum_loads):
            assert c['previewBackend']=='wgpu' and c['extensionCalls']==0, 'Unexpected renderer or script'
            return c
        time.sleep(.03)
    raise TimeoutError({k:c.get(k) for k in ('frame','preview','previewFrame','shotFrame','shotUpdates','assetLoads')})

def run_fixture(key,build,scratch,extra):
    native=key.startswith("wgpu_")
    if native:
        print("Readiness adapter checking wgpu instead of Unity",flush=True)
        key=key.removeprefix("wgpu_")
        import check_unity
        before=check_unity.ready
        for module,obj in list(sys.modules.items()):
            if module.startswith("check_") and getattr(obj,"ready",None) is before:
                obj.ready=ready_wgpu
    try:
        if key=="unity":extra=[None]
        if key=="puppet_skill":
            # The reference moved from the Manual to the Scene document page.
            # Feed the updated documentation layout into the original test.
            skill,docs=extra
            mirror=scratch/"doc-layout"
            (mirror/"content").mkdir(parents=True)
            (mirror/"dist/downloads").mkdir(parents=True)
            import shutil
            shutil.copyfile(docs/"content/scene-documents.md",mirror/"content/declarative.md")
            shutil.copyfile(docs/"dist/downloads/Wildflowers.rekalapackage",mirror/"dist/downloads/Wildflowers.rekalapackage")
            importlib.import_module("check_puppet_skill").run(build,scratch,skill,mirror)
        elif key=="appearance":
            w=importlib.import_module("check_workspace")
            folder=Path(tempfile.mkdtemp(prefix='themes-',dir=scratch))
            print(folder,flush=True)
            with w.player(build,folder,True) as client:
                importlib.import_module("check_appearance").verify(client,folder)
        elif key=="audio_playback":
            importlib.import_module("check_audio_playback").verify(build,scratch)
        elif key in ("editor","workspace"):
            suite=Path(importlib.util.find_spec("check_"+key).origin)
            previous=sys.argv
            try:
                sys.argv=[str(suite),str(build),str(scratch)]
                runpy.run_path(str(suite),run_name="__main__")
            finally:
                sys.argv=previous
        elif key=="portable":
            previous=os.environ.get('PATH','')
            try:
                os.environ["PATH"]=os.path.join(os.environ["SystemRoot"],"System32")
                importlib.import_module("check_portable").test(build,scratch)
            finally:
                os.environ["PATH"]=previous
        elif key in ("playback","play_roll"):
            fixture=importlib.import_module("check_playback")
            folder=fixture.build_edit(build,scratch)
            if key=="playback":
                fixture.measure(build,folder,"base",[])
                fixture.measure(build,folder,"traverse",["-studioTraverse","540"])
            else:
                for preset,mode,prefix in [('standard',0,0),('standard',1,90),('standard',1,0),('draft',1,0)]:
                    fixture.measure(build,folder,f'roll-{preset}{mode}-{prefix}',[
                        '-studioView','canvas','-studioTraverse','480','-studioRolling',str(mode),
                        '-studioWarmTicks',str(prefix),'-studioQuality',preset])
        elif key=="playback_seek":
            suite=importlib.import_module("check_playback")
            suite.seek(build,suite.build_edit(build,scratch))
        elif key in ("dawn","edits"):
            getattr(importlib.import_module("check_review"),key)(build,scratch)
        else:
            importlib.import_module("check_"+key).run(build,scratch,*extra)
    finally:
        if native:
            check_unity.ready=before
            for module in list(sys.modules):
                obj=sys.modules.get(module)
                if module.startswith("check_") and getattr(obj,"ready",None) is ready_wgpu:
                    obj.ready=before

# Stable list of paired editor workflows. The tests use the same input projects,
# image assertions and document checks as the original editor.
SUITE = """
    audio_links audio_pages audio_transitions beats wgpu_cache wgpu_camera_alpha canvas_crop
    captions curves cut_alpha cuttrack declarative display editing
    envelope examples follow grade joins lettering levels
    lut main multiaudio nesting overview package_media packages
    packs planes wgpu_pose preview_volume project_document puppet recipe
    rolling wgpu_scene_animation scene_edits scene_export scene_media sets soundtrack
    speed styles texture tracking viewport weather words
    wgpu_unity dawn edits playback_seek appearance workspace editor
    portable document_skill project_skill puppet_skill duet scene_file project_look
    wgpu_materials large_overview audio_playback playback play_roll
""".split()


def main():
    import argparse
    here=Path(__file__).resolve().parents[1]
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original",type=Path)
    parser.add_argument("checks",nargs="*")
    parser.add_argument("--build",type=Path,default=here/"work"/"Studio2")
    parser.add_argument("--suite",action="store_true",help="Run all shared editor checks")
    parser.add_argument("--overview-project", type=Path, help="Input .rekala for the large_overview fixture")
    args=parser.parse_args()
    if args.suite and args.checks:
        parser.error("Choose --suite or one or more specific checks")
    names=SUITE if args.suite else args.checks
    if not names or any(not name.replace('_','').isalnum() for name in names):
        parser.error("Name at least one check or choose --suite")
    if "large_overview" in names and (not args.overview_project or not args.overview_project.is_file()):
        parser.error("The large_overview fixture requires --overview-project PATH to a test .rekala file.")
    build=args.build.resolve(strict=True)
    if not (build/"Rekala Studio.exe").is_file():
        parser.error("Use a test build from tools/stage_checks.py")
    if (build / "SHA256SUMS.txt").is_file() and (build / "Runtime/Tools/Looks/validate_shader.exe").is_file():
        parser.error("The Windows package omits the -batchmode test interface. Stage a debug build with "
                     "tools/stage_checks.py or test the packaged app with tools/check_release.ps1.")
    samples = {"display": "Dusk-FM.rekalascene", "package_media": "ReviewSans.ttf", "puppet_skill": "Wildflowers.rekalapackage"}
    missing = [asset for case, asset in samples.items() if case in names and not (build / "Guide" / asset).is_file()]
    if missing:
        parser.error("Missing legacy test files in Guide: " + ", ".join(missing) +
                     ". Check the sibling rekala-studio-docs downloads and rerun tools/stage_checks.py.")
    (here/"work").mkdir(exist_ok=True)
    scratch=Path(tempfile.mkdtemp(dir=here/"work",prefix="parity-"))
    original=args.original.resolve(strict=True)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    workspace(build, original / "Tools/verify", scratch)
    if "project_skill" in names:
        # The original assertion compares executable example code in the
        # downloaded archive to the version of the skill being tested.
        importlib.import_module("check_project_skill").repo = here/"skills/rekala-studio"
    print(scratch,flush=True)
    results={}
    for key in names:
        started=time.monotonic()
        detail=scratch/(key+".log")
        with detail.open("w",encoding="utf-8",errors="backslashreplace") as file:
            with contextlib.redirect_stdout(file),contextlib.redirect_stderr(file):
                try:
                    extra=[]
                    if key=="packs":extra=[False]
                    elif key in ("document_skill","project_skill"):
                        extra=[here.parent/"rekala-studio-docs/dist/downloads/rekala-studio-skill.zip"]
                    else:
                        docs=here.parent/"rekala-studio-docs"
                        downloads=docs/"dist"/"downloads"
                        if key=="puppet_skill":extra=[downloads/"rekala-studio-skill.zip",docs]
                        elif key in ("wgpu_materials","project_look"):extra=[downloads/"Newsprint.rekalalook"]
                        elif key=="scene_file":extra=[downloads/"Daybreak.rekalascene"]
                        elif key=="large_overview":extra=[args.overview_project.resolve(strict=True)]
                    run_fixture(key,build,scratch,extra)
                    msg="passed"
                except Exception as err:
                    for attr in ('stdout','stderr'):
                        detail_text=getattr(err,attr,None)
                        if detail_text:print(str(detail_text)[-2400:],file=sys.stderr)
                    traceback.print_exc(limit=9)
                    msg=(str(type(err).__name__)+" "+str(err).split("\n")[0])[:180]
        results[key]=msg
        (scratch/"results.json").write_text(json.dumps(results,indent=2,ensure_ascii=False),encoding="utf-8")
        print(key,round(time.monotonic()-started,2),msg.encode("ascii","replace").decode("ascii"),flush=True)
    print("Passed",sum(v=="passed" for v in results.values()),"of",len(results),flush=True)
    if any(v!="passed" for v in results.values()):sys.exit(1)
if __name__=="__main__":main()
