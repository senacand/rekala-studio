// Light sampling for surface Rekala Looks. Shadow maps are individual views
// into the native depth atlas, with no readback or separate render.
@group(0) @binding(7) var mv_depth0:texture_depth_2d;
@group(0) @binding(8) var mv_depth1:texture_depth_2d;
@group(0) @binding(9) var mv_depth2:texture_depth_2d;
@group(0) @binding(10) var mv_depth3:texture_depth_2d;
fn mv_depth_at(index:u32, pixel:vec2i)->f32{
  switch index{
    case 0u:{return textureLoad(mv_depth0,pixel,0);}
    case 1u:{return textureLoad(mv_depth1,pixel,0);}
    case 2u:{return textureLoad(mv_depth2,pixel,0);}
    default:{return textureLoad(mv_depth3,pixel,0);}
  }
}

fn shadow_at(light:u32, point:vec3f, normal:vec3f)->f32 {
  for(var j=0u;j<u32(look.clock.w);j++){
    let settings=look.controls[j];
    if u32(settings.x)!=light{continue;}
    let clip=look.shadow_projection[j]*vec4f(point,1.);
    let q=clip.xyz*vec3f(.5,-.5,.5)+vec3f(.5);
    if any(q<=vec3f(0.))||any(q>=vec3f(1.)){return 1.;}
    let bias=settings.w*(1.+2.*(1.-saturate(dot(normal,look.lights[light].xyz))));
    let edge=max(.000001,settings.w*.4);
    let dims=vec2i(textureDimensions(mv_depth0,0));
    var total=0.;
    for(var k=0;k<4;k++){
      let offset=(vec2f(f32(k%2),f32(k/2))-vec2f(.5))*settings.z;
      let pixel=clamp(vec2i((q.xy+offset)*vec2f(dims)),vec2i(0),dims-vec2i(1));
      total+=smoothstep(bias-edge,bias+edge,q.z-mv_depth_at(j,pixel));
    }
    return 1.-settings.y*.25*total;
  }
  return 1.;
}

struct LightSample { direction:vec3f, radiance:vec3f }
fn light_at(index:u32,point:vec3f,normal:vec3f)->LightSample{
  if index>=u32(look.clock.z){return LightSample(vec3f(0.),vec3f(0.));}
  let lamp=look.lights[index];
  var direction=lamp.xyz;
  var power=look.colors[index].w;
  if lamp.w>0.{
    let delta=lamp.xyz-point;
    let d2=dot(delta,delta);
    direction=delta*inverseSqrt(max(1e-12,d2));
    let fade=saturate(1.-d2/(lamp.w*lamp.w));
    power*=fade*fade/(.8+d2*.32);
    let aim=look.aims[index];
    if aim.w>.5{
      let cone=look.cones[index];
      let q=saturate((dot(-direction,aim.xyz)-cone.x)/max(.000001,cone.y-cone.x));
      power*=q*q*(3.-2.*q);
    }
  }else{
    power*=shadow_at(index,point,normal);
  }
  return LightSample(direction,look.colors[index].rgb*power);
}
