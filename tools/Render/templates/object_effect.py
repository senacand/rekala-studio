# SPDX-License-Identifier: MPL-2.0
# mvstudio: {"kind":"effect","description":"A customizable two-ink print. Key the amount or the rolling speed.","parameters":[{"id":"amount","label":"Amount","min":0,"max":1,"default":0.7},{"id":"speed","label":"Pulse speed","min":0,"max":4,"default":0.0}]}
"""Attach to one camera or to the final Scene Output. Time is local seconds."""
import math
from PIL import Image, ImageOps


def effect(image, seconds, controls):
    tone = ImageOps.colorize(image.convert("L"), "#101635", "#ffd288")
    strength = controls["amount"]
    if controls["speed"]:
        strength *= 0.8 + 0.2 * math.cos(math.tau * seconds * controls["speed"])
    return Image.blend(image, tone.convert("RGBA"), strength)
