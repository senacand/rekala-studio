
// Rekala Look ABI 1. Shader code sees a top-left UV origin and premultiplied RGBA.
struct Look {
  size:vec4f, clock:vec4f, eye:vec4f, tint:vec4f,
  lens:mat4x4f, unproject:mat4x4f, world:mat4x4f, layer:mat4x4f, inverse:mat4x4f,
  span:vec4f, lights:array<vec4f,32>, colors:array<vec4f,32>,
  inputs:array<vec4f,32>, context:array<vec4f,32>,
  shadow_projection:array<mat4x4f,4>, controls:array<vec4f,4>, flags:vec4f,
  aims:array<vec4f,32>, cones:array<vec4f,32>,
}
@group(0) @binding(0) var<uniform> look:Look;
@group(0) @binding(1) var source_image:texture_2d<f32>;
@group(0) @binding(2) var linear_filter:sampler;
@group(0) @binding(3) var subject_image:texture_2d<f32>;
@group(0) @binding(4) var second_image:texture_2d<f32>;
@group(0) @binding(5) var base_map:texture_2d<f32>;

fn seconds()->f32 {return look.clock.y;}
fn progress()->f32 {return saturate(look.clock.z);}
fn source(uv:vec2f)->vec4f {return textureSampleLevel(source_image,linear_filter,uv,0.);}
fn incoming(uv:vec2f)->vec4f {return textureSampleLevel(second_image,linear_filter,uv,0.);}
fn subject(uv:vec2f)->f32 {return textureSampleLevel(subject_image,linear_filter,uv,0.).r;}
fn rgba(rgb:vec3f,opacity:f32)->vec4f {let a=saturate(opacity);return vec4f(rgb*a,a);}
fn straight(c:vec4f)->vec3f {return c.rgb/max(c.a,0.00001);}
fn ray(uv:vec2f)->vec3f {
  let p=look.unproject*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.);
  return normalize(p.xyz/p.w-look.eye.xyz);
}
