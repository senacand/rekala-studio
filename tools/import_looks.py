# SPDX-License-Identifier: MPL-2.0
"""Rekala Look migration tool. Run explicitly on your own Studio 1 HLSL sources.

This compiler never mounts an AssetBundle. It compiles the portable Studio
shader contract and passes the output through the same validator as the
built-in presets. Projects without source keep their original materials.
"""
from __future__ import annotations
import argparse, concurrent.futures, hashlib, json, os, re, shutil, subprocess, tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
HEADER="""cbuffer LookState : register(b0) {
float4 _Size, _Clock, _EyePower, _Tint;
float4x4 _Lens, _Unproject, _World, _LayerToCanvas, _CanvasToLayer;
float4 _LayerSize;
float4 _Lights[32], _LampColors[32];
float4 _Inputs[32], _Context[32];
float4x4 _ShadowProjection[4];
float4 _ShadowControls[4];
float4 _Flags;
};
#define _Ambient (_EyePower.w)
#define _Eye (_EyePower.xyz)
#define _Tick (_Clock.x)
#define _Seconds (_Clock.y)
#define _LightCount (int(_Clock.z))
#define _ShadowCount (int(_Clock.w))
#define _Slot (int(_Flags.x))
#define _Skinned 0
Texture2D<float4> _Source : register(t1);
SamplerState sampler_Source : register(s2);
Texture2D<float4> _Subject:register(t3);
Texture2D<float4> _CameraSource:register(t4);
Texture2D<float4> _Surface:register(t5);
Texture2D<float4> _Pose:register(t6);
Texture2D<float> _ShadowMap:register(t7);
Texture2D<float> _ShadowMap1:register(t8);
Texture2D<float> _ShadowMap2:register(t9);
Texture2D<float> _ShadowMap3:register(t10);
float4 Unmul(float4 c){return float4(c.rgb/max(0.000001,c.a),c.a);}
float4 Coverage(float4 c){return float4(c.rgb*c.a,c.a);}
"""
def ensure(cond,reason):
    if not cond:raise ValueError(reason)
def below(root,rel):
    f=(root/rel).resolve()
    ensure(f.is_relative_to(root) and f.is_file(),f'Missing project file {rel}')
    return f
def read(file):
    ensure(file.stat().st_size<=4*1024*1024,'Source too large')
    return file.read_text(encoding='utf-8-sig')
def parse(look):
    with look.open('rb') as f:
        ensure(f.read(4)==b'MVL1','Expected MVL1')
        length=int.from_bytes(f.read(4),'little')
        ensure(2<=length<=1024*1024,'Bad metadata')
        obj=json.loads(f.read(length))
        f.seek(0)
        return obj,hashlib.file_digest(f,'sha256').hexdigest()
def setup(code,meta):
    kind=meta['kind']
    ensure(code.count('HLSLPROGRAM')==1 and 'ENDHLSL' in code,'Expected a single HLSLPROGRAM block')
    body=code.split('HLSLPROGRAM')[1].split('ENDHLSL')[0]
    for pragma,entry in [('fragment','Pixel'),('vertex','Vert')]:
        m=re.search(r'#pragma\s+'+pragma+r'\s+(\w+)',body)
        if m and m[1]!=entry:
            body=re.sub(r'\b'+re.escape(m[1])+r'\b',entry,body)
    # SDK samples may declare a group of parameters with one float keyword.
    def split_params(m):
        return '\n'.join('float '+key.strip()+';' for key in m[1].split(','))
    body=re.sub(r'\bfloat\s+(_(?:P|Scene)_\w+(?:\s*,\s*_(?:P|Scene)_\w+)+)\s*;',split_params,body)
    ensure(not re.search(r'#\s*(?:include|import|line)|\\\r?\n',body),'Flatten shader includes before importing')
    body=re.sub(r'(?m)^\s*#pragma.*$','',body)
    # The legacy contract exposes globals. Make each binding explicit.
    body=re.sub(r'(?m)^\s*(?:float(?:[234](?:x4)?)?|int)\s+_(?:Seconds|Tick|Size|Eye|Lens|Unproject|World|Tint|Ambient|Lights|LampColors|LightCount|LayerToCanvas|CanvasToLayer|LayerSize|ShadowCount|ShadowProjection|ShadowControls|Slot|Skinned)\b[^;]*;','',body)
    extra=''
    for prefix,table,field in [('_P_','_Inputs','inputs'),('_Scene_','_Context','context')]:
        names=list(dict.fromkeys(re.findall(r'float\s+'+prefix+r'(\w+)\s*;',body)))
        ensure(len(names)<=128,'Too many controls')
        meta[field]=names
        for index,key in enumerate(names):
            name=prefix+key
            extra+=f'#define {name} ({table}[{index//4}].{"xyzw"[index%4]})\n'
            body=re.sub(r'float\s+'+name+r'\s*;','',body)
    maps=list(dict.fromkeys(re.findall(r'Texture2D<float4>\s+(_Map\w+);',body)))
    ensure(len(maps)<=8,'Too many texture maps')
    for index,name in enumerate(maps):extra+=f'Texture2D<float4> {name}:register(t{11+index});\n'
    meta['maps']=maps
    body=re.sub(r'Texture2D<[^>]*>\s+_[\w, ]+;|SamplerState\s+sampler_\w+;','',body)
    body=re.sub(r'\bsampler_\w+\b','sampler_Source',body)
    # Studio 1's material coordinates originate at the bottom left. Our color
    # textures, including the intermediate camera image, are top-left.
    for tex in ['_Source','_Subject','_CameraSource','_Surface',*maps]:
        for method in ['SampleLevel','Sample']:
            level=',float level' if method=='SampleLevel' else ''
            suffix=',level' if level else ''
            call=f'{tex}.{method}(sampler_Source,float2(tc.x,1.-tc.y){suffix})'
            if tex in ('_Source','_CameraSource'):call='Unmul('+call+')'
            extra+=f'float4 read{tex}_{method}(float2 tc{level}){{return {call};}}\n'
            body=re.sub(r'\b'+tex+r'\.'+method+r'\s*\(\s*sampler_Source\s*,\s*',f'read{tex}_{method}(',body)
    vertex=kind=='surface' or int(meta.get('triangles',1))>1
    meta['blend']='Blend ' in code
    meta['depthWrite']='ZWrite Off' not in code
    arguments=re.search(r'float4\s+Pixel\s*\(([^)]+)\)',body)
    ensure(arguments is not None,'Missing Pixel entry point')
    args=arguments[1].split(':')[0].strip().split()
    ensure(len(args)==2,'Unsupported fragment signature')
    # Original 2D generators blend their geometry in a straight RGBA
    # texture. Premultiplication happens once when the layer is composited.
    straight = kind == '2d'
    meta['straightImage'] = straight
    output = 'Pixel(p)' if straight else 'Coverage(Pixel(p))'
    if vertex:
        vary=re.search(r'(\w+)\s+Vert\s*\([^)]*\)',body)
        ensure(vary is not None,'No vertex definition')
        name=vary[1]
        if kind=='surface':
            # GPU skinning has already run. The extra stream is preserved in a
            # separate attribute so regular vertices do not pay its cost.
            def attribute(result):
                ty,field,semantic=result.groups()
                slot={'position':0,'normal':1,'uv':2,'color':3,'aux':4,'joints':5,'weights':6}[field]
                return f'[[vk::location({slot})]] {ty} {field}:{semantic};'
            inputs=re.search(r'struct\s+Input\s*\{([^}]*)\}',body)
            ensure(inputs is not None,'Missing mesh vertex input')
            fields=re.sub(r'\b(float[234])\s+(position|normal|color|uv|aux|joints|weights)\s*:\s*(\w+)\s*;',attribute,inputs[1])
            body=body[:inputs.start(1)]+fields+body[inputs.end(1):]
            body=re.sub(r'float4\s+Project\s*\(float3\s+(\w+)\)\s*\{[^}]*\}',r'float4 Project(float3 \1){return mul(_Lens,float4(\1,1));}',body)
            body=re.sub(r'(\w+)\.y\s*=\s*-\1\.y;\s*\1\.z\s*=\s*\.5\*\(\1\.w-\1\.z\);',r'\1.z=0.5*(\1.w+\1.z);',body)
            body+=f'\n{name} vs_main(Input i){{i.uv.y=1.-i.uv.y;return Vert(i);}}\n'
        else:
            declaration=re.search(r'struct\s+'+name+r'\s*\{([^}]*)\}',body)
            position=re.search(r'float4\s+(\w+)\s*:\s*SV_POSITION\b',declaration[1],flags=re.I)
            ensure(position is not None,'No clip position')
            body+=f'\n{name} vs_main(uint i:SV_VertexID){{{name} p=Vert(i);p.{position[1]}.y*=-1.;return p;}}\n'
        body+=f'\nfloat4 fs_main({args[0]} p):SV_Target{{return {output};}}\n'
    else:
        body+=f'\nfloat4 fs_main(float4 p:SV_Position):SV_Target{{p.y=_Size.y-p.y;return {output};}}\n'
    if meta['kind'] not in ('surface','world') and re.search(r'\bddy\s*\(',body):
        # On the canvas our target's origin flips, including screen-space
        # derivatives used for surface normals on procedural geometry.
        body='#define LegacyDdy(v) (-ddy(v))\n'+re.sub(r'\bddy\s*\(', 'LegacyDdy(',body)
    return HEADER+extra+body,vertex
def build(args,file):
    try:
        if file.suffix.lower()=='.json':
            meta=json.loads(read(file))
            key=hashlib.sha256(file.read_bytes()).hexdigest()
        else:
            meta,key=parse(file)
        if args.manifest:
            ensure(args.expected.get(file)==key, "The Rekala Look changed. Reload this asset before converting.")
        if meta['kind']=='unity':return 'material'
        ensure(len(meta['materials'])==1,'Only single-pass shaders can use this converter')
        if args.shader:
            shader=args.shader.resolve(strict=True)
        else:
            path=below(args.source,meta['materials'][0])
            shader=below(args.source,path.with_suffix('.shader'))
        source,vertex=setup(read(shader),meta)
        dest=args.output/(key+'.json')
        with tempfile.TemporaryDirectory(prefix='rekalalook-',dir=args.output) as tmp:
            tmp=Path(tmp)
            hlsl=tmp/'main.hlsl';hlsl.write_text(source,encoding='utf-8')
            for stage in (['vs','fs'] if vertex else ['fs']):
                spv=tmp/'out.spv';out=tmp/'out.wgsl'
                for cmd in [[args.dxc,'-T','vs_6_0' if stage=='vs' else 'ps_6_0','-E',stage+'_main','-spirv','-fspv-target-env=vulkan1.1','-HV','2018','-O1','-Fo',spv,hlsl],[args.validate,spv,out]]:
                    proc=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',timeout=30,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
                    if proc.returncode:
                        (args.output/(key+'.log')).write_text(proc.stdout,encoding='utf-8')
                        raise ValueError(proc.stdout.replace(str(tmp),'')[:210])
                meta[stage]=read(out)
            meta['portable']=1
            tmpfile=tmp/'ready.json'
            tmpfile.write_text(json.dumps(meta,ensure_ascii=False),encoding='utf-8')
            ensure(tmpfile.stat().st_size<=2*1024*1024,'Compiled Rekala Look exceeds the loading limit')
            if args.save:
                # Keep source and destination separate, even on case-insensitive filesystems.
                ensure(args.save.suffix.lower()=='.rekalalook','Use the .rekalalook extension')
                ensure(args.save.resolve()!=file.resolve(),'Choose a new filename for the portable Rekala Look')
                with args.save.open('xb') as out:out.write(tmpfile.read_bytes())
            else:
                tmpfile.replace(dest)
            return 'compiled'
    except Exception as ex:
        print(file.name,ex);return 'error'
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('project',type=Path,help='Project folder, Rekala Look file or SDK .rekalalook.json')
    p.add_argument('--shader',type=Path,help='Single source file for the supplied Rekala Look')
    p.add_argument('--save',type=Path,help='Write a standalone portable .rekalalook (new file)')
    p.add_argument('--output',type=Path,help='Folder for the compiled copies. Defaults to the project cache.')
    p.add_argument('--dxc',default=os.getenv('DXC') or shutil.which('dxc'))
    p.add_argument('--validate',type=Path,default=ROOT/'target/debug/examples'/('validate_shader.exe' if os.name=='nt' else 'validate_shader'))
    p.add_argument('--manifest',type=Path,help='Convert only the indexed MVL1 files in this project')
    args=p.parse_args()
    args.project=args.project.resolve()
    ensure(args.dxc and args.validate.is_file(),'Build the shader-tools validator and set DXC')
    if args.project.is_file():
        ensure(args.shader and args.shader.is_file(),'Supply the original SDK shader with --shader')
        ensure(args.save or args.output,'Use --save for a new Rekala Look, or --output for a shader cache')
        args.output=(args.output or args.save.parent).resolve()
        args.output.mkdir(exist_ok=True,parents=True)
        state=build(args,args.project)
        if state=='material':print('This Unity material set needs the original textures and material settings.')
        if state=='compiled':print('Compiled',args.save or args.output)
        return int(state!='compiled')
    ensure(not args.shader and not args.save,'Use --shader with an individual Rekala Look file')
    args.source=(args.project/'Source/Materials').resolve(strict=True)
    ensure(args.source.is_relative_to(args.project),'The material directory is outside this project')
    args.output=(args.output or args.project/'.rekala'/'wgpu').resolve()
    args.output.mkdir(exist_ok=True,parents=True)
    if args.manifest:
        args.expected={}
        entries=json.loads(read(args.manifest))
        ensure(isinstance(entries,list) and 0<len(entries)<=512,'Invalid file list')
        for key,path in entries:
            f=below(args.project,path)
            ensure(f.suffix.lower() in ('.rekalalook', '.mvlook') and re.fullmatch('[a-f0-9]{64}',key),'Invalid Rekala Look path or hash')
            args.expected[f]=key
        files=sorted(args.expected)
    else:
        files=sorted(f for f in (args.project/'Assets').rglob('*') if f.is_file() and f.suffix.lower() in ('.rekalalook', '.mvlook'))
    def legacy(file):
        with file.open('rb') as source:return source.read(4)==b'MVL1'
    files=[f for f in files if f.resolve().is_relative_to(args.project) and legacy(f)]
    if args.manifest:ensure(len(files)==len(args.expected),'One of the legacy shaders changed')
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        states=list(pool.map(lambda f:build(args,f),files))
    print(f"{states.count('compiled')} converted, {states.count('material')} material sets, {states.count('error')} failed")
    return int('error' in states)
if __name__=='__main__':raise SystemExit(main())
