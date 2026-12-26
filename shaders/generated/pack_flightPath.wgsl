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
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e18 = in_u002e_var_u002e_TEXCOORD0_1;
    let _e24 = Controls._A[1i];
    let _e27 = ((abs(_e18.y) * (_e24 + 3f)) - _e24);
    let _e28 = fwidth(_e27);
    let _e30 = max(0.3f, (_e28 * 0.5f));
    let _e33 = Controls._A[2i];
    let _e37 = Controls._B[1i];
    let _e40 = Controls.Clock[0i];
    let _e43 = Controls._B[0i];
    let _e48 = fwidth(_e18.x);
    let _e51 = max(0.01f, ((_e48 * _e33) * 0.45f));
    let _e57 = Controls._A[3i];
    let _e66 = Controls._D[2i];
    let _e69 = Controls._D[3i];
    let _e72 = Controls._Grade4_[0i];
    let _e79 = Controls._A[0i];
    let _e81 = ((select((1f - smoothstep((_e57 - _e51), (_e57 + _e51), (abs((fract(((_e18.x * _e33) - (_e37 + (_e40 * _e43)))) - 0.5f)) * 2f))), 1f, (_e57 >= 0.999f)) * (1f - smoothstep(-(_e30), _e30, _e27))) * step(_e18.x, _e79));
    let _e84 = (vec4<f32>(_e66, _e69, _e72, _e81).xyz * _e81);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e84.x, _e84.y, _e84.z, _e81);
    return;
}

@fragment 
fn fs_main(@location(0) in_u002e_var_u002e_TEXCOORD0_: vec2<f32>) -> @location(0) vec4<f32> {
    in_u002e_var_u002e_TEXCOORD0_1 = in_u002e_var_u002e_TEXCOORD0_;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
