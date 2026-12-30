// SPDX-License-Identifier: MPL-2.0
// Integrate moving surfaces in linear light. At an occlusion, separate the
// moving edge from the stationary surface that the reference can still see.
struct Exposure {
    size: vec4f,
    clock: vec4f,
    parameters: array<vec4f, 18>,
    layer: vec4f,
    forward: mat4x4f,
    other: mat4x4f,
};
@group(0) @binding(0) var<uniform> cfg: Exposure;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var bilinear: sampler;
@group(0) @binding(3) var motion: texture_2d<f32>;
@group(0) @binding(5) var continuity: texture_2d<f32>;
@group(0) @binding(6) var reference: texture_2d<f32>;
@group(0) @binding(7) var signed_motion: texture_2d<f32>;

// The display target stores premultiplied sRGB. Integrating those bytes
// directly dulls highlights. Unassociate before conversion, weight by alpha.
fn radiance(c:vec4f)->vec4f {
    let rgb=clamp(c.rgb/max(c.a,0.00001),vec3f(0.),vec3f(1.));
    let linear=select(pow((rgb+0.055)/1.055,vec3f(2.4)),rgb/12.92,rgb<=vec3f(0.04045));
    return vec4f(linear*c.a,c.a);
}
fn display(c:vec4f)->vec4f {
    let rgb=max(c.rgb/max(c.a,0.00001),vec3f(0.));
    let encoded=select(1.055*pow(rgb,vec3f(1./2.4))-0.055,12.92*rgb,rgb<=vec3f(0.0031308));
    return vec4f(min(vec3f(1.),encoded)*c.a,c.a);
}

fn displacement(map:mat4x4f,uv:vec2f)->vec2f {
    let ndc=(uv-0.5)*vec2f(2.,-2.);
    let h=map*vec4f(ndc,0.,1.);
    if (h.w<0.00001) {return vec2f(0.);}
    return (h.xy/h.w-ndc)*vec2f(0.5,-0.5)*cfg.size.xy;
}

// A moving path can cross a different surface. The current and reference
// pictures tell us whether to sample along the path or at a fixed point.
struct Region {
    original: vec4f,
    base: vec4f,
    delta: vec2f,
    continuous: f32,
    change: f32,
    fixed_edge: f32,
    local_change: f32,
    speed: f32,
};

fn resolve_tap(region:Region,at:vec2f,tap:vec4f,backdrop:vec4f)->vec4f {
    var value=radiance(tap);
    if(region.continuous>=1. && region.local_change>=1. && region.fixed_edge<=0.) {
        return value;
    }
    let fixed=textureSampleLevel(reference,bilinear,at,0.);
    let drift=length(tap-fixed);
    let moving=smoothstep(0.009,0.10,drift);
    if(region.continuous>=1. && moving>=1. && region.local_change>=1. && region.fixed_edge<=0.) {
        return value;
    }
    let tracked=textureSampleLevel(reference,bilinear,at-region.delta,0.);
    let error=length(tap-tracked);
    let fit=1.-smoothstep(0.05,0.38,error);
    let change=max(region.change,moving);
    let trust=change*fit+(1.-fit)*moving*0.38;
    var accept=mix(trust,change,region.continuous);

    if (region.fixed_edge>0.) {
        // A bilinear tap on a silhouette contains two colors. Recover the
        // subject's coverage along the line between them. Substitute the
        // local background so a fixed edge doesn't travel with the blur.
        let mismatch=smoothstep(0.06,0.30,error)*region.fixed_edge;
        let still=(1.-smoothstep(0.055,0.22,drift))*mismatch;
        let edge=region.original-fixed;
        let contrast=dot(edge,edge);
        let coverage=clamp(dot(tap-fixed,edge)/max(contrast,0.00001),0.,1.);
        let residual=length(tap-mix(fixed,region.original,coverage));
        let partial=smoothstep(0.04,0.22,contrast)*mismatch*(1.-smoothstep(0.045,0.16,residual));
        value=mix(value,mix(backdrop,region.base,coverage),partial);
        accept*=1.-still;
    }
    // Keep a fast background from borrowing a slow foreground highlight.
    // Repeated colors on the same moving surface keep their original weight.
    let conflict=(1.-region.local_change)*smoothstep(0.15,0.48,error)*
        (1.-smoothstep(0.08,0.34,length(region.original-tracked)));
    if (conflict>0.) {
        let speed=length(textureSampleLevel(signed_motion,bilinear,at,0.).xy);
        let slower=1.-smoothstep(0.2,0.78,speed/max(0.2,region.speed));
        accept*=1.-conflict*slower;
    }
    return mix(backdrop,value,accept);
}

@fragment fn fs_main(@builtin(position) p:vec4f)->@location(0) vec4f {
    let original=textureLoad(image,vec2i(p.xy),0);
    let uv=p.xy/cfg.size.xy;
    let params=cfg.parameters[0]; // blend, exposure duration, sample limit, use field
    let phase=cfg.parameters[2]; // open fraction, separate transform for the second half
    var weight=params.x;
    var continuous=0.;
    var previous=vec2f(0.);
    var next=vec2f(0.);
    if(params.w>0.) {
        if (textureLoad(continuity,vec2i(0),0).r<0.5) {return original;}
        let field=textureSampleLevel(motion,bilinear,uv,0.);
        weight*=smoothstep(0.05,0.9,field.z);
        continuous=field.w;
        previous=field.xy;
        if(phase.x<0.) {
            let speed=length(field.xy);
            if (speed*params.y<0.2 || weight<0.001) {return original;}
            let a=field.xy/max(speed,0.0001);
            let axis=sqrt(clamp(0.5+0.5*vec2f(a.x,-a.x),vec2f(0.),vec2f(1.)))*
                vec2f(1.,select(-1.,1.,a.y>=0.));
            // Resolve orientation with the signed correspondence, including
            // flat colors where both directions have the same photometric cost.
            let local=textureSampleLevel(signed_motion,bilinear,uv,0.).xy;
            let path=axis*speed*select(-1.,1.,dot(axis,local)>=0.);
            previous=mix(local,path,continuous);
        }
        next=-previous;
    } else {
        previous=displacement(cfg.forward,uv);
        next=select(-previous,displacement(cfg.other,uv),phase.y>0.);
    }
    let pixels=max(length(previous),length(next))*params.y;
    if (pixels<0.2 || weight<0.001) {return original;}
    let count=i32(clamp(ceil(pixels*1.25),2.,params.z));
    let base=radiance(original);
    var background=base;
    let delta=previous/cfg.size.xy;
    var change=0.;
    var fixed_edge=0.;
    var local_change=1.;
    if (params.w>0.) {
        let old=textureLoad(reference,vec2i(p.xy),0);
        let was=textureSampleLevel(reference,bilinear,uv-delta,0.);
        let now=textureSampleLevel(image,bilinear,uv+delta,0.);
        change=smoothstep(0.012,0.10,length(original-old));
        local_change=change;
        // A saturated letter or highlight can match the previous frame by
        // coincidence. Test the surrounding footprint before accepting a
        // single-pixel "still" classification inside broad moving regions.
        if (continuous>0. && change<1.) {
            var changes=change;
            let radius=clamp(pixels*0.19,2.,10.)/cfg.size.xy;
            for (var i=0;i<4;i++) {
                let signs=vec2f(f32((i%2)*2-1),f32((i/2)*2-1));
                let q=uv+radius*signs;
                let a=textureSampleLevel(image,bilinear,q,0.);
                let b=textureSampleLevel(reference,bilinear,q,0.);
                changes+=smoothstep(0.032,0.16,length(a-b));
            }
            change=max(change,continuous*smoothstep(0.45,1.85,changes));
        }
        // A newly covered pixel follows the subject back, but the old
        // background doesn't follow it forward. Never move the floor
        // with a ball that is about to land on it.
        let covered=(1.-smoothstep(0.04,0.23,length(original-was)))*
                smoothstep(0.11,0.4,length(old-now));
        // Require a stationary endpoint across both pictures. A single
        // matching color inside a moving texture isn't sufficient evidence.
        let endpoint=textureSampleLevel(reference,bilinear,uv+delta,0.);
        fixed_edge=smoothstep(0.10,0.40,length(now-old))*
            (1.-smoothstep(0.065,0.24,length(now-endpoint)));
        background=mix(base,radiance(old),change*max(covered,fixed_edge));
    }
    let region=Region(original,base,delta,continuous,change,fixed_edge,local_change,length(previous));
    var sum=vec4f(0.);
    for(var i=0;i<count;i++){
        // Midpoints give the two sides equal weight even at small budgets.
        let t=(phase.x+(f32(i)+0.5)/f32(count))*params.y;
        let at=uv+select(previous,next,t<0.)*abs(t)/cfg.size.xy;
        if (params.w>0. || (all(at>=vec2f(0.)) && all(at<=vec2f(1.)))) {
            let sample=textureSampleLevel(image,bilinear,at,0.);
            if (params.w>0.) {
                sum+=resolve_tap(region,at,sample,select(base,background,t>0.));
            } else {
                sum+=radiance(sample);
            }
        }
    }
    return display(mix(base,sum/f32(count),weight));
}
