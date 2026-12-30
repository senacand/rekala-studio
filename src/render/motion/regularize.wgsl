// SPDX-License-Identifier: MPL-2.0
// Regularize long strokes across neighboring blocks. For a centered shutter,
// both directions cover the same line. Store (speed, 2 * angle) in Cartesian
// form, so opposite vectors agree even across bilinear interpolation. A
// one-sided shutter always needs the original signed velocity.
struct Info {
    size: vec4f,
    clock: vec4f,
    shutter: vec4f,
    grid: vec4f,
    phase: vec4f,
};
@group(0) @binding(0) var<uniform> cfg: Info;
@group(0) @binding(1) var field: texture_2d<f32>;

fn stroke(v:vec2f)->vec2f {
    if (cfg.phase.x>=0.) {return v;}
    return vec2f(v.x*v.x-v.y*v.y,2.*v.x*v.y)/max(length(v),0.0001);
}

@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {
    let id=vec2i(p.xy);
    let center=textureLoad(field,id,0);
    if(center.w>0.98) { return vec4f(0.); }
    let last=vec2i(textureDimensions(field))-1;
    let cell=cfg.size.x/cfg.grid.x;
    var mass=0.;
    var moments=vec3f(0.);
    var total=0.;
    for(var i=0;i<49;i++){
        let d=vec2i(i%7-3,i/7-3);
        let tap=textureLoad(field,clamp(id+d,vec2i(0),last),0);
        let w=1./(1.+0.21*dot(vec2f(d),vec2f(d)));
        let weight=w*tap.z;
        moments+=weight*vec3f(stroke(tap.xy),dot(tap.xy,tap.xy));
        mass+=weight;
        total+=w;
    }
    let m=moments/max(mass,0.0001);
    // Keep the local match for short strokes. Wider strokes need shared
    // support or the edge of each block shows through the exposure.
    let support=smoothstep(0.12,0.51,mass/total);
    let continuous=smoothstep(2.,5.,sqrt(m.z)/cell)*support;
    let v=mix(stroke(center.xy),m.xy,continuous);
    let certainty=continuous*(1.-center.w);
    return vec4f(v,max(center.z,certainty),certainty);
}
