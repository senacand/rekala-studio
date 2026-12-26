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
    let _e37 = global;
    let _e41 = Controls._Size[1i];
    let _e50 = Controls._Size;
    let _e52 = (vec4<f32>(_e37.x, (_e41 - _e37.y), _e37.z, _e37.w).xy / _e50.xy);
    let _e56 = Controls._Size[2i];
    let _e57 = (2f * _e56);
    let _e62 = Controls._B[3i];
    let _e65 = Controls.Clock[0i];
    let _e68 = Controls._B[2i];
    let _e72 = floor(((_e62 + (_e65 * _e68)) * 24f));
    let _e80 = fract((vec2<f32>(floor((((_e52 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(_e57, -2f)).y * 205f)), (_e72 * 1.15f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e85 = (_e80 + vec3(dot(_e80, (_e80.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e98 = fract((vec2<f32>(floor((((_e52 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(_e57, -2f)).y * 355f)), _e72).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e103 = (_e98 + vec3(dot(_e98, (_e98.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e110 = (fract(((_e103.x + _e103.y) * _e103.z)) - 0.5f);
    let _e113 = Controls._A[2i];
    let _e119 = Controls._A[3i];
    let _e124 = (_e52 + vec2<f32>((((((fract(((_e85.x + _e85.y) * _e85.z)) - 0.5f) * _e113) * 0.0018518518f) + ((_e110 * 0.084f) * _e119)) / _e57), 0f));
    let _e127 = Controls._A[0i];
    let _e130 = Controls._A[1i];
    let _e135 = (vec2<f32>(_e127, -(_e130)) / vec2<f32>((1080f * _e56), 1080f));
    let _e146 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e124.x, (1f - _e124.y)), 0f);
    let _e151 = (_e146.xyz / vec3(max(0.000001f, _e146.w)));
    let _e156 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e151.x, _e151.y, _e151.z, _e146.w), vec4((all((_e124 >= vec2<f32>(0f, 0f))) && all((_e124 <= vec2<f32>(1f, 1f))))));
    let _e157 = (_e124 + _e135);
    let _e168 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e157.x, (1f - _e157.y)), 0f);
    let _e173 = (_e168.xyz / vec3(max(0.000001f, _e168.w)));
    let _e178 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e173.x, _e173.y, _e173.z, _e168.w), vec4((all((_e157 >= vec2<f32>(0f, 0f))) && all((_e157 <= vec2<f32>(1f, 1f))))));
    let _e179 = (_e124 - _e135);
    let _e190 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e179.x, (1f - _e179.y)), 0f);
    let _e195 = (_e190.xyz / vec3(max(0.000001f, _e190.w)));
    let _e200 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e195.x, _e195.y, _e195.z, _e190.w), vec4((all((_e179 >= vec2<f32>(0f, 0f))) && all((_e179 <= vec2<f32>(1f, 1f))))));
    let _e206 = max(_e178.w, max(_e156.w, _e200.w));
    let _e216 = Controls._B[0i];
    let _e234 = Controls._B[1i];
    let _e240 = ((mix(select(select(_e200.xyz, _e178.xyz, vec3((_e178.w > 0f))), _e156.xyz, vec3((_e156.w > 0.001f))), vec3<f32>(_e178.x, _e156.y, _e200.z), vec3(_e234)) * vec3<f32>(_e178.w, _e156.w, _e200.w)) / vec3(max(0.00001f, _e206)));
    let _e241 = (_e206 * ((1f - _e119) * mix(1f, clamp(((0.88f + (_e110 * 0.39f)) - (_e119 * abs(_e110))), 0f, 1f), _e216)));
    let _e247 = (vec4<f32>(_e240.x, _e240.y, _e240.z, _e241).xyz * _e241);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e247.x, _e247.y, _e247.z, _e241);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
