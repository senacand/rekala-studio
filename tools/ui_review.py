# SPDX-License-Identifier: MPL-2.0
"""Build a private, local comparison from captures of both desktop apps.

The two application captures remain unmodified. Crop coordinates choose
which part to show in the browser. There is no resampling in Actual pixels.
Run from the repository root after compare_workspaces and --check-layout.
"""
import argparse
import json
import shutil
import struct
from pathlib import Path

WORK = Path(__file__).resolve().parents[1] / 'work'
VIEW = Path(__file__).with_name('ui-review.html')
WORKSPACE = {
    'canvas': '2D canvas', 'scene': '3D scene', 'main': 'Scene layers',
    'audio': 'Audio', 'type': 'Text transform', 'edit': 'Text settings',
}
REGIONS = [
    ('Export video','04_export','export',(433,147,670,634)),
    ('Preferences','06_preferences','prefs',(430,162,680,616)),
    ('Project format','04_format','format',(420,140,690,660)),
    ('Effects','04_visual_effects','effects',(0,51,260,511)),
    ('Packs','04_pack_glass','glass',(0,51,260,510)),
    ('Effect stack','04_effect_stack','layer-details',(1248,51,288,545)),
    ('Text inspector','05_canvas','canvas',(1248,51,288,545)),
    ('Font family','04_font_list','font',(470,130,600,676)),
    ('Color picker','04_palette','picker',(293,175,950,590)),
    ('Scene duration','03_fit_length','duration',(481,268,574,365)),
    ('Open linked scene','06_open_with_audio','placements',(469,280,599,333)),
    ('Find commands','06_find_scenes','finder-query',(369,134,799,670)),
    ('Assets','07_assets','live-assets',(0,51,260,414)),
    ('Scenes','06_scenes','scenes',(0,51,260,414)),
    ('Scripts','08_scripts','scripts',(0,51,260,414)),
    ('File menu','04_file','file',(186,3,391,645)),
]


def dimensions(path):
    with path.open('rb') as f:
        buf = f.read(24)
    if not buf.startswith(b'\x89PNG\r\n\x1a\n'):
        raise ValueError(f'Expected PNG in {path}')
    return struct.unpack('>II',buf[16:24])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--full',required=True)
    ap.add_argument('--standard',required=True)
    ap.add_argument('--compact',required=True)
    ap.add_argument('--layout',required=True)
    ap.add_argument('--graphical')
    ap.add_argument('--pins',help='Optional --check-layout folder recorded with REKALA_STUDIO_TEST_PINS')
    ap.add_argument('--media-pair', nargs=2, metavar=('UNITY','RUST'))
    ap.add_argument('--controls-pair', nargs=2, metavar=('UNITY', 'RUST'))
    ap.add_argument('--scene-pair', nargs=2, metavar=('UNITY', 'RUST'))
    ap.add_argument('--sequence-pair', nargs=3, action='append', default=[],
                    metavar=('LABEL', 'UNITY', 'RUST'),
                    help='Add a private sequence of matching project captures from work')
    ap.add_argument('--reference',type=Path,required=True)
    ap.add_argument('--out',default='visual-review')
    args = ap.parse_args()
    for key in (args.out,args.full,args.standard,args.compact,args.layout):
        if not key or not key.replace('-','').isalnum():
            raise ValueError('Choose a folder name in work')
    dest = WORK / args.out
    dest.mkdir(exist_ok=False)
    pairs = []
    def pair(group,name,a,b,crop=None):
        full = dimensions(a)
        if dimensions(b) != full:
            raise ValueError(f'Size mismatch for {a}, {b}')
        x,y,w,h = crop or (0,0,*full)
        if x<0 or y<0 or x+w>full[0] or y+h>full[1]:
            raise ValueError('Frame is outside the image')
        files=[]
        for kind,raw in (('unity',a),('rust',b)):
            target=f'{kind}-{raw.parent.name}-{raw.name}'
            if not (dest / target).exists():
                shutil.copyfile(raw,dest / target)
            files.append(target)
        pairs.append([group,name,x,y,w,h,*files])
    tracker=WORK/'original-full'/'dark-canvas.png'
    current=WORK/args.full/'dark-canvas.png'
    pair('Controls','Menus and tabs',tracker,current,(0,0,1920,100))
    pair('Timeline','Audio controls',WORK/'original-full'/'dark-audio.png',WORK/args.full/'dark-audio.png',(0,873,1080,207))
    pair('Timeline','Keys and visibility',tracker,current,(0,666,980,414))
    for name,ref,mine,box in REGIONS:
        pair('Controls',name,args.reference/(ref+'.png'),WORK/args.layout/(mine+'.png'),box)
    pair('Controls','Export package',args.reference.parent/'pins-ui-194052'/'04_export.png',
         WORK/args.layout/'package.png',(393,130,750,680))
    for control,unity,rust in [('New project','01_blank','project-empty'),('First Scene','02_scene','first-scene'),('Add menu','03_add','add')]:
        if (WORK/args.layout/(rust+'.png')).exists():
            pair('Projects',control,args.reference/(unity+'.png'),WORK/args.layout/(rust+'.png'))
    if args.pins:
        if not args.pins.replace('-','').isalnum():
            raise ValueError('Choose a Puppet capture folder')
        for title,unity,rust in [('Place pins','01_add','pin-add'),('Pose','02_pose','pin-pose'),
                                 ('Mesh','03_grid','pin-grid'),('3D plane','06_plane','pin-plane')]:
            pair('Puppet',title,args.reference.parent/'pins-ui-194052'/(unity+'.png'),WORK/args.pins/(rust+'.png'))
    if args.graphical:
        if not args.graphical.replace('-','').isalnum():
            raise ValueError('Choose a desktop capture folder')
        more=WORK/args.graphical
        pair('Animation','Easing',WORK/'unity-curves-a'/'start.png',more/'easing.png',(324,153,792,557))
        ref=WORK/'unity-ramp-b'
        for label,a,b in [('Speed curve','steady','ramp'),('Slow center','valley','valley'),
                          ('Edit a point','shape','speed-point')]:
            pair('Animation',label,ref/(a+'.png'),more/(b+'.png'),(314,146,815,576))
        for label,slug in [('Color adjustments','color'),('HSL','hsl'),('Color wheels','wheels'),('Tone curve','tone')]:
            pair('Color',label,ref/(slug+'.png'),more/(slug+'.png'),(1152,50,288,507))
    for heading,original,rust,themes in [
        ('1920 × 1080','original-full',args.full,['dark']),
        ('1500 × 940','original-visual',args.standard,['dark','light']),
        ('1280 × 720','original-small',args.compact,['dark'])
    ]:
        for mode in themes:
            for idx,(slug,title) in enumerate(WORKSPACE.items()):
                if idx>1 and original!='original-full': continue
                filename=mode+'-'+slug+'.png'
                pair(heading,title+(' · Light' if mode=='light' else ''),WORK/original/filename,WORK/rust/filename)
    if args.media_pair:
        if any(not name.replace('-','').isalnum() for name in args.media_pair):
            raise ValueError('Choose media test capture folders')
        left, right = (WORK / name for name in args.media_pair)
        for slug, title in [('picture','Video timing'),('stream','Sound in a video'),
                            ('linked','Sound linked to picture'),('independent','Independent sound'),
                            ('detached','Restore sound'),('music','Music guide')]:
            filename = slug + '.png'
            pair('Video and audio', title, left / filename, right / filename)
    if args.controls_pair:
        if any(not name.replace('-','').isalnum() for name in args.controls_pair):
            raise ValueError('Choose control capture folders')
        left,right = (WORK / name for name in args.controls_pair)
        for slug,title in [('sun','Directional light'),('rim','Point light'),
                           ('output','Camera output'),('size','Model scale')]:
            filename='dark-'+slug+'.png'
            pair('Selection tools',title,left/filename,right/filename)
    if args.scene_pair:
        if any(not name.replace('-','').isalnum() for name in args.scene_pair):
            raise ValueError('Select matching capture folders')
        unity, rust = (WORK/name for name in args.scene_pair)
        for label,slug,box in [
            ('Text styles','paper',(0,50,260,522)),
            ('Text on paper','paper',(0,0,1720,1010)),
            ('Material picker','portrait',(1432,50,288,552)),
            ('Character controls','bone',(1432,50,288,552)),
            ('Set library','hand',(0,50,260,552)),
            ('Scripted Objects','script',(1432,50,288,552)),
            ('Four cameras','split',(0,0,1720,1010)),
            ('Nested scenes','root',(0,0,1720,1010))
        ]:
            pair('Project review',label,unity/(slug+'.png'),rust/(slug+'.png'),box)
    for title, a, b in args.sequence_pair:
        if any(not name.replace('-','').isalnum() for name in (a, b)):
            raise ValueError('Select matching capture folders')
        unity, rust = WORK/a, WORK/b
        def sequence_key(file):
            number = file.stem.removeprefix('song')
            return (int(number) if number.isdigit() else 0, file.stem)
        frames = sorted(unity.glob('*.png'), key=sequence_key)
        if not frames:
            raise ValueError(f'No captures in {unity}')
        for first in frames:
            number, label = sequence_key(first)
            if number:
                label = f'Scene {number:02d}'
            elif label == 'world':
                label = '3D workspace'
            pair(title, label, first, rust/first.name)
    html=VIEW.read_text(encoding='utf-8').replace('__CAPTURES__',json.dumps(pairs).replace('<','\\u003c'))
    (dest/'index.html').write_text(html,encoding='utf-8')
    print(f'{len(pairs)} matched regions and workspaces in {dest}')


if __name__=='__main__':
    main()
