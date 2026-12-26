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
    let _e44 = global;
    let _e48 = Controls._Size[1i];
    let _e56 = vec4<f32>(_e44.x, (_e48 - _e44.y), _e44.z, _e44.w).xy;
    let _e57 = Controls._Size;
    let _e59 = (_e56 / _e57.xy);
    let _e62 = Controls._Size[2i];
    let _e66 = (((_e59 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(_e62, 1f));
    let _e71 = textureSample(_Source, sampler_Source, vec2<f32>(_e59.x, (1f - _e59.y)));
    let _e76 = (_e71.xyz / vec3(max(0.000001f, _e71.w)));
    let _e84 = Controls._B[1i];
    let _e87 = Controls.Clock[0i];
    let _e90 = Controls._B[0i];
    let _e94 = floor(((_e84 + (_e87 * _e90)) * 24f));
    let _e101 = fract(((_e56 + vec2<f32>((_e94 * 7.17f), (_e94 * 2.139f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e106 = (_e101 + vec3(dot(_e101, (_e101.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e116 = Controls._A[3i];
    let _e121 = Controls._A[0i];
    let _e129 = (1.54f * _e121);
    let _e135 = mix(vec4<f32>(_e76.x, _e76.y, _e76.z, _e71.w).xyz, vec3<f32>(0.013f, 0.014f, 0.031f), vec3((_e121 * smoothstep((1.22f - _e129), (1.52f - _e129), (abs((_e66.y - (0.11f * _e121))) + ((0.16f * _e66.x) * _e66.x))))));
    let _e138 = Controls._A[1i];
    let _e146 = Controls._A[2i];
    let _e151 = (mix((_e135 + ((vec3<f32>(0.99f, 0.91f, 0.85f) * _e138) * (vec3<f32>(1f, 1f, 1f) - (_e135 * 0.72f)))), vec3<f32>(0.018f, 0.027f, 0.047f), vec3(_e146)) + vec3((((fract(((_e106.x + _e106.y) * _e106.z)) - 0.5f) * _e116) * 0.022f)));
    let _e157 = (vec4<f32>(_e151.x, _e151.y, _e151.z, _e71.w).xyz * _e71.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e157.x, _e157.y, _e157.z, _e71.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
