# SPDX-License-Identifier: MPL-2.0
"""Small, optional building blocks for a Python director. No app or MCP imports.

Use absolute song ticks in your score. Move into each shot's local clock at the
boundary. Return ordinary JSON arrays so every point stays editable in Studio.
"""
from math import floor, isfinite


def tick(seconds):
    """Round absolute seconds to the nearest editing tick. Never sum rounded beats."""
    return floor(float(seconds)*60+.5)


def beat(number, bpm, origin=0.0):
    """Zero-based beat or fraction of a beat. Origin is a measured time in seconds."""
    if bpm <= 0:
        raise ValueError("Use a positive BPM")
    return tick(origin+60*number/bpm)


def simplify(points, tolerance=0.001, keep=()):
    """Bound the error at every input tick under LINEAR interpolation.

    Supply ordered [tick, value] pairs. Preserve attacks and any mandatory
    contacts in keep. The iterative split also handles long or spiky tracks.
    Treat cuts as distinct clips or use hold for that interval.
    """
    samples = [(t, float(y)) for t,y in points]
    if not isfinite(tolerance) or tolerance < 0:
        raise ValueError("Use a finite nonnegative tolerance")
    if not samples:
        return []
    for i, (t,y) in enumerate(samples):
        if type(t) is not int or (i and samples[i-1][0] >= t) or not isfinite(y):
            raise ValueError(f"Invalid or unordered sample at index {i}. Resolve coincident keys first.")
    anchors = set(keep)
    needed = {0,len(samples)-1}
    needed.update(i for i,(t,_) in enumerate(samples) if t in anchors)
    seeds = sorted(needed)
    spans = list(zip(seeds,seeds[1:]))
    while spans:
        i,j = spans.pop()
        if i+1 >= j:
            continue
        a,x = samples[i]
        b,y = samples[j]
        slope = (y-x)/(b-a)
        high,split = tolerance,None
        for k in range(i+1,j):
            t,value = samples[k]
            error = abs(value-(x+(t-a)*slope))
            if error > high:
                high,split = error,k
        if split is not None:
            needed.add(split)
            spans.extend([(i,split),(split,j)])
    return [list(samples[i]) for i in sorted(needed)]


def sample(first, stop, pose, tolerance=0.001, *, keep=(), source_in=0):
    """Evaluate a procedural pose once per tick, then reduce each channel.

    The callable gets the absolute song tick, returns {property: number}.
    stop is exclusive. Pass absolute ticks in keep. A dict of tolerances
    allows different units for position, angle, morph weights and light.
    Returns keyword fields for one layer. Check the result in motion.
    """
    if first >= stop:
        raise ValueError("A shot must include at least one tick")
    values = {}
    for t in range(first,stop):
        data = pose(t)
        if t == first:
            values = {p: [] for p in data}
        if data.keys() != values.keys():
            raise ValueError(f"Pose channels changed at tick {t}")
        for p,v in data.items():
            if isinstance(v,bool):
                raise ValueError(f"Use hold keys for {p}")
            values[p].append((t-first+source_in,v))
    anchors = [t-first+source_in for t in keep if first <= t < stop]
    tracks = {}
    constants = {}
    for name,points in values.items():
        tol = tolerance[name] if isinstance(tolerance,dict) else tolerance
        reduced = simplify(points,tol,anchors)
        if all(v==reduced[0][1] for _,v in reduced):
            constants[name] = reduced[0][1]
        else:
            tracks[name] = reduced
    return {k:v for k,v in {
        'values':constants,'keys':tracks,'curves':{p:'linear' for p in tracks}
    }.items() if v}


def switches(spans, *, length):
    """Key one reusable layer on half-open local spans. Touching spans merge."""
    if length < 1:
        raise ValueError("Empty scene")
    merged = []
    for a,b in sorted(spans):
        if not 0 <= a < b <= length:
            raise ValueError(f"Invalid interval [{a},{b})")
        if merged and a <= merged[-1][1]:
            merged[-1][1] = max(b,merged[-1][1])
        else:
            merged.append([a,b])
    rows = [[0,False]] if not merged or merged[0][0] else []
    for a,b in merged:
        rows.append([a,True])
        if b < length:
            rows.append([b,False])
    return rows
