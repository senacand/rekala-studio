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
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e65 = global;
    let _e69 = Controls._Size[1i];
    let _e79 = Controls._C[0i];
    let _e82 = Controls._B[3i];
    let _e85 = Controls.Clock[0i];
    let _e87 = (_e79 + (_e82 * _e85));
    let _e89 = Controls._Size;
    let _e91 = (vec4<f32>(_e65.x, (_e69 - _e65.y), _e65.z, _e65.w).xy / _e89.xy);
    let _e94 = Controls._A[0i];
    let _e97 = Controls._A[1i];
    let _e100 = Controls._A[2i];
    let _e103 = Controls._A[3i];
    let _e106 = Controls._B[0i];
    let _e109 = Controls._B[1i];
    let _e112 = Controls._B[2i];
    let _e116 = min(_e91.x, (1f - _e91.x));
    let _e121 = (1f - _e94);
    let _e127 = ((_e121 * 0.512f) + (((_e94 * _e121) * 0.37f) * (0.76f - sin(((_e91.y * 2.86f) + 0.37f)))));
    let _e128 = (_e127 - _e116);
    let _e133 = (_e116 / max(0.001f, (_e127 + 0.04f)));
    let _e144 = (((_e133 + (((_e94 * _e91.y) * _e91.y) * 0.078f)) + (0.007f * sin(((5.7f * _e91.y) + (8f * _e133))))) * _e100);
    let _e145 = (6.2831855f * _e144);
    let _e210 = mix(((((vec3<f32>(_e106, _e109, _e112) * mix(1f, (0.24f + (pow(clamp(((sin((_e145 + (0.32f * sin((_e144 * 3.43f))))) * 0.47f) + 0.51f), 0f, 1f), 0.72f) * 0.74f)), _e97)) + (((vec3<f32>(1f, 0.62f, 0.42f) * pow(max(0f, sin((_e145 - 0.75f))), 8f)) * 0.19f) * _e97)) * ((0.73f + (0.37f * (exp((-3.3f * pow((abs((_e91.x - 0.5f)) * 2f), 2f))) * (0.85f + (0.15f * cos(((_e91.y * 7f) + _e87))))))) + (0.14f * sin(((_e144 * 2.9f) + _e91.y))))) * (0.52f + (0.48f * smoothstep(-0.02f, 0.28f, _e91.y)))), mix(vec3<f32>(0.54f, 0.21f, 0.075f), vec3<f32>(1f, 0.89f, 0.56f), vec3((0.56f + (0.4f * sin((((48f * _e91.y) + select(1f, -1f, (_e91.x < 0.5f))) + _e87)))))), vec3((_e103 * max((1f - smoothstep(0.001f, 0.004f, abs((_e128 - 0.011f)))), (1f - smoothstep(0.0007f, 0.0018f, abs((_e128 - 0.018f))))))));
    let _e213 = Controls._Size[0i];
    let _e215 = max(0.0006f, (1.25f / _e213));
    let _e220 = ((1f - smoothstep(0.996f, 1f, _e94)) * smoothstep(-(_e215), _e215, _e128));
    let _e226 = (vec4<f32>(_e210.x, _e210.y, _e210.z, _e220).xyz * _e220);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e226.x, _e226.y, _e226.z, _e220);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
