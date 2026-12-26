struct type_u002e_Controls {
    _Size: vec4<f32>,
    Clock: vec4<f32>,
    _A: vec4<f32>,
    _B: vec4<f32>,
    _C: vec4<f32>,
    _D: vec4<f32>,
    _Grade4_: vec4<f32>,
    _Grade5_: vec4<f32>,
    _Grade6_: vec4<f32>,
    _Grade7_: vec4<f32>,
    _Grade8_: vec4<f32>,
    _Grade9_: vec4<f32>,
    _Grade10_: vec4<f32>,
    _Grade11_: vec4<f32>,
    _Grade12_: vec4<f32>,
    _Grade13_: vec4<f32>,
    _Grade14_: vec4<f32>,
    _Grade15_: vec4<f32>,
    _Grade16_: vec4<f32>,
    _Grade17_: vec4<f32>,
    _LayerSize: vec4<f32>,
    _LayerToCanvas: mat4x4<f32>,
    _CanvasToLayer: mat4x4<f32>,
    Meter: array<vec4<f32>, 16>,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> in_u002e_var_u002e_TEXCOORD0_1: vec2<f32>;
var<private> in_u002e_var_u002e_TEXCOORD1_1: vec2<f32>;
var<private> in_u002e_var_u002e_TEXCOORD2_1: vec2<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e29 = in_u002e_var_u002e_TEXCOORD0_1;
    let _e30 = in_u002e_var_u002e_TEXCOORD1_1;
    let _e31 = in_u002e_var_u002e_TEXCOORD2_1;
    let _e34 = (_e29 / vec2(_e31.x));
    let _e39 = Controls._D[3i];
    let _e41 = clamp(-(dot(_e34, _e30)), 0f, (_e39 * 4f));
    let _e44 = length((_e34 + (_e30 * _e41)));
    let _e47 = Controls._B[3i];
    let _e52 = Controls._Size[1i];
    let _e55 = ((0.055f + (0.9f * _e47)) + (496.8f / (_e52 * _e31.x)));
    let _e60 = (1f - smoothstep(max(0f, (0.92f - _e55)), (1f + _e55), _e44));
    let _e64 = exp(((-(_e44) * _e44) * 0.49f));
    let _e85 = Controls._B[2i];
    let _e88 = Controls._C;
    let _e93 = mix(_e88.xyz, vec3<f32>(1f, 1f, 1f), vec3(((0.42f * _e85) * _e60)));
    let _e99 = clamp(((mix(((_e60 * 0.82f) + (0.24f * _e64)), (((0.38f * _e60) + (0.28f * _e64)) + (1.78f * exp(((min(abs(_e34.x), abs(_e34.y)) * -6f) - (dot(_e34, _e34) * 0.28f))))), _e85) * _e31.y) * exp((-0.48f * _e41))), 0f, 1f);
    let _e105 = (vec4<f32>(_e93.x, _e93.y, _e93.z, _e99).xyz * _e99);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e105.x, _e105.y, _e105.z, _e99);
    return;
}

@fragment 
fn fs_main(@location(0) in_u002e_var_u002e_TEXCOORD0_: vec2<f32>, @location(1) in_u002e_var_u002e_TEXCOORD1_: vec2<f32>, @location(2) in_u002e_var_u002e_TEXCOORD2_: vec2<f32>) -> @location(0) vec4<f32> {
    in_u002e_var_u002e_TEXCOORD0_1 = in_u002e_var_u002e_TEXCOORD0_;
    in_u002e_var_u002e_TEXCOORD1_1 = in_u002e_var_u002e_TEXCOORD1_;
    in_u002e_var_u002e_TEXCOORD2_1 = in_u002e_var_u002e_TEXCOORD2_;
    fs_main_1();
    let _e7 = out_u002e_var_u002e_SV_Target;
    return _e7;
}
