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
var<private> in_u002e_var_u002e_COLOR0_1: vec4<f32>;
var<private> in_u002e_var_u002e_TEXCOORD1_1: vec3<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_121_: f32;

    let _e42 = in_u002e_var_u002e_TEXCOORD0_1;
    let _e43 = in_u002e_var_u002e_COLOR0_1;
    let _e44 = in_u002e_var_u002e_TEXCOORD1_1;
    let _e48 = atan2(_e42.y, (_e42.x + 0.000001f));
    let _e51 = (_e44.x < 0.61f);
    let _e70 = fract((floor(((_e42 * 73f) + vec2((_e44.z * 31f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e75 = (_e70 + vec3(dot(_e70, (_e70.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e82 = (fract(((_e75.x + _e75.y) * _e75.z)) - 0.5f);
    let _e90 = ((length(_e42) - mix(select(0.52f, 0.29999998f, _e51), 0.91f, pow(abs(cos(((select(5f, 4f, _e51) * _e48) * 0.5f))), select(1.52f, 3.8f, _e51)))) + ((_e82 * 0.03f) + (0.021f * sin(((_e48 * 10f) + (_e44.z * 7f))))));
    let _e94 = Controls._B[1i];
    phi_121_ = _e90;
    if (_e44.y < _e94) {
        phi_121_ = (abs(_e90) - 0.084f);
    }
    let _e99 = phi_121_;
    let _e100 = fwidth(_e99);
    let _e101 = clamp(_e100, 0.023f, 0.54f);
    let _e112 = Controls._B[2i];
    let _e113 = ((0.45f * exp((max(0f, _e99) * -6f))) * _e112);
    let _e116 = (_e43.xyz + vec3(_e113));
    let _e122 = ((((1f - smoothstep((_e101 * -0.6f), (_e101 * 0.64f), _e99)) * (0.94f + (0.12f * _e82))) + _e113) * _e43.w);
    let _e128 = (vec4<f32>(_e116.x, _e116.y, _e116.z, _e122).xyz * _e122);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e128.x, _e128.y, _e128.z, _e122);
    return;
}

@fragment 
fn fs_main(@location(0) in_u002e_var_u002e_TEXCOORD0_: vec2<f32>, @location(1) @interpolate(flat) in_u002e_var_u002e_COLOR0_: vec4<f32>, @location(2) @interpolate(flat) in_u002e_var_u002e_TEXCOORD1_: vec3<f32>) -> @location(0) vec4<f32> {
    in_u002e_var_u002e_TEXCOORD0_1 = in_u002e_var_u002e_TEXCOORD0_;
    in_u002e_var_u002e_COLOR0_1 = in_u002e_var_u002e_COLOR0_;
    in_u002e_var_u002e_TEXCOORD1_1 = in_u002e_var_u002e_TEXCOORD1_;
    fs_main_1();
    let _e7 = out_u002e_var_u002e_SV_Target;
    return _e7;
}
