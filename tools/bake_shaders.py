# SPDX-License-Identifier: MPL-2.0
"""Port the existing effect library to audited WGSL at build time. No SDK at runtime."""
import os,sys,json,re,subprocess,shutil,concurrent.futures
from pathlib import Path
p = Path(__file__).resolve().parents[1]
source = p/'shaders/source'
out = p/'shaders/generated'
tmp = p/'target/ported'
for d in [out,tmp]: d.mkdir(parents=True,exist_ok=True)
dxc=shutil.which('dxc') or os.environ.get('DXC') or next(iter(sorted(Path('C:/Program Files (x86)/Windows Kits/10/bin').glob('*/x64/dxc.exe'),reverse=True)),None)
if not dxc:sys.exit('Set DXC to the DirectX Shader Compiler with SPIR-V support')
validate = p/'target/debug/examples'/('validate_shader.exe' if os.name=='nt' else 'validate_shader')
if not validate.exists():sys.exit('Build the shader-tools example validate_shader first')
def read(file):
    return (source/file).read_text(encoding='utf-8-sig')
names=['Basic','Smoke','Dust','Motion','Focus','Cut','Pigments','Signal','Optics','Lighting','Atmosphere','PrintLab','Mattes','Rhythm','ColorAdjust','ColorTable','BeatAccent','Coast','ShowCard']
params=['_A','_B','_C','_D']+['_Grade'+str(i) for i in range(4,18)]
header="""cbuffer Controls : register(b0) {
    float4 _Size;
    float4 Clock;
    float4 """ + ','.join(params)+""";
    float4 _LayerSize;
    float4x4 _LayerToCanvas, _CanvasToLayer;
    float4 Meter[16];
};
#define _Seconds (Clock.x)
#define _Tick (Clock.y)
#define _Mode (int(Clock.z))
Texture2D<float4> _Source : register(t1);
SamplerState sampler_Source : register(s2);
Texture2D<float4> _Other : register(t3);
Texture2D<float4> _Depth : register(t4);
float4 Unmul(float4 c){return float4(c.rgb/max(.000001,c.a),c.a);}
float4 Coverage(float4 c){return float4(c.rgb*c.a,c.a);}
"""
def body():
    text=read('StudioPost.shader').split('HLSLINCLUDE')[1].split('ENDHLSL')[0]
    text=text.replace('#pragma target 4.5','').replace('#include "StudioScreen.hlsl"',read('StudioScreen.hlsl'))
    text=text.replace('Texture2D _Other, _Depth;','').replace('int _Mode;','').replace('SamplerState sampler_Source;','').replace('Texture2D _Source;','').replace('float4 _Size;','').replace('float4 _A, _B, _C, _D;','').replace('float _Seconds,_Tick;','')
    text+='\n'+re.sub(r'float4 _Grade\d+[^;]+;','',read('StudioGrade.hlsl'))+'\n'+read('StudioBeats.hlsl')
    text=text.replace('return _Source.SampleLevel(sampler_Source,p,0);','return Unmul(_Source.SampleLevel(sampler_Source,p,0));').replace('return _Other.SampleLevel(sampler_Source,p,0);','return Unmul(_Other.SampleLevel(sampler_Source,p,0));')
    return header+text
def assemble(name,vertex):
    if name.startswith('pack_'):
        tag=name[5:]
        code=read('StudioPacks/'+tag+'.shader').split('HLSLPROGRAM')[1].split('ENDHLSL')[0]
        code=re.sub(r'(?m)^\s*#pragma.*$','',code)
        code=code.replace('#include "StudioPack.hlsl"',re.sub(r'(?m)^(?:float |float4 |float4x4 |Texture2D<float4> |SamplerState )_\w[^;]*;|^SamplerState sampler_Source;','',read('StudioPacks/StudioPack.hlsl')))
        code=code.replace('#include "FullFrame.hlsl"','')
        for _ in range(4):
            code=re.sub(r'#include "([A-Za-z0-9]+\.hlsl)"',lambda m:read('StudioPacks/'+m[1]),code)
        code=code.replace("Texture2D<float4> _Subject, _CameraSource;","Texture2D<float4> _Subject:register(t5);Texture2D<float4> _CameraSource:register(t6);")
        code=code.replace("SamplerState sampler_Subject;","#define sampler_Subject sampler_Source")
        code=code.replace("Texture2D<float4> _StudioMoments;","Texture2D<float4> _StudioMoments:register(t7);")
        # A single workgroup writes the mean directly at mip zero.
        code=code.replace('_StudioMoments.Load(int3(0,0,6))','_StudioMoments.Load(int3(0,0,0))')
        spec=next(s for file in ['effects','packs'] for s in json.loads((p/('catalog/'+file+'.json')).read_text(encoding='utf-8-sig')) if s['id']==name)
        define=''.join('#define _P_'+v['id'].removeprefix('param_')+' ('+params[i//4]+'.'+'xyzw'[i%4]+')\n' for i,v in enumerate(spec['params']))
        code=re.sub(r'float _P_[^;]+;','',code)
        code=code.replace('float _Bars[64];','').replace('_Bars[bar]','Meter[bar/4][bar%4]')
        code=code.replace('return _Source.SampleLevel(sampler_Source,st,level);','return Unmul(_Source.SampleLevel(sampler_Source,st,level));').replace('return _Source.Sample(sampler_Source,st);','return Unmul(_Source.Sample(sampler_Source,st));')
        # The pack API uses bottom-up UVs and framebuffer coordinates.
        code=re.sub(r'(Sample(?:Level)?\(sampler_\w+,)st\b',r'\1float2(st.x,1.-st.y)',code)
        # The vertex wrapper inverts clip Y. A paper normal derived from
        # screen gradients has to follow suit to keep its lit side facing us.
        if name == 'pack_foldedNote':
            code=code.replace('cross(ddx(pos),ddy(pos))','cross(ddy(pos),ddx(pos))')
        if name in custom:
            if vertex:
                entry=re.search(r'(\w+)\s+Vert\s*\(',code)[1]
                attr='pos' if name in ('pack_flightPath','pack_inkStars') else 'position'
                return header+define+code+f'\n{entry} vs_main(uint i:SV_VertexID){{{entry} p=Vert(i);p.{attr}.y*=-1.;return p;}}'
            match=re.search(r'float4 Pixel\((\w+) \w\)',code)
            if not match:raise ValueError(name)
            return header+define+code+'\nfloat4 fs_main('+match[1]+' input):SV_Target{return Coverage(Pixel(input));}'
        return header+define+code+'\nfloat4 fs_main(float4 position: SV_Position): SV_Target {position.y=_Size.y-position.y;return Coverage(Pixel(position));}\n'
    # Studio's post-processing programs address the lower left as UV (0,0).
    # Textures shared with the editor use top-left data. Invert once at each
    # boundary, including secondary and depth reads, so directional effects
    # retain the original handedness and image lookups stay in register.
    def screen_pass(text):
        return (text.replace('q.pos=p; q.uv=p.xy/_Size.xy;', 'p.y=_Size.y-p.y; q.pos=p; q.uv=p.xy/_Size.xy;')
                .replace('SampleLevel(sampler_Source,p,0)', 'SampleLevel(sampler_Source,float2(p.x,1.-p.y),0)')
                .replace('_Depth.Load(int3(ij,0))','_Depth.Load(int3(ij.x,int(_Size.y)-1-ij.y,0))'))
    if name=='Cut':
        return screen_pass(body().replace('return Unmul(_Source.SampleLevel(sampler_Source,p,0));','return _Source.SampleLevel(sampler_Source,p,0);').replace('return Unmul(_Other.SampleLevel(sampler_Source,p,0));','return _Other.SampleLevel(sampler_Source,p,0);')+'\nfloat4 fs_main(float4 p:SV_Position): SV_Target { ScreenPoint q; q.pos=p; q.uv=p.xy/_Size.xy;return Cut(q);}\n')
    if name=='Dust':
        if vertex:return body().replace(' Particle(', ' vs_main(')
        return body()+'\nfloat4 fs_main(Spark s):SV_Target{return Coverage(Dust(s));}'
    return screen_pass(body()+'\nfloat4 fs_main(float4 p:SV_Position): SV_Target { ScreenPoint q; q.pos=p; q.uv=p.xy/_Size.xy;return Coverage('+name+'(q));}\n')
custom={'Dust':6,'pack_ribbonTrail':896*3,'pack_inkStars':768*3,'pack_flightPath':384*3,'pack_foldedNote':1682*3}
exclude={'ColorTable','Focus','pack_hairline','pack_petalSheen','pack_vellum','pack_boughs'}
def port(job):
    vertex=job.endswith('_vs');name=job.removesuffix('_vs')
    if name in exclude:return
    file=tmp/(job+'.hlsl');file.write_text(assemble(name,vertex),encoding='utf-8')
    spv=file.with_suffix('.spv');dest=out/(job+'.wgsl')
    for cmd in [[dxc,'-T','vs_6_0' if vertex else 'ps_6_0','-E','vs_main' if vertex else 'fs_main','-spirv','-fspv-target-env=vulkan1.1','-HV','2018','-I',source,'-I',source/'StudioPacks','-O1','-Fo',spv,file],[validate,spv,dest]]:
        proc=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
        file.with_suffix('.log').write_text(proc.stdout,encoding='utf-8')
        if proc.returncode!=0:
            return (name,proc.stdout.replace(str(tmp),'')[:300])
alljobs=names+sorted('pack_'+x.stem for x in (source/'StudioPacks').glob('*.shader'))
alljobs+=[name+'_vs' for name in custom]
with concurrent.futures.ThreadPoolExecutor(max_workers=5) as pool:
    errors=[e for e in pool.map(port,sys.argv[1:] or alljobs) if e]
print(len(list(out.glob('*.wgsl'))),'converted.',len(errors),'failed.')
for error in errors[:5]:print(*error)
if errors:sys.exit(1)

lines=['// Generated from Rekala Studio shader sources by tools/bake_shaders.py.',
'pub(super) fn original(name:&str)->Option<(&\'static str,Option<&\'static str>,u32,u32)>{Some(match name{']
for name in alljobs:
    if name.endswith('_vs') or name in exclude:continue
    frag=out/(name+'.wgsl')
    vert=out/(name+'_vs.wgsl')
    bindings=frag.read_text()+(vert.read_text() if name in custom else '')
    mask=sum(1<<int(i) for i in set(re.findall(r'@binding\((\d+)\)',bindings)))
    vertex='Some(include_str!("'+name+'_vs.wgsl"))' if name in custom else 'None'
    lines.append(f'"{name}"=>(include_str!("{name}.wgsl"),{vertex},{custom.get(name,3)},{mask}),')
lines.append('_=>return None,})}')
(out/'index.rs').write_text('\n'.join(lines)+'\n',encoding='utf-8')
