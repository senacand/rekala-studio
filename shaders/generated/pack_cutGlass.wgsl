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
    let _e77 = global;
    let _e81 = Controls._Size[1i];
    let _e89 = vec4<f32>(_e77.x, (_e81 - _e77.y), _e77.z, _e77.w).xy;
    let _e90 = Controls._Size;
    let _e96 = Controls._Size[2i];
    let _e99 = (((_e89 / _e90.xy) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e96), -2f));
    let _e102 = Controls._B[1i];
    let _e105 = Controls.Clock[0i];
    let _e108 = Controls._B[0i];
    let _e110 = (_e102 + (_e105 * _e108));
    let _e112 = floor((_e110 * 24f));
    let _e117 = fract(((_e89 + vec2(_e112)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e122 = (_e117 + vec3(dot(_e117, (_e117.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e129 = (fract(((_e122.x + _e122.y) * _e122.z)) - 0.5f);
    let _e137 = fract((vec2<f32>(floor((_e99.y * 205f)), (_e112 * 1.15f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e142 = (_e137 + vec3(dot(_e137, (_e137.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e150 = length(_e99);
    let _e153 = atan2(_e99.y, (_e99.x + 0.000001f));
    let _e154 = (_e153 * 4f);
    let _e167 = (((_e150 + (0.016f * sin((_e154 + (0.65f * _e110))))) + (0.033f * sin(((3f * _e153) + (_e110 * 0.31f))))) + (0.003f * (fract(((_e142.x + _e142.y) * _e142.z)) - 0.5f)));
    let _e170 = Controls._A[0i];
    let _e171 = (_e167 - _e170);
    let _e172 = (_e171 - 0.105f);
    let _e177 = (_e171 - 0.114f);
    let _e183 = (_e171 - 0.326f);
    let _e189 = (_e171 - 0.633f);
    let _e218 = Controls._A[3i];
    let _e222 = (0.35f + clamp((((0.52f * cos(((_e154 + (8f * _e167)) - (_e110 * 0.6f)))) + 0.38f) + (0.22f * _e218)), 0f, 1f));
    let _e225 = (_e171 + 0.017f);
    let _e232 = (_e171 - 0.61f);
    let _e237 = ((((vec3<f32>(0.84f, 0.938f, 1f) * (((((exp((-49f * (_e172 * _e172))) * 0.124f) + (exp((-2209f * (_e177 * _e177))) * 0.047f)) + (exp((-361f * (_e183 * _e183))) * 0.078f)) + (exp((-49f * (_e189 * _e189))) * 0.093f)) * ((0.65f + (0.21f * sin(((6f * _e153) + sin((_e110 * 0.64f)))))) + (0.2f * cos(((11f * _e153) + (7f * _e171))))))) * _e222) + ((vec3<f32>(0.049f, 0.057f, 0.082f) * exp((-2601f * (_e225 * _e225)))) * _e222)) + (vec3<f32>(0.049f, 0.044f, 0.067f) * exp((-9.9856f * (_e232 * _e232)))));
    let _e250 = Controls._A[2i];
    let _e255 = Controls._A[1i];
    let _e256 = (mix((_e237 + vec3((_e129 * 0.016f))), (((vec3<f32>(0.11f, 0.121f, 0.1364f) * smoothstep(0.32f, 1.51f, _e150)) + (_e237 * 1.76f)) + vec3((_e129 * 0.024f))), vec3(_e250)) * _e255);
    let _e262 = clamp(max(_e256.x, max(_e256.y, _e256.z)), 0f, 1f);
    let _e265 = (_e256 / vec3(max(0.00001f, _e262)));
    let _e271 = (vec4<f32>(_e265.x, _e265.y, _e265.z, _e262).xyz * _e262);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e271.x, _e271.y, _e271.z, _e262);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
