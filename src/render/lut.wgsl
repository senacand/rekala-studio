@group(0) @binding(0) var picture:texture_2d<f32>;
struct Grade{lo:vec4f,hi:vec4f,settings:vec4f}
@group(0) @binding(1) var<uniform> grade:Grade;
@group(0) @binding(2) var<storage,read> cube:array<vec4f>;
@vertex fn vs_main(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
   return vec4f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.,0.,1.);
}
fn read_color(i:vec3u,n:u32)->vec3f{return cube[i.x+n*(i.y+n*i.z)].rgb;}
@fragment fn fs_main(@builtin(position) pixel:vec4f)->@location(0) vec4f{
   let src=textureLoad(picture,vec2i(pixel.xy),0);
   if src.a<0.00001{return src;}
   let straight=src.rgb/src.a;
   let n=u32(grade.settings.x);
   let p=saturate((straight-grade.lo.xyz)/(grade.hi.xyz-grade.lo.xyz))*f32(n-1u);
   let lo=vec3u(p);let hi=min(lo+vec3u(1u),vec3u(n-1u));let f=fract(p);
   var rgb:vec3f;
   if grade.settings.y<2.{
      rgb=mix(vec3f(cube[lo.r].r,cube[lo.g].g,cube[lo.b].b),vec3f(cube[hi.r].r,cube[hi.g].g,cube[hi.b].b),f);
   }else{
      let a=mix(read_color(lo,n),read_color(vec3u(hi.x,lo.yz),n),f.x);
      let b=mix(read_color(vec3u(lo.x,hi.y,lo.z),n),read_color(vec3u(hi.xy,lo.z),n),f.x);
      let c=mix(read_color(vec3u(lo.xy,hi.z),n),read_color(vec3u(hi.x,lo.y,hi.z),n),f.x);
      let d=mix(read_color(vec3u(lo.x,hi.yz),n),read_color(hi,n),f.x);
      rgb=mix(mix(a,b,f.y),mix(c,d,f.y),f.z);
   }
   return vec4f(mix(straight,rgb,grade.settings.z)*src.a,src.a);
}
