// Editor overlay. This pass reads the same resolved linear premultiplied
// canvas as the compositor. The Scene camera never renders this quad.
@group(0) @binding(0) var<uniform> from_canvas: mat4x4f;
@group(0) @binding(1) var shot:texture_2d<f32>;
@group(0) @binding(2) var bilinear:sampler;
struct Out {@builtin(position) position:vec4f,@location(0) uv:vec2f}
@vertex fn vs_main(@builtin(vertex_index) i:u32)->Out{
    let uv=array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(1,1),vec2f(1,1),vec2f(0,1),vec2f(0,0))[i];
    return Out(from_canvas*vec4f(uv,0.,1.),uv);
}
@fragment fn fs_main(v:Out)->@location(0) vec4f{
    return textureSample(shot,bilinear,v.uv);
}
