@group(0) @binding(0) var base:texture_2d<f32>;
@group(0) @binding(1) var processed:texture_2d<f32>;
@group(0) @binding(2) var matte:texture_2d<f32>;
@group(0) @binding(3) var<uniform> mode:vec4f;
@vertex fn vs_main(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
    return vec4f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.,0.,1.);
}
@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f{
    let at=vec2i(p.xy);
    let subject=textureLoad(matte,at,0).a;
    return mix(textureLoad(base,at,0),textureLoad(processed,at,0),select(subject,1.-subject,mode.x>1.5));
}
