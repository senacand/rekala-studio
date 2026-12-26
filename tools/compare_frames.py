# SPDX-License-Identifier: MPL-2.0
"""Compare the public lossless frame operation using disposable QA copies.
Run capture against two compare_project runs, then score their PNGs.
Review and score use the exact same PNGs as the MCP capture.
"""
import argparse
import json
from pathlib import Path
import shutil
import sys
import time


def sample_plan(path, fractions):
    data = json.loads(path.read_text(encoding='utf-8-sig'))
    sequence = data['sequence']
    root = sequence['scenes'][0]
    layers = {v['id']: v for v in sequence['rigs']}
    samples = {}
    for key in root['groups']:
        row = layers.get(key)
        if not row or row.get('artKind') != 'scene':
            continue
        span = row.get('trim', {})
        start = int(span.get('start', 0))
        count = int(span.get('length', 0))
        if count <= 0:
            continue
        for f in fractions:
            frame = start + round((count - 1) * f)
            if 0 <= frame < root['sourceFrames']:
                samples[frame] = row['name']
    if not samples:
        for f in fractions:
            samples[round((root['sourceFrames'] - 1) * f)] = root['name']
    return samples


def capture(args):
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from legacy_launcher import workspace
    check_workspace = workspace(args.editor, args.harness)
    work = Path(__file__).resolve().parent.parent / 'work'
    prior = (work / args.copy).resolve(strict=True)
    target = (work / args.out).resolve()
    if prior.parent != work or target.parent != work or not prior.name.startswith(('rust-', 'unity-')):
        raise ValueError('Expected QA folders under work')
    scratch, = [p.resolve() for p in prior.glob('tmp*') if p.is_dir()]
    path, = [p.resolve() for p in scratch.glob('*/*') if p.is_file() and p.suffix.lower() in ('.rekala', '.mvstudio')]
    if scratch.parent != prior or path.parent.parent != scratch:
        raise ValueError('Expected a private copy created by compare_project.py')
    if any(not 0 <= f <= 1 for f in args.fraction):
        raise ValueError('Fraction must be in [0,1]')
    frames = sample_plan(path, args.fraction)
    if args.frames:
        frames = {i: frames.get(i, 'Manual') for i in args.frames}
    target.mkdir(exist_ok=False)
    reports = {}
    print('Capturing', path.stem, len(frames), flush=True)
    with check_workspace.player(args.editor.resolve(), scratch, False, dimensions=(1536,960),
                                project_name=path.parent.name) as app:
        rev = app.context()['revision']
        for tick, name in sorted(frames.items()):
            start = time.monotonic()
            app.call('preview_frame', frame=tick, width=args.width)
            while True:
                job = app.call('job_status')
                if job['state'] == 'done':
                    break
                if job['state'] in ('failed','cancelled') or time.monotonic()-start > 60:
                    raise RuntimeError(f'Frame {tick}: {str(job)[:500]}')
                time.sleep(.06)
            out = Path(job['output']).resolve(strict=True)
            if not out.is_relative_to(path.parent) or out.suffix.lower()!='.png':
                raise ValueError('Unexpected image path')
            dest = target / f'{tick:06}.png'
            shutil.copyfile(out, dest)
            reports[tick] = {'layer':name,'seconds':round(time.monotonic()-start,3), 'reused':job.get('reusedRenderer',False)}
            (target/'frames.json').write_text(json.dumps(reports,indent=2),encoding='utf8')
            print(dest.stem, name.encode('ascii','replace').decode(), reports[tick]['seconds'],flush=True)
        if app.context()['revision']!=rev:
            raise RuntimeError('Project was changed during capture')


def score(args):
    import numpy as np
    from PIL import Image
    files = sorted(p for p in args.new.glob('*.png') if p.stem.isdigit())
    if not args.subset and {p.name for p in files} != {p.name for p in args.reference.glob('*.png') if p.stem.isdigit()}:
        raise ValueError('Capture sets differ. Use --subset for deliberate spot checks.')
    if not files:
        raise ValueError('No frames in comparison')
    rows = []
    for name in files:
        ref = args.reference / name.name
        with Image.open(name) as b, Image.open(ref) as a:
            if a.size != b.size:
                raise ValueError('Dimensions differ at '+name.name)
            e = np.abs(np.asarray(a.convert('RGB'),dtype=np.float32)-np.asarray(b.convert('RGB')))
            smooth = np.abs(np.asarray(a.convert('RGB').resize((96,54)),dtype=np.float32)
                            -np.asarray(b.convert('RGB').resize((96,54))))
            rows.append(dict(frame=int(name.stem),mae=round(float(e.mean()),3),
                             avg96=round(float(smooth.mean()),3),
                             over32=round(float((e.mean(axis=2)>32).mean())*100,3)))
    print(len(rows),'frames, mean channel error',round(sum(r['mae'] for r in rows)/len(rows),3))
    for r in sorted(rows,key=lambda row: -row['avg96'])[:args.limit]:
        print(r['frame'],r['mae'],r['avg96'],r['over32'])
    if args.report:
        with args.report.open('x',encoding='utf8') as f:
            json.dump(rows,f,indent=2)


def review(args):
    """Link to the original PNGs. Keep this local report next to the captures."""
    import re
    import struct
    work = Path(__file__).resolve().parent.parent / 'work'
    def directory(name, exists=True):
        if not re.fullmatch(r'[A-Za-z0-9_-]+', name):
            raise ValueError('Expected a QA directory name')
        path = (work/name).resolve(strict=exists)
        if path.parent != work:
            raise ValueError('Expected a private QA folder')
        return path
    def png_size(file):
        with file.open('rb') as src:
            header = src.read(24)
        if not header.startswith(b'\x89PNG\r\n\x1a\n'):
            raise ValueError('Expected PNG')
        return struct.unpack('>II',header[16:])
    pairs = []
    for title, a, b in args.pair:
        unity, rust = directory(a), directory(b)
        scores = json.loads((work/(b+'-scores.json')).read_text(encoding='utf8'))
        base, new = [json.loads((root/'frames.json').read_text(encoding='utf8')) for root in (unity,rust)]
        if not scores or {str(row['frame']) for row in scores} != set(base) or set(new)!=set(base):
            raise ValueError('Capture lists must match')
        for row in sorted(scores,key=lambda r:r['frame']):
            frame = int(row['frame'])
            name = ' '.join(base[str(frame)]['layer'].split())
            if name != ' '.join(new[str(frame)]['layer'].split()):
                raise ValueError('Layer name mismatch')
            png = f'{frame:06}.png'
            w,h = png_size(unity/png)
            if png_size(rust/png)!=(w,h):
                raise ValueError('Size mismatch')
            seconds, tick = divmod(frame,60)
            minute, sec = divmod(seconds,60)
            label = f'{minute:02}:{sec:02}:{tick:02}   {name}'
            pairs.append([title,label,0,0,w,h,f'../{a}/{png}',f'../{b}/{png}'])
        print(title,len(scores),round(sum(r['mae'] for r in scores)/len(scores),3))
    if not pairs:
        raise ValueError('No frames')
    base = Path(__file__).with_name('ui-review.html').read_text(encoding='utf8')
    html = base.replace('Compare builds','Compare frames').replace('__CAPTURES__',json.dumps(pairs).replace('<','\\u003c'))
    folder = directory(args.out,False)
    folder.mkdir(exist_ok=False)
    (folder/'index.html').write_text(html,encoding='utf8')
    print(len(pairs),'frame pairs',folder)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    modes = parser.add_subparsers(required=True)
    a = modes.add_parser('capture')
    a.add_argument('editor',type=Path)
    a.add_argument('harness',type=Path)
    a.add_argument('copy')
    a.add_argument('out')
    a.add_argument('--width',type=int,default=960)
    a.add_argument('--fraction',nargs='+',type=float,default=[.19,.53,.86])
    a.add_argument('--frames',nargs='+',type=int)
    a.set_defaults(action=capture)
    b = modes.add_parser('score')
    b.add_argument('reference',type=Path)
    b.add_argument('new',type=Path)
    b.add_argument('--limit',type=int,default=8)
    b.add_argument('--report',type=Path)
    b.add_argument('--subset',action='store_true')
    b.set_defaults(action=score)
    r = modes.add_parser('review')
    r.add_argument('--pair',action='append',nargs=3,metavar=('TITLE','UNITY','RUST'),required=True)
    r.add_argument('--out',required=True)
    r.set_defaults(action=review)
    args = parser.parse_args()
    args.action(args)
