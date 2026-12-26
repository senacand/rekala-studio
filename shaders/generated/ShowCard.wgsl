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
@group(0) @binding(1) 
var _Source: texture_2d<f32>;
@group(0) @binding(2) 
var sampler_Source: sampler;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e18 = global;
    let _e22 = Controls._Size[1i];
    let _e30 = vec4<f32>(_e18.x, (_e22 - _e18.y), _e18.z, _e18.w).xy;
    let _e31 = Controls._Size;
    let _e33 = (_e30 / _e31.xy);
    let _e38 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e33.x, (1f - _e33.y)), 0f);
    let _e43 = (_e38.xyz / vec3(max(0.000001f, _e38.w)));
    let _e49 = floor((_e30 * vec2<f32>(0.083333336f, 0.083333336f)));
    let _e55 = (fract(((_e49.x + _e49.y) * 0.5f)) * 0.18f);
    let _e62 = mix(vec3<f32>((0.13f + _e55), (_e55 + 0.14199999f), (_e55 + 0.166f)), vec4<f32>(_e43.x, _e43.y, _e43.z, _e38.w).xyz, vec3(_e38.w));
    let _e68 = (vec4<f32>(_e62.x, _e62.y, _e62.z, 1f).xyz * 1f);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e68.x, _e68.y, _e68.z, 1f);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
