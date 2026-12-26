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
    let _e35 = global;
    let _e39 = Controls._Size[1i];
    let _e48 = Controls._Size;
    let _e50 = (vec4<f32>(_e35.x, (_e39 - _e35.y), _e35.z, _e35.w).xy / _e48.xy);
    let _e55 = textureSample(_Source, sampler_Source, vec2<f32>(_e50.x, (1f - _e50.y)));
    let _e60 = (_e55.xyz / vec3(max(0.000001f, _e55.w)));
    let _e68 = Controls._Size[2i];
    let _e74 = Controls._A[0i];
    let _e75 = radians(_e74);
    let _e76 = cos(_e75);
    let _e77 = sin(_e75);
    let _e82 = (((_e50 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e68), -2f)) * mat2x2<f32>(vec2<f32>(_e76, -(_e77)), vec2<f32>(_e77, _e76)));
    let _e86 = Controls._A[3i];
    let _e90 = Controls.Clock[0i];
    let _e93 = Controls._C[2i];
    let _e97 = Controls._C[3i];
    let _e101 = ((_e82.y + _e86) + (0.033f * sin(((_e90 * _e93) + _e97))));
    let _e105 = Controls._B[0i];
    let _e112 = Controls._A[1i];
    let _e116 = abs((fract((((_e101 + ((_e82.x * _e105) * _e101)) * 0.5f) * _e112)) - 0.5f));
    let _e119 = Controls._B[1i];
    let _e121 = fwidth(_e116);
    let _e124 = max(0.0001f, ((_e119 * 0.174f) + abs(_e121)));
    let _e127 = Controls._A[2i];
    let _e128 = (0.5f * _e127);
    let _e135 = Controls._B[2i];
    let _e143 = Controls._B[3i];
    let _e144 = vec3(_e143);
    let _e146 = vec4<f32>(_e60.x, _e60.y, _e60.z, _e55.w).xyz;
    let _e153 = Controls._C[0i];
    let _e160 = Controls._C[1i];
    let _e162 = mix(_e146, mix((_e146 * mix(vec3<f32>(0.62f, 0.51f, 0.48f), vec3<f32>(0.42f, 0.51f, 0.72f), _e144)), (_e146 + (((vec3<f32>(1f, 1f, 1f) - _e146) * mix(vec3<f32>(0.41f, 0.78f, 1f), vec3<f32>(1f, 0.68f, 0.38f), _e144)) * _e153)), vec3(((1f - smoothstep((_e128 - _e124), (_e128 + _e124), _e116)) * (1f - smoothstep((_e135 - 0.28f), (_e135 + 0.28f), _e82.x))))), vec3(_e160));
    let _e168 = (vec4<f32>(_e162.x, _e162.y, _e162.z, _e55.w).xyz * _e55.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e168.x, _e168.y, _e168.z, _e55.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
