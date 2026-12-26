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
    let _e52 = global;
    let _e56 = Controls._Size[1i];
    let _e65 = Controls._Size;
    let _e67 = (vec4<f32>(_e52.x, (_e56 - _e52.y), _e52.z, _e52.w).xy / _e65.xy);
    let _e73 = Controls._B[1i];
    let _e76 = Controls.Clock[0i];
    let _e79 = Controls._B[0i];
    let _e81 = (_e73 + (_e76 * _e79));
    let _e90 = fract((vec2<f32>(floor((((_e67 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(f32(), -2f)).y * 307f)), floor((_e81 * 45f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e95 = (_e90 + vec3(dot(_e90, (_e90.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e101 = fract(((_e95.x + _e95.y) * _e95.z));
    let _e109 = fract((vec2<f32>(floor((((_e67 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(f32(), -2f)).y * 13f)), floor((_e81 * 22f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e114 = (_e109 + vec3(dot(_e109, (_e109.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e120 = fract(((_e114.x + _e114.y) * _e114.z));
    let _e123 = Controls._A[0i];
    let _e126 = (_e123 * (0.75f + (0.5f * _e120)));
    let _e135 = (_e67.x + ((_e126 * (((_e120 - 0.5f) * 0.045f) + ((_e101 - 0.5f) * 0.012f))) * 0.39f));
    let _e138 = vec2<f32>(_e135, _e67.y);
    let _e145 = Controls._A[1i];
    let _e147 = vec2<f32>((((_e126 * (0.027f + (0.011f * _e101))) * 0.25f) * _e145), 0f);
    let _e156 = vec2<f32>(_e135, (1f - _e67.y));
    let _e157 = textureSampleLevel(_Source, sampler_Source, _e156, 0f);
    let _e162 = (_e157.xyz / vec3(max(0.000001f, _e157.w)));
    let _e167 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e162.x, _e162.y, _e162.z, _e157.w), vec4((all((_e138 >= vec2<f32>(0f, 0f))) && all((_e138 <= vec2<f32>(1f, 1f))))));
    let _e168 = (_e138 + _e147);
    let _e179 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e168.x, (1f - _e168.y)), 0f);
    let _e187 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>((_e179.xyz / vec3(max(0.000001f, _e179.w))).x, f32(), f32(), _e179.w), vec4((all((_e168 >= vec2<f32>(0f, 0f))) && all((_e168 <= vec2<f32>(1f, 1f))))));
    let _e188 = (_e138 - _e147);
    let _e199 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e188.x, (1f - _e188.y)), 0f);
    let _e207 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), (_e199.xyz / vec3(max(0.000001f, _e199.w))).z, _e199.w), vec4((all((_e188 >= vec2<f32>(0f, 0f))) && all((_e188 <= vec2<f32>(1f, 1f))))));
    let _e215 = Controls._A[3i];
    let _e218 = textureSampleLevel(_Source, sampler_Source, _e156, log2((_e56 * 0.025f)));
    let _e223 = textureSampleLevel(_Source, sampler_Source, _e156, log2((_e56 * 0.0625f)));
    let _e230 = Controls._A[2i];
    let _e257 = (((mix(_e167.xyz, vec3<f32>(_e187.x, _e167.y, _e207.z), vec3(clamp(_e126, 0f, 1f))) * (1f - (_e230 * ((0.016f - (0.016f * sin((((_e67 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(f32(), -2f)).y * 853f)))) + ((0.11f * _e126) * _e101))))) * _e167.w) + ((vec3((_e215 * ((0.23f * _e218.w) + (0.051f * _e223.w)))) + (((vec3<f32>(1f, 0.055f, 0.46f) * _e187.w) + (vec3<f32>(0.03f, 0.7f, 1f) * _e207.w)) * (_e126 * 0.83f))) * (1f - _e167.w)));
    let _e264 = clamp(max(_e167.w, max(_e257.x, max(_e257.y, _e257.z))), 0f, 1f);
    let _e267 = (_e257 / vec3(max(0.001f, _e264)));
    let _e273 = (vec4<f32>(_e267.x, _e267.y, _e267.z, _e264).xyz * _e264);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e273.x, _e273.y, _e273.z, _e264);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
