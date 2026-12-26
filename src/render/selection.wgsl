// The selected geometry was drawn into an independent depth buffer.
// Composite a two-tone contour around its combined silhouette. There is
// no visible seam between adjacent material slots or between rig parts.
@group(0) @binding(0) var mask:texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) id:u32)->@builtin(position) vec4f {
    let v=array<vec2f,3>(vec2f(-1.,-1.),vec2f(3.,-1.),vec2f(-1.,3.));
    return vec4f(v[id],0.,1.);
}

@fragment fn fs_main(@builtin(position) at:vec4f)->@location(0) vec4f {
    let p=vec2i(at.xy);
    let last=vec2i(textureDimensions(mask))-1;
    let here=textureLoad(mask,p,0).r;
    var lo=here;
    var hi=here;
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let pixel=clamp(p+vec2i(x,y),vec2i(0),last);
            let a=textureLoad(mask,pixel,0).r;
            lo=min(lo,a);
            hi=max(hi,a);
        }
    }
    let weight=hi-lo;
    let color=mix(vec3f(0.03,0.07,0.08),vec3f(0.49,0.96,0.91),smoothstep(0.12,0.64,here));
    return vec4f(color*weight,weight);
}
