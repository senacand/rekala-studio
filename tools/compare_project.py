# SPDX-License-Identifier: MPL-2.0
"""Capture named workspace states from temporary copies of a project with MCP."""
from pathlib import Path
import argparse, json, os, shutil, sys, tempfile, time

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('editor',type=Path)
    parser.add_argument('harness',type=Path)
    parser.add_argument('project',type=Path)
    parser.add_argument('target',type=Path)
    parser.add_argument("views",nargs="+")
    parser.add_argument("--reuse",type=str,help="Prior QA run whose project and assets are unchanged")
    options=parser.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    check_workspace = workspace(options.editor, options.harness)
    from check_editing import wait_live
    base=options.project.resolve();out=options.target.resolve()
    out.mkdir(exist_ok=False,parents=True)
    if options.reuse:
        prior=(out.parent/options.reuse).resolve()
        if prior.parent!=out.parent or not prior.name.startswith(('rust-portrait-','rust-vocal-','rust-project-')):
            raise ValueError("Select an existing Rust comparison in the same workspace")
        scratch,=(x.resolve() for x in prior.glob('tmp*') if x.is_dir())
        copy=(scratch/base.name).resolve()
        if scratch.parent!=prior or copy.parent!=scratch or copy.is_relative_to(base):
            raise ValueError("Expected a private test copy outside the original project")
        src,=(x for x in base.iterdir() if x.is_file() and x.suffix.lower() in ('.rekala', '.mvstudio'))
        candidate,=(x for x in copy.iterdir() if x.is_file() and x.suffix.lower() in ('.rekala', '.mvstudio'))
        import filecmp
        if not candidate.resolve().is_relative_to(copy) or not filecmp.cmp(src,candidate,shallow=False):
            raise RuntimeError("Prior scratch project changed, make a fresh copy")
    else:
        scratch=Path(tempfile.mkdtemp(dir=out))
        copy=scratch/base.name;copy.mkdir()
        src,=(x for x in base.iterdir() if x.is_file() and x.suffix.lower() in ('.rekala', '.mvstudio'))
        shutil.copyfile(src,copy/src.name)
        for path in ['Assets','Source/Materials/Assets']:
            files=base/path
            if files.is_dir():
                for item in files.rglob('*'):
                    if item.is_file() and item.resolve().is_relative_to(base):
                        dest=copy/item.relative_to(base);dest.parent.mkdir(exist_ok=True,parents=True)
                        shutil.copyfile(item,dest)
    print(out,flush=True)
    states=[]
    with check_workspace.player(options.editor.resolve(),scratch,False,dimensions=(1720,1010),project_name=base.name) as app:
        first=app.context()['revision']
        for task in options.views:
            tag,source,tick,view,channel,*extra=task.split('/')
            assert tag.replace('-','').isalnum() and view in ('scene','canvas')
            tick=int(tick)
            app.call('open_scene',scene=source)
            app.call('open_view',frame=tick,view=view)
            if channel!='-':app.call('inspect_control',channel=channel)
            if view=='scene':
                app.call('set_editor_view',mode='pose',frame=tick,eye=[1.45,0.48,-2.28],aim=[0.,-0.21,0.03],roll=0.)
            if extra:app.call('set_editor_view',mode='workspace',area=extra[0],frame=tick)
            if extra[1:]==['reframe']:
                app.call('set_editor_view',mode='reframe',frame=tick,enabled=True)
                assert app.context().get('reframing')
            wait_live(app,35)
            time.sleep(2)
            result=app.call('capture_workspace')
            name=Path(result['output']).resolve()
            if not name.is_relative_to(scratch):raise RuntimeError("Unexpected output directory")
            shutil.copyfile(name,out/(tag+'.png'))
            print(tag,result['frame'],result.get('previewFrame'),flush=True)
            assert result['revision']==first
            if result.get('previewFrame')!=result['frame'] or result.get('shotFrame')!=result['frame']:
                raise RuntimeError('Capture does not match the live playhead: '+str(result)[:510])
            states.append({'tag':tag,'time':result['frame'],'status':app.context().get('previewWarnings',[])})
            (out/'states.json').write_text(json.dumps(states,ensure_ascii=False,indent=2),encoding='utf8')
if __name__=='__main__':main()
