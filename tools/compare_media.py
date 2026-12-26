# SPDX-License-Identifier: MPL-2.0
"""Capture matching selection and link states in an empty test project."""
import argparse
from pathlib import Path
import shutil
import sys
import tempfile
import time


def run():
    parser = argparse.ArgumentParser()
    parser.add_argument('tests',type=Path)
    parser.add_argument('build',type=Path)
    parser.add_argument('destination',type=Path)
    parser.add_argument('--size',type=int,nargs=2,default=(1536,960))
    args = parser.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    player = workspace(args.build, args.tests).player
    from check_multiaudio import generate
    from check_editing import wait_live
    dst = args.destination.resolve()
    dst.mkdir(parents=True)
    scratch = Path(tempfile.mkdtemp(dir=dst,prefix='run-'))
    with player(args.build.resolve(),scratch,True,dimensions=tuple(args.size),project_name='Sound check') as app:
        generate(app.project)
        app.call('set_project_format',width=640,height=360,fps=30)
        dual,song=[app.group('import_asset',path=file) for file in ('dual.mkv','music.wav')]
        music=app.group('edit_audio',action='place',frame=0,asset=song)
        picture=app.group('edit_clips',frame=0,action='append',asset=dual)
        def capture(name,layer,key,at=30):
            app.call('open_view',view='canvas',frame=at)
            app.call('inspect_control',channel=layer+'.'+key)
            wait_live(app,25)
            time.sleep(1.35)
            shot=app.call('capture_workspace')
            png=Path(shot['output']).resolve()
            if shot['frame']!=at or not png.is_relative_to(scratch):
                raise ValueError(str(shot)[:400])
            shutil.copyfile(png,dst/(name+'.png'))
            print(name,flush=True)
        capture('picture',picture,'scale')
        capture('stream',picture,'gainDb')
        capture('music',music,'gainDb')
        parts=app.call('edit_audio',action='extract_all',group=picture,linked=True,frame=30)['members']
        capture('linked',parts[0],'gainDb')
        capture('detached',picture,'x')
        app.call('edit_audio',action='unlink',group=parts[0],frame=30)
        capture('independent',parts[0],'pan')


if __name__=='__main__':
    run()
