// Port of the shadow thresholds, mask layering and light controls in lilToon 2.4.1.
// Copyright (c) 2020-present lilxyzw. MIT. See licenses/lilToon.txt.
struct Toon {
    base:vec4f, shade1:vec4f, shade2:vec4f, shade3:vec4f, grad:vec4f, edges:vec4f, limits:vec4f, mixin:vec4f,
    second:vec4f, layer:vec4f, cap:vec4f, options:vec4f, rim:vec4f, fresnel:vec4f, gloss:vec4f,
    outline:vec4f, line:vec4f, st:vec4f, st2:vec4f, masks:vec4f,
}
@group(2) @binding(0) var<uniform> toon:Toon;
@group(2) @binding(1) var shade_mask:texture_2d<f32>;
@group(2) @binding(2) var second_tex:texture_2d<f32>;
@group(2) @binding(3) var cap_tex:texture_2d<f32>;
@group(2) @binding(4) var cap_mask:texture_2d<f32>;
@group(2) @binding(5) var normal_map:texture_2d<f32>;
@group(2) @binding(6) var alpha_mask:texture_2d<f32>;
@group(2) @binding(7) var line_width:texture_2d<f32>;
@group(2) @binding(8) var metal_tex:texture_2d<f32>;
@group(2) @binding(9) var smooth_tex:texture_2d<f32>;
@group(2) @binding(10) var reflect_tex:texture_2d<f32>;
fn band(ln:f32,edge:f32,blur:f32,extra:f32,aa:f32)->f32{
    let low=saturate(edge-blur*0.5-extra);
    let high=saturate(edge+blur*0.5);
    return saturate((ln-low)/clamp(high-low+aa,0.0001,1.));
}
fn composite(c:vec3f,b:vec3f,w:f32,mode:f32)->vec3f{
    var m=b;
    if mode==1.{m=c+b;}
    if mode==2.{m=c+b-c*b;}
    if mode==3.{m=c*b;}
    return mix(c,m,w);
}
fn uv_main(uv:vec2f,st:vec4f)->vec2f{
    return vec2f(uv.x*st.x+st.z,1.-((1.-uv.y)*st.y+st.w));
}
// Unity's Forward material pass shades in linear RGB. Only its resolve
// writes gamma-encoded display values for the timeline compositor.
fn linear_color(c:vec3f)->vec3f{
    return select(c/12.92,pow(max((c+0.055)/1.055,vec3f(0.)),vec3f(2.4)),c>vec3f(0.04045));
}
fn display_color(c:vec3f)->vec3f{
    return select(c*12.92,1.055*pow(max(c,vec3f(0.)),vec3f(1./2.4))-0.055,c>vec3f(0.0031308));
}
fn shade_toon(p:Pixel,uv:vec2f,tex:vec4f,view:vec3f,front:bool)->vec4f{
    var albedo=linear_color(tex.rgb)*linear_color(part.tint.rgb);
    // Vertex color variants carry their painted details in the mesh itself.
    if toon.masks.w>0.5{
        albedo=linear_color(tex.rgb)*linear_color(p.color.rgb)*part.params.x;
    }
    var normal=unit(p.normal);
    let dp=dpdx(p.world);let dq=dpdy(p.world);
    let dt=dpdx(uv);let ds=dpdy(uv);
    let handed=sign(dt.x*ds.y-dt.y*ds.x);
    let tangent=unit((dp*ds.y-dq*dt.y)*handed);
    let bitangent=unit((dp*ds.x-dq*dt.x)*handed);
    let bump=(textureSampleLevel(normal_map,samp,uv,0.).rg*2.-1.)*toon.second.w;
    normal=unit(normal*sqrt(max(0.,1.-dot(bump,bump)))+tangent*bump.x+bitangent*bump.y);
    // Raster winding controls face visibility, even with custom or smoothed normals.
    if !front && part.faces.y>0.5{normal=-normal;}
    var alpha=part.tint.a;
    if toon.options.w>0.{
        let mask=saturate(textureSampleLevel(alpha_mask,samp,uv,0.).r*toon.masks.x+toon.masks.y);
        alpha*=select(mask*tex.a,mask,toon.options.w==1.);
    }else if part.finish.y<0.{
        alpha*=tex.a;
    }
    var strength=vec3f(0.);
    var key=vec3f(0.);
    var reflected=vec3f(0.);
    let env=scene.lighting.x*vec3f(0.41,0.40,0.47);
    for(var i=0u;i<u32(scene.lighting.y);i++){
        let lamp=scene.lights[i];var l=lamp.origin.xyz;var energy=lamp.color.a;
        if lamp.origin.w>0.{
            let d=l-p.world;let dd=dot(d,d);
            let f=saturate(1.-dd/(lamp.origin.w*lamp.origin.w));
            l=unit(d);energy*=f*f/(1.+dd*0.25);
            if lamp.aim.w>0.5{energy*=smoothstep(lamp.cone.x,lamp.cone.y,dot(-l,lamp.aim.xyz));}
        }else if scene.lighting.z>0.{energy*=attenuation(p.world,normal,l,i);}
        let c=linear_color(lamp.color.rgb)*energy;
        strength+=c;
        key+=l*dot(c,vec3f(0.299,0.587,0.114));
        reflected+=c*pow(saturate(dot(normal,unit(l+view))),54.);
    }
    let dir=unit(key+vec3f(0.,0.001,0.));
    let ln=dot(normal,dir)*0.5+0.5;
    let aa=fwidth(ln)*toon.mixin.x;
    let lighting=clamp(env+strength,vec3f(toon.base.y),vec3f(max(toon.base.y,toon.base.z)));
    let light=mix(mix(lighting,vec3f(dot(lighting,vec3f(0.299,0.587,0.114))),toon.mixin.w),vec3f(1.),toon.base.w);
    if alpha<abs(part.finish.y){discard;}
    if toon.line.z>0.{
        if (front&&part.faces.z==1.)||(!front&&part.faces.z==2.){discard;}
        return vec4f(display_color(linear_color(toon.outline.rgb)*mix(vec3f(1.),light,toon.line.y))*alpha,alpha);
    }
    if (!front&&toon.gloss.w==2.)||(front&&toon.gloss.w==1.){discard;}
    if toon.second.x>0.&&((toon.second.z!=1.||!front)&&(toon.second.z!=2.||front)){
        let layer=textureSampleLevel(second_tex,samp,uv_main(p.uv,toon.st2),0.)*toon.layer;
        albedo=composite(albedo,linear_color(layer.rgb),layer.a,toon.second.y);
    }
    let a=band(ln,toon.edges.x,toon.edges.y,0.,aa);
    let b=band(ln,toon.edges.z,toon.edges.w,0.,aa);
    let c=band(ln,toon.limits.x,toon.limits.y,0.,aa);
    let grad=band(ln,toon.edges.x,toon.edges.y,toon.limits.z,aa);
    let weight=textureSampleLevel(shade_mask,samp,uv,0.).r*toon.limits.w;
    let direct=albedo*light;
    var indirect=mix(albedo*linear_color(toon.shade1.rgb),albedo*linear_color(toon.shade2.rgb),(1.-b)*toon.shade2.a);
    indirect=mix(indirect,albedo*linear_color(toon.shade3.rgb),(1.-c)*toon.shade3.a);
    indirect=mix(indirect,indirect*albedo,toon.mixin.y);
    indirect=min(mix(indirect*light,albedo,saturate(env*toon.mixin.z)),direct);
    indirect=mix(indirect,direct,grad*linear_color(toon.grad.rgb));
    var color=mix(direct,indirect,(1.-a)*weight);
    let x=unit(cross(vec3f(0.,1.,0.),-view));
    let y=cross(-view,x);
    let mat_uv=vec2f(dot(normal,x),-dot(normal,y))*0.5+0.5;
    if toon.options.x>0.{
        let cc=textureSampleLevel(cap_tex,samp,mat_uv,0.)*toon.cap;
        let factor=textureSampleLevel(cap_mask,samp,uv,0.).r*toon.options.x*cc.a;
        color=composite(color,linear_color(cc.rgb),factor,toon.options.y);
    }
    if toon.options.z>0.{
        let edge=pow(saturate(1.-abs(dot(normal,view))),toon.fresnel.z);
        let amount=band(edge,toon.fresnel.x,toon.fresnel.y,0.,aa)*toon.rim.a;
        color+=linear_color(toon.rim.rgb)*mix(vec3f(1.),light,toon.fresnel.w)*amount;
    }
    if toon.gloss.x>0.{
        let metal=textureSampleLevel(metal_tex,samp,uv,0.).r*toon.gloss.y;
        let rough=textureSampleLevel(smooth_tex,samp,uv,0.).r*toon.gloss.z;
        let spec=textureSampleLevel(reflect_tex,samp,uv,0.);
        color+=spec.rgb*spec.a*reflected*rough*mix(vec3f(0.04),albedo,metal);
    }
    color=display_color(color);
    return vec4f(color*alpha,alpha);
}
