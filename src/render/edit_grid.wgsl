// 161 lines in each direction at 25 cm intervals in world space.
// Same projection as the meshes. Camera output and exports omit this pass.
struct ViewGrid {size:vec4f,clock:vec4f,eye:vec4f,tint:vec4f,lens:mat4x4f,unproject:mat4x4f}
struct GridLine{@builtin(position) clip:vec4f,@location(0) color:vec4f}
@group(0) @binding(0) var<uniform> view:ViewGrid;
@vertex fn vs_main(@builtin(vertex_index) i:u32)->GridLine{
    let index=i32(i>>2u)-80;
    let along_z=(i&2u)==0u;
    let offset=f32(index)*0.25;
    let end=select(-20.,20.,(i&1u)==1u);
    let point=select(vec3f(end,0.,offset),vec3f(offset,0.,end),along_z);
    var tone=select(vec3f(.148,.177,.212),vec3f(.24,.29,.34),(index%4)==0);
    if index==0{tone=select(vec3f(.71,.29,.34),vec3f(.25,.43,.75),along_z);}
    let coverage=1.-smoothstep(4.,22.,distance(point,view.eye.xyz));
    var out:GridLine;
    out.clip=view.lens*vec4f(point,1.);
    out.color=vec4f(tone*coverage,coverage);
    return out;
}
@fragment fn fs_main(line:GridLine)->@location(0) vec4f{return line.color;}
