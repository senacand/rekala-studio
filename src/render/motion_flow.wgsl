// SPDX-License-Identifier: MPL-2.0
// A vector points from the reference to the current picture, measured in
// full-resolution pixels. Z is match confidence. W protects static detail.
struct Search {
    size: vec4f,
    clock: vec4f,
    shutter: vec4f,
    grid: vec4f,
};
@group(0) @binding(0) var<uniform> cfg: Search;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var bilinear: sampler;
@group(0) @binding(3) var reference: texture_2d<f32>;
@group(0) @binding(5) var coarse: texture_2d<f32>;

var<private> sample_block: array<vec4f, 16>;
var<private> position: array<vec2f, 16>;

fn distance4(d: vec4f) -> f32 {
    // Alpha matters as much as brightness for dark graphics on transparency.
    return dot(abs(d),vec4f(0.22,0.36,0.16,0.26));
}

fn cost(v: vec2f, scale: vec2f, ceiling: f32) -> f32 {
    let offset = v / scale;
    var error = 0.;
    for (var k=0;k<16;k++) {
        let delta = sample_block[k] - textureSampleLevel(reference,bilinear,position[k]-offset,0.);
        error += distance4(delta);
        if (error >= ceiling) { break; }
    }
    return error;
}

@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {
    let uv=p.xy/cfg.grid.xy;
    let size=vec2f(textureDimensions(image));
    let scale=cfg.size.xy/size;
    var zero=0.;
    var lo=vec4f(1.);
    var hi=vec4f(0.);
    // Adjacent patches overlap, so the grid origin does not decide whether
    // a narrow feature can be tracked.
    for (var k=0;k<16;k++) {
        let d=(vec2f(f32(k%4),f32(k/4))-1.5)*1.5;
        let point=uv+d/size;
        let a=textureSampleLevel(image,bilinear,point,0.);
        let b=textureSampleLevel(reference,bilinear,point,0.);
        position[k]=point;
        sample_block[k]=a;
        lo=min(lo,a);
        hi=max(hi,a);
        zero+=distance4(a-b);
    }
    let detail=distance4(hi-lo);
    let first=cfg.grid.z>0.;
    let still=smoothstep(0.008,0.075,detail)*(1.-smoothstep(0.025,0.14,zero));
    var prior=vec4f(0.);
    if (!first) {prior=textureSampleLevel(coarse,bilinear,uv,0.);}
    if (zero<0.021 || detail<0.007) {return vec4f(prior.xy,prior.z*0.7*(1.-still),still);}

    // Retain the coarse solution along an ambiguous edge. At an occlusion
    // try each parent before refining, rather than averaging opposing motion.
    var best=vec2f(0.);
    var minimum=zero;
    var seed=prior.xy/scale;
    if (!first) {
        let texels=vec2i(textureDimensions(coarse));
        let corner=vec2i(floor(uv*vec2f(texels)-0.5));
        for (var i=0; i<5; i++) {
            var sample=prior;
            if (i<4) {
                let at=clamp(corner+vec2i(i%2,i/2),vec2i(0),texels-1);
                sample=textureLoad(coarse,at,0);
            }
            if (sample.z<0.05) {continue;}
            let v=sample.xy/scale;
            let error=cost(v,size,minimum)+0.004*length(v-seed);
            if (error<minimum) { minimum=error; best=v; }
        }
        seed=best;
    }
    // First search covers about 1/16 of the long side. Subsequent passes
    // need only a small local correction, then half- and quarter-pixel fits.
    let radius=select(2,7,first);
    let center=round(best);
    for (var y=-radius; y<=radius; y++) {
        for (var x=-radius; x<=radius; x++) {
            let v=center+vec2f(f32(x),f32(y));
            let q=uv-v/size;
            if (any(q<vec2f(0.)) || any(q>vec2f(1.))) {continue;}
            let penalty=0.003*length(v-seed)+select(0.,0.00015,first)*dot(v,v);
            let error=cost(v,size,minimum)+penalty;
            if (error<minimum) { minimum=error; best=v; }
        }
    }
    for(var j=0;j<2;j++) {
        let step_px=select(0.5,0.25,j==1);
        let around=best;
        for(var k=0;k<9;k++){
            if(k==4){continue;}
            let v=around+step_px*vec2f(f32(k%3-1),f32(k/3-1));
            let error=cost(v,size,minimum)+0.003*length(v-seed)+select(0.,0.00015,first)*dot(v,v);
            if(error<minimum){minimum=error;best=v;}
        }
    }
    let confidence=(1.-smoothstep(0.25,0.9,minimum/zero))*
        (1.-smoothstep(0.24,1.65,minimum))*smoothstep(0.02,0.12,zero);
    return vec4f(best*scale,confidence,still);
}
