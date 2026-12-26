// One instance for each visible glyph in an artist-supplied bitmap font.
struct Glyph {
    center:vec4f,
    axes:vec4f,
    rect:vec4f,
    ink:vec4f,
}
@group(0) @binding(0) var atlas:texture_2d<f32>;
@group(0) @binding(1) var bilinear:sampler;
@group(0) @binding(2) var<storage,read> layout_data:array<Glyph>;
struct Vertex{
    @builtin(position) position:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) fade:vec2f,
    @location(2) @interpolate(flat) ink:vec4f,
}
@vertex fn vs_main(@builtin(vertex_index) i:u32,@builtin(instance_index) n:u32)->Vertex {
    let uv=array<vec2f,6>(vec2f(0.,0.),vec2f(1.,0.),vec2f(0.,1.),vec2f(1.,0.),vec2f(1.,1.),vec2f(0.,1.))[i];
    let g=layout_data[n];
    let p=g.center.xy+(uv.x-0.5)*g.axes.xy+(uv.y-0.5)*g.axes.zw;
    return Vertex(vec4f(p.x,-p.y,0.,1.),g.rect.xy+g.rect.zw*uv,g.center.zw,g.ink);
}
@fragment fn fs_main(i:Vertex)->@location(0) vec4f{
    let sample=textureSample(atlas,bilinear,i.uv);
    var a=i.fade.x;
    if i.ink.z>=0.{
        let step_at=sample[u32(i.ink.z)];
        a=smoothstep(0.,max(0.0001,i.fade.y),i.fade.x-step_at);
    }
    let fill=sample[u32(i.ink.x)];
    let border=sample[u32(i.ink.y)];
    // Maximum blending preserves the edges of joined letters.
    return vec4f(fill,fill*i.ink.w,border,1.)*a;
}
