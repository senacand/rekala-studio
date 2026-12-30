// SPDX-License-Identifier: MPL-2.0
// Gate edits that are already baked into a single source movie. A fast pan
// changes many pixels too, so check how well the coarse field explains it.
// One GPU pixel controls the whole frame, with no synchronous CPU readback.
struct Info {
    size:vec4f,
    clock:vec4f,
    shutter:vec4f,
    grid:vec4f,
};
@group(0) @binding(0) var<uniform> cfg:Info;
@group(0) @binding(1) var image:texture_2d<f32>;
@group(0) @binding(2) var bilinear:sampler;
@group(0) @binding(3) var reference:texture_2d<f32>;
@group(0) @binding(5) var motion:texture_2d<f32>;

@fragment fn fs_main()->@location(0) vec4f {
    var different=0.;
    var mismatch=0.;
    var matches=0.;
    for(var i=0;i<144;i++) {
        let uv=(vec2f(f32(i%16),f32(i/16))+0.5)/vec2f(16.,9.);
        let base=textureSampleLevel(image,bilinear,uv,0.);
        let old=textureSampleLevel(reference,bilinear,uv,0.);
        let m=textureSampleLevel(motion,bilinear,uv,0.);
        let tracked=textureSampleLevel(reference,bilinear,uv-m.xy/cfg.size.xy,0.);
        let change=length(base-old);
        let error=min(change,length(base-tracked));
        different+=smoothstep(0.06,0.23,change);
        mismatch+=min(1.,error);
        matches+=m.z;
    }
    let cut=different>144.*0.55 && mismatch>144.*0.115 && matches<144.*0.40;
    return vec4f(select(1.,0.,cut));
}
