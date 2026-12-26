struct Shape {
    mvp:mat4x4f, flags:vec4f,
}
struct Point{
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) view_z:f32,
}
@group(0) @binding(0) var<uniform> shape:Shape;
@group(0) @binding(1) var image:texture_2d<f32>;
@group(0) @binding(2) var bilinear:sampler;
@vertex fn vs_main(@location(0) p:vec3f,@location(2) uv:vec2f)->Point{
    let clip=shape.mvp*vec4f(p,1.);
    return Point(clip,uv,clip.w);
}
@fragment fn fs_main(i:Point)->@location(0) vec4f{
    let a=textureSample(image,bilinear,i.uv).a*shape.flags.y;
    if a<max(0.05,shape.flags.z){discard;}
    return vec4f(shape.flags.x);
}
@fragment fn fs_shadow(i:Point){
    let a=textureSample(image,bilinear,i.uv).a*shape.flags.y;
    if a<max(0.05,shape.flags.z){discard;}
}

// Interpolate forward distance in world units. Keep this independent of
// conventions for position.w in the platform fragment shader.
@fragment fn fs_distance(i:Point)->@location(0) f32{
    let a=textureSample(image,bilinear,i.uv).a*shape.flags.y;
    if a<shape.flags.z {discard;}
    return i.view_z;
}
