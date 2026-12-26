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
    var phi_160_: vec3<f32>;

    let _e42 = global;
    let _e46 = Controls._Size[1i];
    let _e55 = Controls._Size;
    let _e57 = (vec4<f32>(_e42.x, (_e46 - _e42.y), _e42.z, _e42.w).xy / _e55.xy);
    let _e66 = textureSample(_Source, sampler_Source, vec2<f32>(_e57.x, (1f - _e57.y)));
    let _e71 = (_e66.xyz / vec3(max(0.000001f, _e66.w)));
    let _e76 = vec4<f32>(_e71.x, _e71.y, _e71.z, _e66.w).xyz;
    let _e79 = Controls._A[2i];
    let _e83 = Controls._B[0i];
    let _e86 = Controls.Clock[0i];
    let _e89 = Controls._A[3i];
    let _e91 = (_e83 + (_e86 * _e89));
    let _e108 = fract((vec2<f32>(floor(((((_e57 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(f32(), 1f)).y * 71f)), (_e79 + floor((_e91 * 15f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e113 = (_e108 + vec3(dot(_e108, (_e108.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e122 = ((_e76 * (0.84f + (0.1f * sin(((_e79 * 4.1f) + floor((_e91 * 5.4f))))))) + (vec3<f32>(0.013f, 0.049f, 0.083f) * step(0.917f, fract(((_e113.x + _e113.y) * _e113.z)))));
    let _e125 = Controls._A[0i];
    phi_160_ = _e122;
    if (_e125 > 0f) {
        let _e127 = clamp(_e125, 0f, 1f);
        phi_160_ = (mix(_e122, vec3<f32>(0.013f, 0.014f, 0.031f), vec3(_e127)) + ((((vec3<f32>(0.94f, 0.95f, 1f) * exp((-14161f * ((((_e57 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(f32(), 1f)).y * (((_e57 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(f32(), 1f)).y)))) * 4f) * _e127) * (1f - _e127)));
    }
    let _e140 = phi_160_;
    let _e143 = Controls._A[1i];
    let _e145 = mix(_e76, _e140, vec3(_e143));
    let _e151 = (vec4<f32>(_e145.x, _e145.y, _e145.z, _e66.w).xyz * _e66.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e151.x, _e151.y, _e151.z, _e66.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
