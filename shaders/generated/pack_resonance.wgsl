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
    let _e84 = global;
    let _e88 = Controls._Size[1i];
    let _e97 = Controls._Size;
    let _e103 = Controls._Size[2i];
    let _e106 = (((vec4<f32>(_e84.x, (_e88 - _e84.y), _e84.z, _e84.w).xy / _e97.xy) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e103), -2f));
    let _e112 = Controls._C[0i];
    let _e115 = Controls.Clock[0i];
    let _e118 = Controls._B[3i];
    let _e120 = (_e112 + (_e115 * _e118));
    let _e127 = fract((vec2<f32>(floor((_e106.y * 205f)), (floor((_e120 * 24f)) * 1.15f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e132 = (_e127 + vec3(dot(_e127, (_e127.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e139 = (fract(((_e132.x + _e132.y) * _e132.z)) - 0.5f);
    let _e140 = length(_e106);
    let _e143 = atan2(_e106.y, (_e106.x + 0.000001f));
    let _e144 = fwidth(_e140);
    let _e146 = max(0.0038f, (_e144 * 1.48f));
    let _e151 = (_e140 + ((0.00093f * _e139) * min(1f, (_e140 * 5f))));
    let _e154 = Controls._A[2i];
    let _e157 = Controls._A[0i];
    let _e159 = (_e157 * mix(0.245f, 0.223f, _e154));
    let _e162 = Controls._B[0i];
    let _e166 = Controls._B[1i];
    let _e170 = Controls._A[3i];
    let _e171 = (_e140 - _e157);
    let _e223 = sin(_e143);
    let _e246 = Controls._A[1i];
    let _e249 = ((0.02f + (0.037f * _e246)) * (((sin(((57f * _e143) + (4f * _e120))) * sin(((39f * _e143) - (2f * _e120)))) + (0.7f * sin(((133f * _e143) + _e120)))) + (0.42f * cos(((93f * _e143) - (8f * _e120))))));
    let _e252 = Controls._B[2i];
    let _e253 = (1f - _e252);
    let _e255 = (_e253 * smoothstep(0.05f, 0.48f, _e223));
    let _e276 = asin(clamp(_e223, -1f, 1f));
    let _e283 = (_e276 - (0.035f + (0.012f * sin(_e120))));
    let _e319 = ((((vec3<f32>(0.83f, 0.88f, 0.93f) * clamp(((((((((1f - smoothstep(0f, _e146, abs(_e171))) * (0.31f + (0.69f * _e170))) + ((1f - smoothstep(0f, _e146, abs((_e151 - (_e157 * 0.812f))))) * (0.38f + (0.54f * _e170)))) + ((1f - _e166) * (((1f - smoothstep(0f, _e146, abs((_e151 - (_e157 * 0.731f))))) * 0.92f) + ((1f - smoothstep(0f, (_e146 * 0.75f), abs((_e151 - (_e157 * 0.79f))))) * 0.49f)))) + ((1f - _e162) * (((1f - smoothstep(0f, _e146, abs((_e151 - _e159)))) + (0.87f * (1f - smoothstep(0f, _e146, abs((_e151 - (_e159 * 2.06f))))))) + (0.84f * (1f - smoothstep(0f, _e146, abs((_e151 - (_e159 * 2.34f))))))))) + (_e255 * (1f - smoothstep(0f, (1.15f * _e146), abs((_e151 - (_e159 * (1.39f + _e249)))))))) + ((_e255 * (1f - smoothstep(0f, _e146, abs((_e151 - (_e159 * (1.82f - (1.2f * _e249)))))))) * 0.76f)) + (((_e253 * (1f - smoothstep(0.386f, 0.66f, _e276))) * smoothstep(0f, 0.056f, _e283)) * (1f - smoothstep(0f, (_e146 * 43f), abs((length(vec2<f32>((((_e151 / _e159) - 1.61f) * 6.060606f), (((_e283 - (0.117f * floor((_e283 * 8.5470085f)))) - 0.0585f) * 31.249998f))) - 1f)))))), 0f, 1f)) * (0.87f + (0.12f * _e139))) + vec3(((0.023f * exp((-1296f * (_e171 * _e171)))) * _e246))) * (1f - (0.97f * smoothstep(0.99f, 1.39f, _e140))));
    let _e325 = clamp(max(_e319.x, max(_e319.y, _e319.z)), 0f, 1f);
    let _e328 = (_e319 / vec3(max(0.00001f, _e325)));
    let _e334 = (vec4<f32>(_e328.x, _e328.y, _e328.z, _e325).xyz * _e325);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e334.x, _e334.y, _e334.z, _e325);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
