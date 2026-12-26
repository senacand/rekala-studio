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
    let _e53 = global;
    let _e57 = Controls._Size[1i];
    let _e66 = Controls._Size;
    let _e68 = (vec4<f32>(_e53.x, (_e57 - _e53.y), _e53.z, _e53.w).xy / _e66.xy);
    let _e70 = Controls._CanvasToLayer;
    let _e71 = transpose(_e70);
    let _e82 = Controls._Size[2i];
    let _e83 = (2f * _e82);
    let _e85 = ((_e68 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(_e83, -2f));
    let _e89 = (vec3<f32>(_e85.x, _e85.y, 1f) * mat3x3<f32>(_e71[0].xyz, _e71[1].xyz, _e71[2].xyz));
    let _e94 = (_e89.xy / vec2(max(0.000001f, _e89.z)));
    let _e98 = Controls._LayerSize[2i];
    let _e101 = Controls._LayerSize;
    let _e106 = ((_e94 / select(vec2<f32>(_e83, 2f), _e101.xy, vec2((_e98 > 0f)))) + vec2<f32>(0.5f, 0.5f));
    let _e107 = (_e94 * 540f);
    let _e110 = Controls.Clock[0i];
    let _e113 = Controls._B[1i];
    let _e117 = Controls._B[2i];
    let _e120 = floor((((_e110 * _e113) + _e117) * 12f));
    let _e124 = (floor((_e107 * 0.43f)) + (vec2<f32>(41f, 19f) * _e120));
    let _e129 = fract((floor((_e107 * 0.81f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e134 = (_e129 + vec3(dot(_e129, (_e129.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e143 = fract((_e124.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e148 = (_e143 + vec3(dot(_e143, (_e143.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e154 = fract(((_e148.x + _e148.y) * _e148.z));
    let _e158 = fract(((_e124 + vec2<f32>(37f, 37f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e163 = (_e158 + vec3(dot(_e158, (_e158.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e174 = Controls._A[0i];
    let _e179 = (_e68 + (((vec2<f32>(_e154, fract(((_e163.x + _e163.y) * _e163.z))) - vec2<f32>(0.5f, 0.5f)) * _e174) / vec2<f32>((_e82 * 1080f), 1080f)));
    let _e190 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e179.x, (1f - _e179.y)), 0f);
    let _e195 = (_e190.xyz / vec3(max(0.000001f, _e190.w)));
    let _e200 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e195.x, _e195.y, _e195.z, _e190.w), vec4((all((_e179 >= vec2<f32>(0f, 0f))) && all((_e179 <= vec2<f32>(1f, 1f))))));
    let _e209 = fract((vec2(floor(((_e107.y * 0.34f) + (_e120 * 0.31f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e214 = (_e209 + vec3(dot(_e209, (_e209.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e225 = Controls._A[3i];
    let _e236 = Controls._A[2i];
    let _e247 = Controls._A[1i];
    let _e249 = _e200.xyz;
    let _e253 = Controls._B[0i];
    let _e258 = mix(_e249, (_e249 * vec3<f32>(0.52f, 0.85f, 1f)), vec3((_e253 * (0.57f + (0.4f * _e154)))));
    let _e262 = ((_e200.w * (1f - smoothstep(-0.022f, 0.022f, (((mix(_e106.x, (1f - _e106.x), _e225) + (0.057f * (_e106.y - 0.5f))) + (0.03f * (fract(((_e214.x + _e214.y) * _e214.z)) - 0.5f))) - mix(-0.075f, 1.075f, _e236))))) * min(1f, mix(1f, ((0.45f + (0.32f * fract(((_e134.x + _e134.y) * _e134.z)))) + (0.45f * _e154)), _e247)));
    let _e268 = (vec4<f32>(_e258.x, _e258.y, _e258.z, _e262).xyz * _e262);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e268.x, _e268.y, _e268.z, _e262);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
