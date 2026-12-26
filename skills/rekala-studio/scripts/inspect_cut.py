# SPDX-License-Identifier: MPL-2.0
"""Read-only delivery checks for a constant-rate movie exported by Rekala Studio.

Use Studio's own Python. The optional mix is the unchanged, full-length stereo
or mono original starting at time zero. Nothing is written to either input.
"""
from argparse import ArgumentParser
from fractions import Fraction
import json
import math
from pathlib import Path
import subprocess
import sys

import numpy as np


RATE = 12000
SIZE = 128 * 72
SILENT = 1e-5
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


def local_file(path):
    p = Path(path).expanduser().resolve()
    if not p.is_file():
        raise ValueError("Expected a local media file.")
    return p


def probe(app, path):
    args = [app / "ffprobe.exe", "-v", "error", "-protocol_whitelist", "file,pipe",
            "-show_streams", "-show_format", "-of", "json", path]
    return json.loads(subprocess.check_output(args, creationflags=HIDDEN, timeout=60))


def decode(app):
    return [app / "ffmpeg.exe", "-nostdin", "-hide_banner", "-loglevel", "error",
            "-xerror", "-filter_threads", "1", "-protocol_whitelist", "file,pipe"]


def sample(app, path, start, seconds):
    args = decode(app) + ["-ss", str(start), "-i", path, "-map", "0:a:0", "-vn",
            "-t", str(seconds), "-af", f"aresample={RATE}:first_pts=0",
            "-ac", "1", "-ar", str(RATE), "-f", "f32le", "pipe:1"]
    out = subprocess.check_output(args, creationflags=HIDDEN, timeout=60)
    return np.frombuffer(out, dtype="<f4").astype(float)


def align(reference, export):
    """Locate a centered reference window in a slightly wider export window."""
    length = min(len(reference), len(export))
    if length < RATE // 2:
        return {"status": "too short"}
    margin = min(RATE // 2, length // 6)
    a = reference[margin:length - margin]
    b = export[:length]
    a = a - a.mean()
    norm = np.linalg.norm(a)
    if norm / math.sqrt(len(a)) < SILENT:
        return {"status": "quiet reference"}
    if not np.all(np.isfinite(b)) or not np.isfinite(norm):
        return {"status": "invalid audio samples"}

    # Only valid windows are considered. Center each candidate separately
    # so a level change or a small DC offset cannot masquerade as drift.
    n = len(a)
    fft = 1 << (len(b) + n - 2).bit_length()
    dot = np.fft.irfft(np.fft.rfft(b, fft) * np.fft.rfft(a[::-1], fft), fft)[n-1:len(b)]
    sums = np.cumsum(np.r_[0., b])
    sq = np.cumsum(np.r_[0., b*b])
    energy = sq[n:] - sq[:-n] - (sums[n:] - sums[:-n])**2 / n
    rms = np.sqrt(np.maximum(0., energy))
    if rms.max() / math.sqrt(n) < SILENT:
        return {"status": "quiet export"}
    scores = np.clip(dot / (norm * np.maximum(rms, 1e-12)), -1., 1.)
    best = int(scores.argmax())
    # Prefer a literal match where repeated beats would otherwise give
    # several equal peaks. Do not assign a time to ambiguous repetitions.
    if scores[margin] >= scores[best] - 1e-6:
        best = margin
    remote = scores[np.abs(np.arange(len(scores)) - best) > RATE * .01]
    guess = round(1000 * (best - margin) / RATE, 3)
    row = dict(correlation=round(float(scores[best]), 5),
               zeroLagCorrelation=round(float(scores[margin]), 5))
    if scores[best] < .60:
        row["status"] = "weak match"
    elif remote.size and remote.max() >= scores[best] - .01:
        row["status"] = "ambiguous"
    else:
        row.update(status="matched", offsetMs=guess,
                   gainDb=round(20 * math.log10(rms[best] / norm), 3))
    return row


def measure_mix(app, movie, mix, seconds):
    ref = probe(app, mix)
    stream = next((s for s in ref["streams"] if s["codec_type"] == "audio"), None)
    if not stream:
        raise ValueError("The reference mix has no audio stream.")
    length = float(stream.get("duration") or ref["format"]["duration"])
    span = min(seconds, length, 6.)
    starts = np.linspace(0., min(seconds, length) - span, 5)
    samples = []
    for start in sorted(set(round(float(s), 4) for s in starts)):
        r = align(sample(app, mix, start, span), sample(app, movie, start, span))
        samples.append(dict(atSec=round(start, 4), **r))
    return {"referenceSec": round(length, 5),
            "videoMinusReferenceMs": round((seconds - length) * 1000, 3),
            "windowSec": round(span, 4), "samples": samples}


def runs(mask, minimum, fps, offset=0):
    edges = np.diff(np.r_[False, mask, False].astype(np.int8))
    spans = [(int(i)+offset, int(j)+offset) for i, j in zip(np.where(edges==1)[0],
             np.where(edges==-1)[0]) if j-i >= minimum]
    # Keep the summary bounded for strobing graphics and long films.
    times = [[round(i/fps, 4), round(j/fps, 4)] for i, j in spans[:20]]
    return dict(count=len(spans), intervalsSec=times)


def scan(app, path, fps):
    """Measure every decoded frame. Keep only two images at a time."""
    args = decode(app) + ["-i", path, "-map", "0:v:0", "-an", "-vf",
            "scale=128:72:flags=area,format=gray", "-fps_mode", "passthrough",
            "-f", "rawvideo", "pipe:1"]
    maximum, change = [], []
    previous = None
    with subprocess.Popen(args, stdout=subprocess.PIPE, creationflags=HIDDEN) as proc:
        try:
            while True:
                raw = proc.stdout.read(SIZE)
                if not raw:
                    break
                if len(raw) != SIZE:
                    raise ValueError("Partial decoded frame.")
                current = np.frombuffer(raw, dtype=np.uint8).astype(np.int16)
                maximum.append(int(current.max()))
                if previous is not None:
                    change.append(float(np.mean(np.abs(current - previous))))
                previous = current
        finally:
            proc.stdout.close()
        if proc.wait():
            raise ValueError("The movie could not be decoded to the end.")
    if not maximum:
        raise ValueError("No frames could be decoded.")
    return dict(decodedFrames=len(maximum),
                nearBlack=runs(np.asarray(maximum) <= 5, 1, fps),
                veryLittleChange=runs(np.asarray(change) <= .09, math.ceil(.8*fps), fps, 1))


def inspect(app, path, mix=None):
    info = probe(app, path)
    streams = info["streams"]
    video = next((v for v in streams if v["codec_type"] == "video"), None)
    if not video:
        raise ValueError("Expected an exported movie with a picture.")
    tracks = [v for v in streams if v["codec_type"] == "audio"]
    fps = float(Fraction(video["avg_frame_rate"]))
    if not math.isfinite(fps) or fps <= 0:
        raise ValueError("Cannot determine the video frame rate.")
    picture = scan(app, path, fps)
    seconds = picture["decodedFrames"] / fps
    result = dict(file=path.name, size=[video["width"],video["height"]],
                  fps=video["avg_frame_rate"], declaredFrames=video.get("nb_frames"),
                  durationSec=round(seconds,5), **picture,
                  audio=[{k:t[k] for k in ("codec_name","sample_rate","channels","start_time","duration")
                          if k in t} for t in tracks])
    if mix:
        if not tracks:
            raise ValueError("The movie is missing the supplied mix.")
        result["mix"] = measure_mix(app, path, mix, seconds)
    return result


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("movie", type=local_file)
    parser.add_argument("--mix", type=local_file, help="Original audio starting at the first frame")
    args = parser.parse_args()
    app = Path(sys.executable).resolve().parents[1]
    if not all((app / p).is_file() for p in ("Rekala Studio.exe", "ffmpeg.exe", "ffprobe.exe")):
        parser.error("Run using Rekala Studio's Runtime/python.exe.")
    try:
        report = inspect(app, args.movie, args.mix)
    except (ValueError, ZeroDivisionError, OSError, subprocess.SubprocessError) as exc:
        parser.error(str(exc))
    print(json.dumps(report, ensure_ascii=False, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()
