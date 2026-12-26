# SPDX-License-Identifier: MPL-2.0
"""Small, repeatable set piece. Run only in a fresh background Blender session.
blender --background --factory-startup --python-exit-code 1 --python bay.py -- path/to/Bay.glb
"""
import bpy
from math import cos, pi, sin
from pathlib import Path
import sys

if not bpy.app.background or bpy.data.filepath:
    raise RuntimeError("Use a fresh background Blender session.")
out = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
if out.suffix.lower() != ".glb" or out.exists() or not out.parent.is_dir():
    raise ValueError("Give an unused GLB name in an existing folder.")
bpy.ops.wm.read_factory_settings(use_empty=True)

def enamel(name, rgb):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = tuple((int(rgb[i:i+2], 16) / 255) ** 2.2 for i in (0, 2, 4)) + (1,)
    if mat.node_tree is None:
        mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = mat.diffuse_color
    return mat

navy = enamel("Indigo stone", "192342")
jade = enamel("Teal glaze", "168b92")
gold = enamel("Warm brass", "f5ba6a")
cream = enamel("Ivory stripe", "fff2b8")
def block(name, xyz, size, mat, bevel=.018, tilt=0):
    bpy.ops.mesh.primitive_cube_add(size=1, location=xyz)
    ob = bpy.context.object
    ob.name = name
    ob.dimensions = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ob.rotation_euler.y = tilt
    ob.data.materials.append(mat)
    rounded = ob.modifiers.new("Edge", "BEVEL")
    rounded.width = bevel
    rounded.segments = 3

# Blender Z is up. The pivot stays on the walkway at the centre of the arch.
block("Floor", (0, 0, -.06), (5.9, 1.997, .12), navy)
for sign in (-1, 1):
    x = 2.38 * sign
    block("Runner", (sign*1.73, 0, .002), (.045, 1.997, .008), gold, .003)
    block("Foot", (x, 0, .19), (.72, .7, .38), navy, .035)
    block("Shaft", (x, 0, 1.395), (.44, .44, 2.03), jade, .045)
    block("Flute", (x, -.235, 1.4), (.074, .045, 1.91), cream, .013)
    for z in (.38, 2.38):
        block("Band", (x, 0, z), (.6, .55, .11), gold)
    for i in range(12):
        a = (i + .5) * pi/24 * sign
        crown = (2.38*sin(a), 0, 2.44 + 2.38*cos(a))
        block("Vault", crown, (.312, .42, .43), navy, .018, a)
        x1, _, z1 = crown
        block("Inlay", (x1, -.22, z1), (.288, .052, .093),
              gold if i % 3 else cream, .013, a)
block("Key", (0, -.07, 4.84), (.33, .58, .57), gold, .035)

# Collapse the static trim, retaining four material groups and a centred origin.
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.convert(target="MESH")
bpy.ops.object.join()
bpy.context.object.name = "Vaulted bay"
bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
# Geometry and colour travel together. Keep the lights and camera in Studio.
bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_apply=True,
                          export_animations=False, export_cameras=False, export_lights=False)
if not out.is_file():
    raise RuntimeError("Export failed.")
