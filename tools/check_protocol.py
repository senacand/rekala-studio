# SPDX-License-Identifier: MPL-2.0
"""Compare public read calls on two captures produced by compare_protocol.py.

Run the original and Rust editions with identical example media, saved state,
selection and playhead. Runtime GPU data, timing and optional extensions differ.
The source aliases are allowed to differ. A placement's clock and row IDs must match.
"""
from pathlib import Path
import argparse
import json
import math

def verify(before, after, label):
    if isinstance(before, (int, float)) and not isinstance(before, bool) and isinstance(after, (int, float)):
        if math.isclose(before, after, rel_tol=1e-5, abs_tol=1e-6):
            return
    if before != after:
        raise ValueError(f'{label} expected {str(before)[:120]}, received {str(after)[:120]}')

def fields(expected, got, label):
    if isinstance(expected, dict):
        if not isinstance(got, dict):
            raise ValueError(f'Object missing at {label}')
        for field, value in expected.items():
            at=label+'.'+field
            if field not in got:
                raise KeyError(at)
            fields(value, got[field], at)
    if isinstance(expected, list) and expected:
        if not isinstance(got, list) or not got:
            raise ValueError(f'Result missing at {label}')
        fields(expected[0],got[0],label+'[]')

def check_state(original, candidate, state):
    name = state+'.json'
    u, r = (json.loads((base/name).read_text(encoding='utf-8')) for base in (original,candidate))
    fields(u,r,state)
    for action in u:
        verify('probeError' in u[action],'probeError' in r[action],action)
    for field in ('sceneSource','sceneName','group','channel','audioClips','frame','frames',
                  'sceneFrame','sourceFrame','sceneFirst','sceneLast','workspace','sourceFrames',
                  'placements','canvasGuide','layers','controls','view','keyCount'):
        if field in u['context']:
            verify(u['context'][field],r['context'][field],state+'.'+field)
    # Compare all layer and channel IDs, including their order.
    for action, key, props in [
        ('controls','controls',('id','type','name','space','locked','visible','sourceCamera','artSource')),
        ('summary','controls',('id','name','type')),
        ('properties','channels',('id','domain','current','currentContent','locked','count','min','max')),
        ('overview','rows',('group','name','kind','range','source','sourceIn','enabled','audio','animated','text')),
    ]:
        a, b = u[action][key],r[action][key]
        verify(len(a),len(b),f'{state}.{action}.rows')
        for f in ('total','next'):
            if f in u[action]:
                verify(u[action][f],r[action][f],action+'.'+f)
        for i,(first,second) in enumerate(zip(a,b)):
            for field in props:
                if field in first:
                    verify(first[field],second.get(field),f'{state}.{action}[{i}].{field}')
    print(state,len(u),'calls,',len(u['controls']['controls']),'layers,',len(u['properties']['channels']),'channels')
    return len(u)

if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('original',type=Path)
    ap.add_argument('candidate',type=Path)
    args=ap.parse_args()
    total=sum(check_state(args.original,args.candidate,k) for k in ('root','clip','image'))
    print(f'{total} read calls verified')
