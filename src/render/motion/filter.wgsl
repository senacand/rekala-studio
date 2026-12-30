// SPDX-License-Identifier: MPL-2.0
// Keep coherent vectors at the same surface, with a bounded influence from
// isolated matches. Confidence is separate from velocity: a weak observation
// should reduce the weight of the exposure, not shorten its trajectory.
struct Info {
    size: vec4f,
    clock: vec4f,
    shutter: vec4f,
    grid: vec4f,
};
@group(0) @binding(0) var<uniform> cfg: Info;
@group(0) @binding(1) var field: texture_2d<f32>;

@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {
    let id=vec2i(p.xy);
    let center=textureLoad(field,id,0);
    if(center.w>0.97) { return vec4f(0.,0.,0.,1.); }
    let end=vec2i(textureDimensions(field))-1;
    let pixel=cfg.size.x/cfg.grid.x;
    // A weighted medoid avoids inventing a vector between two objects.
    var cell: array<vec4f,9>;
    var total=0.;
    for (var k=0;k<9;k++){
        let d=vec2i(k%3-1,k/3-1);
        let s=textureLoad(field,clamp(id+d,vec2i(0),end),0);
        let w=s.z*select(1.,1.65,k==4);
        cell[k]=vec4f(s.xy,w,0.);
        total+=w;
    }
    if(total<=0.06) {return vec4f(0.,0.,0.,center.w);}
    var chosen=vec2f(0.);
    var support=0.;
    for(var i=0;i<9;i++){
        if (cell[i].z<0.04) {continue;}
        let v=cell[i].xy;
        let limit=0.85*pixel+0.18*length(v);
        var weight=0.;
        for(var j=0;j<9;j++){
            let delta=cell[j].xy-v;
            weight+=cell[j].z/(1.+dot(delta,delta)/(limit*limit));
        }
        if (weight>support) {chosen=v;support=weight;}
    }
    let margin=0.8*pixel+0.22*length(chosen);
    var sum=vec3f(0.);
    for (var k=0;k<9;k++){
        let d=cell[k].xy-chosen;
        let w=cell[k].z*(1.-smoothstep(0.25,2.25,dot(d,d)/(margin*margin)));
        sum+=vec3f(cell[k].xy,1.)*w;
    }
    let strength=smoothstep(0.32,2.65,support);
    return vec4f(sum.xy/max(sum.z,0.001),strength,center.w);
}
