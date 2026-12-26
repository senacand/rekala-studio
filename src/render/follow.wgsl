// One workgroup measures the current layer or camera on a normalized 64x64
// grid. This pass never depends on the previous playhead position.
struct Search {
    center_radius_aspect:vec4f,
    color_tolerance:vec4f,
}
@group(0) @binding(0) var<uniform> region:Search;
@group(0) @binding(1) var src:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
@group(0) @binding(3) var moment:texture_storage_2d<rgba16float,write>;
var<workgroup> contributions:array<vec3f,128>;

@compute @workgroup_size(128)
fn main(@builtin(local_invocation_index) lane:u32){
    var sum=vec3f(0.);
    let area=region.center_radius_aspect;
    let key=region.color_tolerance;
    for(var index=lane;index<4096u;index+=128u){
        let q=(vec2f(f32(index%64u),f32(index/64u))+0.5)/32.-1.;
        let uv=0.5+0.5*(area.xy+q*area.z)/vec2f(area.w,-1.);
        if all(uv>=vec2f(0.))&&all(uv<=vec2f(1.)){
            let color=textureSampleLevel(src,linear_sampler,uv,0.);
            let err=distance(color.rgb/max(0.000001,color.a),key.rgb);
            let match_weight=1.-smoothstep(0.42*key.w,key.w,err);
            let visibility=color.a*match_weight*(1.-smoothstep(0.76,1.,length(q)));
            sum+=vec3f(q,1.)*visibility;
        }
    }
    contributions[lane]=sum;
    for(var width=64u;width>0u;width/=2u){
        workgroupBarrier();
        if lane<width{contributions[lane]+=contributions[lane+width];}
    }
    if lane==0u{textureStore(moment,vec2u(0),vec4f(contributions[0]/4096.,1.));}
}
