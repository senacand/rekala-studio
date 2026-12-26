// Gamma-space stage lighting follows the existing artist controls.
struct Light {
    origin: vec4f, color: vec4f, aim: vec4f, cone: vec4f,
}
struct Projection {
    matrix:mat4x4f, settings:vec4f,
}
struct Stage {
    vp: mat4x4f,
    eye: vec4f,
    lighting: vec4f,
    lights: array<Light, 32>,
    shadows:array<Projection,4>,
}
struct ObjectInfo {
    matrix: mat4x4f,
    normal: mat4x4f,
    tint: vec4f,
    finish: vec4f,
    paint:vec4f,
    params:vec4f,
    extra:vec4f,
    faces:vec4f,
}
struct In {
    @location(0) position:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) color:vec4f,
}
struct Pixel {
    @builtin(position) position:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) color:vec4f,
}
@group(0) @binding(0) var<uniform> scene:Stage;
@group(0) @binding(1) var shadow_maps:texture_depth_2d_array;
fn attenuation(pos:vec3f,n:vec3f,sun:vec3f,light:u32)->f32{
    for(var j=0u;j<u32(scene.lighting.z);j++){
        let settings=scene.shadows[j].settings;
        if u32(settings.x)!=light{continue;}
        let coord=scene.shadows[j].matrix*vec4f(pos,1.);
        let q=vec3f(coord.xy*vec2f(0.5,-0.5)+vec2f(0.5),coord.z);
        if any(q<=vec3f(0.))||any(q>=vec3f(1.)){return 1.;}
        let bias=settings.w*(1.+2.*(1.-saturate(dot(n,sun))));
        let edge=max(0.000001,settings.w*0.4);
        let dims=vec2i(textureDimensions(shadow_maps));
        var total=0.;
        for(var k=0;k<4;k++){
            let offset=(vec2f(f32(k%2),f32(k/2))-vec2f(0.5))*settings.z;
            let pixel=clamp(vec2i((q.xy+offset)*vec2f(dims)),vec2i(0),dims-vec2i(1));
            let depth=textureLoad(shadow_maps,pixel,i32(j),0);
            total+=smoothstep(bias-edge,bias+edge,q.z-depth);
        }
        return 1.-settings.y*total*0.25;
    }
    return 1.;
}
@group(1) @binding(0) var<uniform> part:ObjectInfo;
@group(1) @binding(1) var surface:texture_2d<f32>;
@group(1) @binding(2) var samp:sampler;

@vertex fn vs_main(v:In)->Pixel{
    var p:Pixel;
    var pos=v.position;
    if toon.line.z>0.{
        let mask=textureSampleLevel(line_width,samp,v.uv,0.).r;
        pos+=unit(v.normal)*toon.line.x*mask*10.;
    }
    let world=part.matrix*vec4f(pos,1.);
    p.position=scene.vp*world;
    p.world=world.xyz;
    p.normal=(part.normal*vec4f(v.normal,0.)).xyz;
    p.uv=v.uv;
    p.color=v.color*part.tint;
    return p;
}
fn unit(v:vec3f)->vec3f{return v*inverseSqrt(max(dot(v,v),0.0000001));}
fn fiber_hash(pt:vec2f)->f32{
    var q=fract(pt.xyx*vec3f(0.1031,0.1030,0.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
fn brush_noise(p:vec2f)->f32{
    let i=floor(p);let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(fiber_hash(i),fiber_hash(i+vec2f(1.,0.)),f.x),
               mix(fiber_hash(i+vec2f(0.,1.)),fiber_hash(i+1.),f.x),f.y);
}
fn paint_rotate(q:vec2f,angle:f32)->vec2f{
    let a=radians(angle);let c=cos(a);let s=sin(a);
    return mat2x2f(c,s,-s,c)*q;
}
fn paint_surface(p:Pixel,base:vec3f,norm:vec3f,v:vec3f)->vec3f{
    let q=part.params;let e=part.extra;
    let uv=vec2f(p.uv.x,1.-p.uv.y);let t=part.paint.y*e.x+e.y;
    let n=select(norm,-norm,dot(norm,v)<0.);
    var rgb=base;
    switch u32(part.paint.x){
        case 1u:{
            let st=paint_rotate(uv-0.5,e.x);
            let fibre=st*vec2f(400.,940.)/clamp(q.z,0.01,6.);
            let grain=(fiber_hash(floor(fibre))-0.5)*0.28+0.12*(brush_noise(fibre*vec2f(0.021,0.37))-0.5);
            let aa=saturate(max(fwidth(fibre.x),fwidth(fibre.y))*0.29);
            let ridge=exp(-abs(st.y)*58.)*(0.07+0.15*sign(st.y));
            var paper=base*vec3f(1.+0.072*e.y,1.,1.-0.21*e.y);
            paper=mix(paper,sqrt(saturate(paper))*0.74+0.24,q.w);
            rgb=paper*(1.+q.y*(grain*(1.-aa)+ridge));
        }
        case 2u:{
            let rim=pow(1.-saturate(dot(n,v)),mix(6.,1.15,q.y));
            let key=unit(vec3f(-0.72,0.68+0.31*sin(t*1.64),-0.52));
            let gloss=pow(saturate(dot(n,unit(key+v))),23.);
            let tint=mix(vec3f(0.43,0.78,1.),vec3f(1.,0.42,0.23),q.w);
            let strand=cos(uv.x*114.+3.*sin(uv.y*8.))*(1.-saturate(fwidth(uv.x)*28.));
            rgb=base*(0.95+0.05*strand+0.11*sin(t+uv.y*11.));
            rgb+=q.z*(tint*(rim*0.68+gloss*0.41)+0.13*sqrt(saturate(base)));
        }
        case 3u:{
            var dir=paint_rotate(reflect(-v,n).xy,q.w);
            let width=mix(0.022,0.17,q.y);
            let st=paint_rotate(uv,q.w)*1240.;
            let scratch=fiber_hash(floor(vec2f(st.x*0.016,st.y)))-0.5;
            dir.y+=scratch*(0.008+0.096*q.y)*(1.-saturate(fwidth(st.y)*0.19));
            let band=1.-smoothstep(0.06,0.06+width,abs(dir.y+0.35));
            let edge=smoothstep(0.81-width,0.88,abs(dir.y+0.15*dir.x));
            let shine=(0.56*band+0.48*edge+0.34*exp(-8.*abs(dir.x-0.47)))*e.y;
            let metal=mix(vec3f(0.52,0.66,0.82),vec3f(1.,0.69,0.43),e.x);
            rgb=base*mix(vec3f(1.),vec3f(0.44)+(0.91+0.31*dir.y)*metal,q.z);
            rgb+=shine*mix(vec3f(1.,0.99,0.97),metal,q.z);
        }
        case 4u:{
            var st=(p.world.xz+p.world.y*vec2f(0.35,-0.67))*q.y;
            st+=vec2f(0.14*sin(t+0.7*st.y),0.19*cos(0.86*t+st.x));
            let large=brush_noise(st);
            let small=brush_noise(st*3.1+vec2f(0.19*t,0.35));
            let detail=brush_noise(st*10.+small*0.44);
            let light=large*0.46+small*0.31+detail*0.23;
            let width=0.013+0.13*(1.-q.z)+0.28*fwidth(light);
            let shade=smoothstep(0.52-width,0.52+width,light);
            let ambient=base*vec3f(0.63,0.73,0.88);
            let sun=base*vec3f(1.38,1.28,1.-q.w*0.12)+vec3f(0.25,0.16,0.09)*q.w;
            rgb=mix(ambient,sun,shade);
        }
        default:{}
    }
    return mix(base,rgb,q.x);
}
@fragment fn fs_main(p:Pixel,@builtin(front_facing) front:bool)->@location(0) vec4f{
    let uv=select(p.uv,uv_main(p.uv,toon.st),toon.base.x>0.);
    let texel=textureSample(surface,samp,uv);
    if toon.base.x>0.{return shade_toon(p,uv,texel,unit(scene.eye.xyz-p.world),front!=(part.faces.x>0.));}
    var albedo=texel*p.color;
    if part.finish.z>0.5{albedo=vec4f(albedo.rgb/max(texel.a,0.000001),albedo.a);}
    if albedo.a<part.finish.y{discard;}
    let normal=unit(p.normal);
    let view=unit(scene.eye.xyz-p.world);
    var energy=scene.lighting.x*vec3f(0.84,0.92,1.07)*(0.92+0.16*normal.y);
    var spec=vec3f(0.);
    for(var i=0u;i<u32(scene.lighting.y);i++){
        let lamp=scene.lights[i];
        var l=lamp.origin.xyz;
        var power=lamp.color.a;
        if lamp.origin.w>0.{
            let delta=l-p.world;
            let d2=dot(delta,delta);
            let fade=saturate(1.-d2/(lamp.origin.w*lamp.origin.w));
            power*=fade*fade/(0.8+d2*0.32);
            l=unit(delta);
            if lamp.aim.w>0.5{
                let q=saturate((dot(-l,lamp.aim.xyz)-lamp.cone.x)/max(0.000001,lamp.cone.y-lamp.cone.x));
                power*=q*q*(3.-2.*q);
            }
        }else if scene.lighting.z>0.{power*=attenuation(p.world,normal,l,i);}
        let diffuse=lamp.color.rgb*power*max(0.,dot(normal,l));
        energy+=diffuse;
        spec+=diffuse*0.07*pow(max(0.,dot(normal,unit(l+view))),50.);
    }
    if part.paint.z>0.||part.paint.w>0.{
        let n=faceForward(normal,-view,normal);
        let r=reflect(-view,n);
        let diff=saturate(0.48+0.41*dot(n,unit(vec3f(-0.4,0.78,-0.45))));
        let rim=pow(saturate(1.-dot(n,view)),3.);
        let strip=smoothstep(0.86,0.92,abs(dot(r,unit(vec3f(0.34,0.91,-0.32)))));
        let glint=pow(saturate(dot(r,unit(vec3f(-0.5,0.55,-0.78)))),19.);
        energy+=vec3f(part.paint.w*(0.24+0.83*diff));
        spec+=part.paint.z*(vec3f(0.24,0.15,0.066)*strip+vec3f(0.5,0.414,0.42)*glint+vec3f(0.17,0.26,0.36)*rim);
    }
    var rgb=select(albedo.rgb*sqrt(max(energy,vec3f(0.)))+spec,albedo.rgb,part.finish.x>0.5);
    if part.finish.x<0.5{
        if part.paint.x>0.{rgb=paint_surface(p,rgb,normal,view);}
    }
    return vec4f(rgb*albedo.a,albedo.a);
}
