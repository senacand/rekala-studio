// SPDX-License-Identifier: MPL-2.0
// An edge moving over a plain area must also affect pixels just outside its
// current silhouette. Spread only as far as the shutter can carry that edge.
struct Info {
    size: vec4f,
    clock: vec4f,
    shutter: vec4f,
    grid: vec4f,
    phase: vec4f,
};
@group(0) @binding(0) var<uniform> cfg: Info;
@group(0) @binding(1) var field: texture_2d<f32>;

@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {
    let id=vec2i(p.xy);
    let center=textureLoad(field,id,0);
    if (center.w>0.94 || center.z>0.96) {return center;}
    let cell=cfg.size.xy/cfg.grid.xy;
    let last=vec2i(textureDimensions(field))-1;
    var best=center;
    var weight=center.z;
    for(var radius=1;radius<=16;radius*=2){
        for(var i=0;i<16;i++){
            let angle=f32(i)*0.39269908;
            let d=vec2i(round(vec2f(cos(angle),sin(angle))*f32(radius)));
            let s=textureLoad(field,clamp(id+d,vec2i(0),last),0);
            if (s.z<0.18) { continue; }
            let v=s.xy*cfg.shutter.y/cell;
            let delta=vec2f(d);
            let t=clamp(dot(v,delta)/max(0.01,dot(v,v)),cfg.phase.x,cfg.phase.x+1.);
            let miss=length(delta-t*v);
            let reach=1.15 + 0.23*f32(radius);
            let score=s.z*(1.-smoothstep(reach,2.5*reach,miss))/(1.+0.06*f32(radius));
            if(score>weight) {
                weight=score;
                best=vec4f(s.xy,s.z*smoothstep(0.12,0.5,score),center.w);
            }
        }
    }
    return vec4f(best.xy,best.z*(1.-center.w),center.w);
}
