# SPDX-License-Identifier: MPL-2.0
"""Build first-party skies with the same shader ABI as imported Rekala Looks."""
import os, shutil, subprocess, tempfile, re, json, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent))
from import_looks import ROOT, read, setup
source=ROOT/"shaders/source/StudioPacks"
dest=ROOT/"shaders/generated"
dxc=os.environ.get("DXC") or shutil.which("dxc")
validator=ROOT/"target/debug/examples"/("validate_shader.exe" if os.name=="nt" else "validate_shader")
def compile_sky(kind):
    shader=read(source/(kind+".shader")).replace('#include "FullFrame.hlsl"',"")
    shader=shader.replace('#include "Sky.hlsl"',read(source/"Sky.hlsl"))
    shader=shader.replace('#include "StudioPack.hlsl"',read(source/"StudioPack.hlsl"))
    def individual(match):
        return '\n'.join('float '+name.strip()+';' for name in match[1].split(','))
    shader=re.sub(r'float\s+(_Scene_[^;]+);',individual,shader)
    meta={"name":kind,"kind":"world","portable":1}
    code,vertex=setup(shader,meta)
    with tempfile.TemporaryDirectory() as path:
        folder=Path(path);src=folder/"source.hlsl";out=folder/"out.spv";wgsl=folder/"result.wgsl"
        src.write_text(code,encoding="utf8")
        subprocess.run([dxc,'-T','ps_6_0','-E','fs_main','-spirv','-fspv-target-env=vulkan1.1','-HV','2018','-O1','-Fo',out,src],check=True)
        subprocess.run([validator,out,wgsl],check=True)
        meta["fs"]=read(wgsl)
    (dest/("pack_"+kind+".json")).write_text(json.dumps(meta),encoding="utf8")
    print(kind,meta["context"])
if __name__=="__main__":
    for name in ["cloudCover","daybreak"]:
        compile_sky(name)
