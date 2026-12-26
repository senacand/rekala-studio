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
    let _e53 = global;
    let _e57 = Controls._Size[1i];
    let _e66 = Controls._Size;
    let _e68 = (vec4<f32>(_e53.x, (_e57 - _e53.y), _e53.z, _e53.w).xy / _e66.xy);
    let _e70 = ((_e68 - vec2<f32>(0.5f, 0.5f)) * 2f);
    let _e73 = Controls._Size[2i];
    let _e79 = Controls._A[2i];
    let _e80 = (_e79 * 3.1f);
    let _e85 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e68.x, (1f - _e68.y)), _e80);
    let _e93 = vec4<f32>(f32(), (_e85.xyz / vec3(max(0.000001f, _e85.w))).y, f32(), _e85.w).xyz;
    let _e96 = Controls._B[0i];
    let _e97 = (_e70 * _e96);
    let _e98 = (_e68 + _e97);
    let _e103 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e98.x, (1f - _e98.y)), _e80);
    let _e113 = vec3<f32>((_e103.xyz / vec3(max(0.000001f, _e103.w))).x, _e93.y, _e93.z);
    let _e114 = (_e68 - _e97);
    let _e119 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e114.x, (1f - _e114.y)), _e80);
    let _e129 = vec3<f32>(_e113.x, _e113.y, (_e119.xyz / vec3(max(0.000001f, _e119.w))).z);
    let _e132 = Controls._A[0i];
    let _e135 = vec2<f32>((1f / _e73), 1f);
    let _e136 = (_e135 * 0.014625251f);
    let _e138 = (_e68 + (vec2<f32>(1f, 0.6f) * _e136));
    let _e143 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e138.x, (1f - _e138.y)), 4.8f);
    let _e148 = (_e143.xyz / vec3(max(0.000001f, _e143.w)));
    let _e155 = (_e68 + (vec2<f32>(-0.6f, 1f) * _e136));
    let _e160 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e155.x, (1f - _e155.y)), 4.8f);
    let _e165 = (_e160.xyz / vec3(max(0.000001f, _e160.w)));
    let _e173 = (_e68 + (vec2<f32>(-1f, -0.6f) * _e136));
    let _e178 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e173.x, (1f - _e173.y)), 4.8f);
    let _e183 = (_e178.xyz / vec3(max(0.000001f, _e178.w)));
    let _e191 = (_e68 + (vec2<f32>(0.6f, -1f) * _e136));
    let _e196 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e191.x, (1f - _e191.y)), 4.8f);
    let _e201 = (_e196.xyz / vec3(max(0.000001f, _e196.w)));
    let _e209 = (_e135 * 0.0042f);
    let _e211 = (_e68 + (vec2<f32>(1f, 0.6f) * _e209));
    let _e216 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e211.x, (1f - _e211.y)), 3f);
    let _e221 = (_e216.xyz / vec3(max(0.000001f, _e216.w)));
    let _e228 = (_e68 + (vec2<f32>(-0.6f, 1f) * _e209));
    let _e233 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e228.x, (1f - _e228.y)), 3f);
    let _e238 = (_e233.xyz / vec3(max(0.000001f, _e233.w)));
    let _e246 = (_e68 + (vec2<f32>(-1f, -0.6f) * _e209));
    let _e251 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e246.x, (1f - _e246.y)), 3f);
    let _e256 = (_e251.xyz / vec3(max(0.000001f, _e251.w)));
    let _e264 = (_e68 + (vec2<f32>(0.6f, -1f) * _e209));
    let _e269 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e264.x, (1f - _e264.y)), 3f);
    let _e274 = (_e269.xyz / vec3(max(0.000001f, _e269.w)));
    let _e281 = ((((vec4<f32>(_e221.x, _e221.y, _e221.z, _e216.w).xyz + vec4<f32>(_e238.x, _e238.y, _e238.z, _e233.w).xyz) + vec4<f32>(_e256.x, _e256.y, _e256.z, _e251.w).xyz) + vec4<f32>(_e274.x, _e274.y, _e274.z, _e269.w).xyz) * 0.25f);
    let _e297 = Controls._A[1i];
    let _e299 = (_e129 + (((vec3<f32>(1f, 1f, 1f) - _e129) * ((max(((_e281 * _e281) - vec3<f32>(0.057f, 0.057f, 0.057f)), vec3<f32>(0f, 0f, 0f)) * (0.12f + (0.14f * _e132))) + (pow(max((((((vec4<f32>(_e148.x, _e148.y, _e148.z, _e143.w).xyz + vec4<f32>(_e165.x, _e165.y, _e165.z, _e160.w).xyz) + vec4<f32>(_e183.x, _e183.y, _e183.z, _e178.w).xyz) + vec4<f32>(_e201.x, _e201.y, _e201.z, _e196.w).xyz) * 0.25f) - vec3<f32>(0.15f, 0.15f, 0.15f)), vec3<f32>(0f, 0f, 0f)), vec3<f32>(2f, 2f, 2f)) * 0.36f))) * _e297));
    let _e307 = Controls._A[3i];
    let _e314 = (mix(_e299, ((vec3<f32>(0.8f, 0.54f, 0.46f) * _e299) + vec3<f32>(0.2f, 0.083f, 0.036f)), vec3((0.075f * _e132))) * (1f - ((_e307 * (0.11f + (0.07f * (1f - _e132)))) * smoothstep(0.79f, 2.06f, length((_e70 * vec2<f32>(_e73, 1f)))))));
    let _e320 = (vec4<f32>(_e314.x, _e314.y, _e314.z, _e85.w).xyz * _e85.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e320.x, _e320.y, _e320.z, _e85.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
