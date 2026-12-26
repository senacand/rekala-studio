# SPDX-License-Identifier: MPL-2.0
# mvstudio: {"kind":"transition","description":"Offset two feathered curtains from left to right. Progress is already eased by the timeline.","parameters":[{"id":"tilt","label":"Tilt","min":-1,"max":1,"default":0.22},{"id":"feather","label":"Soft edge","min":0.01,"max":0.5,"default":0.08}]}
"""Pillow inputs share a pixel size and timebase. Return one image."""
from PIL import Image
import numpy as np


def transition(outgoing, incoming, progress, controls):
    w, h = outgoing.size
    x = np.linspace(0, 1, w, dtype=np.float32)
    y = np.linspace(-0.5, 0.5, h, dtype=np.float32)[:, None]
    tilt, feather = controls["tilt"], controls["feather"]
    margin = abs(tilt) / 2 + feather
    edge = progress * (1 + 2 * margin) - margin
    value = np.clip(0.5 + (edge - x - tilt * y) / feather, 0, 1)
    return Image.composite(incoming, outgoing, Image.fromarray((value * 255).astype("uint8")))
