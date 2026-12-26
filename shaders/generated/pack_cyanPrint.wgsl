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
@group(0) @binding(5) 
var _Subject: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e49 = global;
    let _e53 = Controls._Size[1i];
    let _e61 = vec4<f32>(_e49.x, (_e53 - _e49.y), _e49.z, _e49.w).xy;
    let _e62 = Controls._Size;
    let _e64 = (_e61 / _e62.xy);
    let _e67 = Controls._Size[2i];
    let _e69 = (_e64 - vec2<f32>(0.5f, 0.5f));
    let _e71 = ((_e69 * 2f) * vec2<f32>(_e67, 1f));
    let _e76 = textureSample(_Source, sampler_Source, vec2<f32>(_e64.x, (1f - _e64.y)));
    let _e81 = (_e76.xyz / vec3(max(0.000001f, _e76.w)));
    let _e88 = Controls.Clock[0i];
    let _e91 = Controls._C[0i];
    let _e95 = Controls._C[1i];
    let _e103 = fract(((_e61 + vec2(floor((((_e88 * _e91) + _e95) * 24f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e108 = (_e103 + vec3(dot(_e103, (_e103.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e117 = (vec2<f32>(0.5f, 0.5f) + (_e69 * 0.93f));
    let _e121 = vec2<f32>(_e117.x, (1f - _e117.y));
    let _e122 = textureSampleLevel(_Subject, sampler_Source, _e121, 0f);
    let _e124 = textureSampleLevel(_Source, sampler_Source, _e121, 0f);
    let _e129 = (_e124.xyz / vec3(max(0.000001f, _e124.w)));
    let _e138 = Controls._A[2i];
    let _e141 = Controls._A[3i];
    let _e142 = (_e138 - _e141);
    let _e143 = (_e138 + _e141);
    let _e144 = smoothstep(_e142, _e143, dot(vec4<f32>(_e129.x, _e129.y, _e129.z, _e124.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e147 = Controls._A[1i];
    let _e148 = (_e147 < 0.5f);
    let _e149 = (_e147 > 1.5f);
    let _e156 = Controls._A[0i];
    let _e159 = (_e117 + vec2<f32>((_e156 / _e67), 0.003f));
    let _e163 = vec2<f32>(_e159.x, (1f - _e159.y));
    let _e164 = textureSampleLevel(_Subject, sampler_Source, _e163, 0f);
    let _e166 = textureSampleLevel(_Source, sampler_Source, _e163, 0f);
    let _e171 = (_e166.xyz / vec3(max(0.000001f, _e166.w)));
    let _e178 = smoothstep(_e142, _e143, dot(vec4<f32>(_e171.x, _e171.y, _e171.z, _e166.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e190 = length(_e71);
    let _e202 = Controls._B[0i];
    let _e205 = Controls._B[1i];
    let _e208 = Controls._B[2i];
    let _e214 = Controls._B[3i];
    let _e217 = (mix(mix((mix(vec3<f32>(0.036f, 0.249f, 0.424f), vec3<f32>(0.15f, 0.76f, 0.882f), vec3(((0.46f + (0.35f * _e64.y)) + (0.14f * _e71.x)))) + vec3((0.115f * exp((-0.7744f * (_e190 * _e190)))))), vec3<f32>(0.055f, 0.18f, 0.35f), vec3((0.89f * select((select(_e178, (1f - _e178), _e149) * _e166.w), _e164.w, _e148)))), vec3<f32>(_e202, _e205, _e208), vec3(select((select(_e144, (1f - _e144), _e149) * _e124.w), _e122.w, _e148))) + vec3(((fract(((_e108.x + _e108.y) * _e108.z)) - 0.5f) * _e214)));
    let _e224 = Controls._C[2i];
    let _e226 = mix(vec4<f32>(_e81.x, _e81.y, _e81.z, _e76.w), vec4<f32>(_e217.x, _e217.y, _e217.z, 1f), vec4(_e224));
    let _e229 = (_e226.xyz * _e226.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e229.x, _e229.y, _e229.z, _e226.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
