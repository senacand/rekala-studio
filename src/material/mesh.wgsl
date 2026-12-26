
struct Surface {
  @builtin(position) position:vec4f,
  @location(0) point:vec3f,
  @location(1) normal:vec3f,
  @location(2) uv:vec2f,
  @location(3) color:vec4f,
  @location(4) uv1:vec2f,
}
@vertex fn vs_main(@location(0) pos:vec3f,@location(1) n:vec3f,@location(2) uv:vec2f,@location(3) c:vec4f,@location(4) extra:vec4f)->Surface {
  let p=look.world*vec4f(pos,1.);
  let a=look.world[0].xyz;let b=look.world[1].xyz;let d=look.world[2].xyz;
  let cofactor=mat3x3f(cross(b,d),cross(d,a),cross(a,b));
  let normal=normalize(cofactor*n*select(-1.,1.,dot(a,cofactor[0])>=0.));
  return Surface(look.lens*p,p.xyz,normal,uv,c*look.tint,extra.xy);
}
fn surface_uv(v:Surface,idx:u32)->vec2f {return select(v.uv,v.uv1,(u32(look.flags.y)&(1u<<idx))!=0u);}
fn albedo(v:Surface)->vec4f {return textureSampleLevel(base_map,linear_filter,surface_uv(v,8u),0.)*v.color;}
@fragment fn fs_main(v:Surface)->@location(0) vec4f {return shade(v);}
