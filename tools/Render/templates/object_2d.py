# SPDX-License-Identifier: MPL-2.0
# mvstudio: {"kind":"2d","description":"A pair of orbiting dots. Animate the controls directly or edit this shared source.","parameters":[{"id":"phase","label":"Phase","kind":"angle","min":-3600,"max":3600,"step":0.6,"default":0},{"id":"size","label":"Dot size","min":0.02,"max":0.25,"default":0.09},{"id":"motion","label":"Auto orbit","kind":"toggle","min":0,"max":1,"default":0}]}
"""The first line declares Inspector controls. The scene owns the transform.
Keep draw() deterministic. The editor may jump to any frame in any order.
"""
from PIL import Image, ImageDraw
import math

def draw(width, height, time, params):
    # time is local to the scene, in seconds. Return an RGBA image.
    q=2
    w,h=width*q,height*q
    layer=Image.new("RGBA",(w,h),(0,0,0,0))
    pen=ImageDraw.Draw(layer)
    angle=math.radians(params["phase"])+time*2*params["motion"]
    for sign,color in [(1,"#FFFFFF"),(-1,"#91F1D6")]:
        x=w*(.5+sign*.24*math.cos(angle))
        y=h*(.5+sign*.24*math.sin(angle))
        r=params["size"]*min(w,h)
        pen.ellipse((x-r,y-r,x+r,y+r),fill=color)
    return layer.resize((width,height),Image.Resampling.LANCZOS)
