@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var bilinear: sampler;
@vertex fn vs_main(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
    return vec4f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.,0.,1.);
}
@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f{
    let size=vec2f(max(textureDimensions(image)/2u,vec2u(1u)));
    return textureSampleLevel(image,bilinear,p.xy/size,0.);
}
