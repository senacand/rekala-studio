# SPDX-License-Identifier: MPL-2.0
"""Measure native-size layout drift between matched Unity and Rust screenshots.

Use with the project produced by compare_workspaces.py. Restrict the check
to static UI. Animated artwork, video caches and live meters change while a
capture is being made. A matched offset does not imply identical pixels.
"""
from pathlib import Path
import argparse
import json
import numpy as np
from PIL import Image


def landmarks(w, h):
    compact = w < 1360
    t = h - int(np.clip(int(.38 * h), 292, 475))
    yield "Wordmark", (7, 6, 164 if compact else 181, 46)
    yield "Menus", (181 if compact else 200, 7, 510 if compact else 527, 46)
    yield "History", (522 if compact else 540, 9, 597 if compact else 621, 45)
    yield "Project", (w // 2 - 70, 7, w // 2 + 113, 45)
    yield "Connection", (w - 287, 6, w - 148, 47)
    yield "Export", (w - 144, 6, w - 12, 46)
    yield "Library tabs", (4, 55, 255, 93)
    yield "Viewport modes", (264, 55, 447 if compact else 489, 91)
    yield "Viewport tools", (450 if compact else 490, 55, w - 427, 91)
    yield "Preview", (w - 420, 55, w - 292, 91)
    yield "Inspector header", (w - 283, 56, w - 5, 91)
    yield "Breadcrumb", (6, t + 4, 231, t + 45)
    yield "Track header", (4, t + 49, 265, t + 79)


def design(w, h):
    factor = min(1, w/1248, h/710)
    return round(w/factor), round(h/factor), factor


def physical(box, scale, w, h):
    # Leave enough space for the alignment search near the edges.
    x, y, x2, y2 = (round(v*scale) for v in box)
    return max(x, 4), max(y, 4), min(x2, w-4), min(y2, h-4)


def compare(a, b, region, expected_x=0, radius=4):
    x, y, right, bottom = region
    ref = a[y:bottom, x:right]
    def score(dx, dy):
        other = b[y + dy:bottom + dy, x + dx:right + dx]
        return float(np.abs(ref - other).mean())
    candidates = [(score(dx, dy), abs(dx) + abs(dy), dx, dy)
                  for dx in range(expected_x-radius, expected_x+radius+1)
                  for dy in range(-radius, radius+1)]
    best, _, dx, dy = min(candidates)
    return dict(rect=region, dx=dx, dy=dy, mae=round(score(0, 0), 3), aligned_mae=round(best, 3))


def header_bounds(rgb, scale):
    # MCP and Export are live colored controls. Measure their painted edges
    # independently of the label, font rasterization and theme.
    w = rgb.shape[1]
    y = round(14 * scale)
    base = rgb[y, -2]
    line = np.any(rgb[y] != base, axis=1)
    def bounds(right_offset):
        x = w - round(right_offset * scale)
        if not line[x]:
            raise ValueError("Missing button in the top bar")
        a = int(np.flatnonzero(~line[:x])[-1]) + 1
        b = x + int(np.flatnonzero(~line[x:])[0])
        col = rgb[:round(50 * scale), x]
        ink = np.flatnonzero(np.any(col != col[0], axis=1))
        return [a, int(ink[0]), b, int(ink[-1])+1]
    mcp, export = bounds(185), bounds(40)
    return {"connection": mcp, "export": export, "gap": export[0] - mcp[2]}


def measure(unity, rust):
    a, b = [np.asarray(Image.open(path).convert("RGB"), dtype=np.int16) for path in (unity, rust)]
    if a.shape != b.shape:
        raise ValueError(f"Cannot compare {a.shape} to {b.shape}")
    h, w = a.shape[:2]
    width, height, scale = design(w, h)
    results = {label: compare(a, b, physical(box, scale, w, h)) for label, box in landmarks(width, height)}
    # Keep the unmodified Unity delta in the report. The design intentionally
    # widens the 5 px gap to 10 px and matches both button heights.
    before, after = header_bounds(a, scale), header_bounds(b, scale)
    left, top, right, bottom = after["connection"]
    exp = after["export"]
    aligned = compare(a, b, physical((width-258,13,width-154,39), scale, w,h),
                      expected_x=-round(5 * scale), radius=1)
    correct = (abs(after["gap"] - round(10 * scale)) <= 1 and
               abs(right - left - round(110 * scale)) <= 1 and
               (top,bottom) == (exp[1],exp[3]) and
               abs(bottom - top - round(34 * scale)) <= 1 and
               abs(right - before["connection"][2] + round(5 * scale)) <= 1 and
               aligned["aligned_mae"] <= 12)
    return {"size": (w, h), "regions": results, "header": {
        "unity": before, "rust": after, "label": aligned, "equal_spacing": correct}}


GUIDES = ("safe", "thirds", "center", "golden", "tiktok", "reels", "shorts", "combined")


def check_canvas(reference, candidate):
    # A guide is drawn over the live image. Subtract each editor's own
    # unobstructed frame so a shading change cannot masquerade as UI drift.
    def frame(folder, name):
        with Image.open(folder / f"dark-{name}.png") as image:
            w, h = image.size
            width, height, scale = design(w, h)
            top = height - int(np.clip(int(.38 * height), 292, 475))
            box = physical((260, 94, width - 288, top - 25), scale, w, h)
            return np.asarray(image.crop(box).convert("RGB"), dtype=np.int16)
    a, b = [frame(p, "clear") for p in (reference, candidate)]
    if a.shape != b.shape:
        raise ValueError("Guide references must have the same canvas dimensions")
    for name in (*GUIDES, "clear", "zoom"):
        if name in GUIDES:
            left, right = frame(reference, name) - a, frame(candidate, name) - b
            energy = float(np.abs(left).mean())
            if energy < 0.1:
                raise ValueError(f"No visible guide in {reference} for {name}")
        else:
            left, right = frame(reference, name), frame(candidate, name)
        h, w = left.shape[:2]
        changed = compare(left, right, (5, 5, w - 5, h - 5))
        if name in GUIDES:
            error = changed["aligned_mae"] / energy
            changed["relative_error"] = round(error, 3)
        yield name, changed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("pairs", nargs="+", type=Path)
    opts = parser.parse_args()
    if len(opts.pairs) % 2:
        parser.error("Supply a Unity folder followed by a Rust folder for each resolution")
    results = {}
    issues = []
    for left, right in zip(opts.pairs[0::2], opts.pairs[1::2]):
        media = ("picture", "stream", "detached", "linked", "independent", "music")
        sections = ("sun", "rim", "output", "size", "main", "audio", "type", "edit")
        if (left / "dark-clear.png").exists():
            for caption, value in check_canvas(left, right):
                label = f"{right.name}/dark-{caption}"
                results[label] = {"regions": {"Canvas": value}}
                # The narrower line overlays are more sensitive to rounding
                # than the broad social masks. A missing overlay scores 1.
                if (abs(value["dx"]) > 1 or abs(value["dy"]) > 1
                        or value["mae"] > 12 or value.get("relative_error", 0) > .5):
                    issues.append((label, "Canvas", value))
            continue
        if (left / "picture.png").exists():
            cases = list(media)
        else:
            cases = ["dark-canvas", "dark-scene", "light-canvas", "light-scene"]
            cases.extend("dark-" + kind for kind in sections if (left / ("dark-" + kind + ".png")).exists())
        for name in cases:
            file = name + ".png"
            if not (left / file).exists() and name.startswith("light"):
                continue
            key = f"{right.name}/{name}"
            if key in results:
                # Different selection passes may have a common control shot.
                continue
            result = measure(left / file, right / file)
            if name in media or name.removeprefix("dark-") in sections:
                a,b = (np.asarray(Image.open(path / file).convert("RGB"), dtype=np.int16)
                       for path in (left,right))
                w,h = result['size']
                width, height, scale = design(w, h)
                bottom=height-int(np.clip(int(.38*height),292,475))
                for k,(lo,hi) in enumerate(((100,193),(193,319),(319,bottom-15))):
                    box=physical((width-278,lo,width-17,hi),scale,w,h)
                    if hi>lo:
                        result["regions"]["Inspector rows "+str(k+1)]=compare(a,b,box)
            results[key] = result
            for label, metrics in result["regions"].items():
                if label == "Connection":
                    if not result["header"]["equal_spacing"]:
                        issues.append((key, "MCP / Export spacing, size or content", metrics))
                    continue
                if abs(metrics["dx"]) > 1 or abs(metrics["dy"]) > 1 or metrics["mae"] > 12:
                    issues.append((key, label, metrics))
    with opts.output.open("x", encoding="utf-8") as stream:
        json.dump(results, stream, indent=2)
    count = sum(len(row["regions"]) for row in results.values())
    exact = sum(m["dx"] == m["dy"] == 0 for row in results.values() for m in row["regions"].values())
    checks = [v["header"] for v in results.values() if "header" in v]
    print(f"{count} regions, {exact} best aligned at zero offset. Review flags: {len(issues)}")
    print(f"Intentional MCP spacing change verified in {sum(h['equal_spacing'] for h in checks)} of {len(checks)} states.")
    for key, label, data in issues:
        print(key, label, data["dx"], data["dy"], data["mae"])
    if issues:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
