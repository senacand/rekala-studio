# SPDX-License-Identifier: MPL-2.0
"""Probe the same local project in two public MCP clients. Never edit the originals."""
import argparse, json, sys, tempfile
from pathlib import Path
from zipfile import ZipFile

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('source',type=Path)
    ap.add_argument('website',type=Path)
    ap.add_argument('build',type=Path)
    ap.add_argument('destination',type=Path)
    args=ap.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    harness = workspace(args.build, args.source / "Tools/verify")
    from check_editing import wait_live
    receipt=json.loads((args.website/'production/receipt.json').read_text(encoding='utf8'))
    seq=receipt['sources']
    layers=receipt['layers']
    args.destination.mkdir(parents=True,exist_ok=True)
    scratch=Path(tempfile.mkdtemp(dir=args.destination.resolve(),prefix="app-"))
    with ZipFile(args.website/'src/samples/Mixtape.zip') as z:
        z.extractall(scratch)
    errors=[]
    with harness.player(args.build.resolve(),scratch,False,project_name='Mixtape',dimensions=(1500,940)) as app:
        rev=app.context()['revision']
        result={}
        def get(label,op,**kv):
            try:
                result[label]=app.call(op,**kv)
            except Exception as ex:
                result[label]={'probeError':str(ex)[:260]}
                errors.append((label,str(ex)[:130]))
        for section,source,group,at in [('root','@cut','@shot0',34),('clip','@first','@deck',34),('image','@print','@line0',276)]:
            app.call('open_scene',scene='main')
            app.call('open_view',view='canvas',frame=at)
            if section!='root':
                app.call('open_scene',scene=layers[seq['@cut']]['@shot0' if section=='clip' else '@shot2'])
            app.call('open_view',view='canvas',frame=at)
            layer=layers[seq[source]][group]
            app.call('inspect_control',channel=layer+'.'+('rz' if section=='clip' else 'scale'))
            wait_live(app,25)
            result={}
            get('context','get_context')
            get('summary','list_controls',frame=at,mode='summary')
            get('controls','list_controls',frame=at)
            get('properties','list_properties',group=layer)
            get('read','read_control',group=layer)
            get('search','find_controls',content='scale',frame=at)
            get('overview','scene_overview')
            get('scene','read_scene')
            get('instances','list_instances',channel=layer+'.scale',first=at)
            get('layers','list_layers')
            if section=='root':
                for op in ['list_scene_sources','list_scenes','list_channels','list_fonts','list_curves','list_assets',
                           'list_audio','list_captions','list_beats','list_packs','list_effects','list_transitions',
                           'list_text_styles','read_project']:
                    get(op,op)
            else:
                get('camera','read_control',group=layers[seq[source]].get('@lensA',layer))
            (args.destination/(section+'.json')).write_text(json.dumps(result,ensure_ascii=False,indent=1),encoding='utf8')
            print(section,len(result),flush=True)
        if app.context()['revision']!=rev:raise RuntimeError("Read probe changed the project")
    if errors:print(errors)
if __name__=='__main__':main()
