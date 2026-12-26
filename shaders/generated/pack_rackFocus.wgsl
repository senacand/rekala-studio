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
    var phi_376_: vec3<f32>;

    let _e53 = global;
    let _e57 = Controls._Size[1i];
    let _e66 = Controls._Size;
    let _e68 = (vec4<f32>(_e53.x, (_e57 - _e53.y), _e53.z, _e53.w).xy / _e66.xy);
    let _e71 = Controls._A[0i];
    let _e74 = Controls._Size[2i];
    let _e80 = ((vec2<f32>((1f / _e74), 1f) * 0.00056f) * (exp2(_e71) - 1f));
    let _e85 = clamp((_e71 + log2(max(0.08f, (_e57 * 0.00046296295f)))), 0f, 6f);
    let _e86 = (_e80 * vec2<f32>(0.97922283f, 0.2027873f));
    let _e90 = (_e68 + vec2<f32>(_e86.x, _e86.y));
    let _e95 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e90.x, (1f - _e90.y)), _e85);
    let _e100 = (_e95.xyz / vec3(max(0.000001f, _e95.w)));
    let _e104 = vec4<f32>(_e100.x, _e100.y, _e100.z, _e95.w);
    let _e106 = (_e104.xyz * _e95.w);
    let _e113 = (_e80 * vec2<f32>(0.5490228f, 0.8358074f));
    let _e117 = (_e68 + vec2<f32>(_e113.x, _e113.y));
    let _e122 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e117.x, (1f - _e117.y)), _e85);
    let _e127 = (_e122.xyz / vec3(max(0.000001f, _e122.w)));
    let _e131 = vec4<f32>(_e127.x, _e127.y, _e127.z, _e122.w);
    let _e133 = (_e131.xyz * _e122.w);
    let _e141 = (_e80 * vec2<f32>(-0.20278731f, 0.97922283f));
    let _e145 = (_e68 + vec2<f32>(_e141.x, _e141.y));
    let _e150 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e145.x, (1f - _e145.y)), _e85);
    let _e155 = (_e150.xyz / vec3(max(0.000001f, _e150.w)));
    let _e159 = vec4<f32>(_e155.x, _e155.y, _e155.z, _e150.w);
    let _e161 = (_e159.xyz * _e150.w);
    let _e169 = (_e80 * vec2<f32>(-0.8358074f, 0.54902273f));
    let _e173 = (_e68 + vec2<f32>(_e169.x, _e169.y));
    let _e178 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e173.x, (1f - _e173.y)), _e85);
    let _e183 = (_e178.xyz / vec3(max(0.000001f, _e178.w)));
    let _e187 = vec4<f32>(_e183.x, _e183.y, _e183.z, _e178.w);
    let _e189 = (_e187.xyz * _e178.w);
    let _e197 = (_e80 * vec2<f32>(-0.9792228f, -0.20278746f));
    let _e201 = (_e68 + vec2<f32>(_e197.x, _e197.y));
    let _e206 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e201.x, (1f - _e201.y)), _e85);
    let _e211 = (_e206.xyz / vec3(max(0.000001f, _e206.w)));
    let _e215 = vec4<f32>(_e211.x, _e211.y, _e211.z, _e206.w);
    let _e217 = (_e215.xyz * _e206.w);
    let _e225 = (_e80 * vec2<f32>(-0.5490226f, -0.8358075f));
    let _e229 = (_e68 + vec2<f32>(_e225.x, _e225.y));
    let _e234 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e229.x, (1f - _e229.y)), _e85);
    let _e239 = (_e234.xyz / vec3(max(0.000001f, _e234.w)));
    let _e243 = vec4<f32>(_e239.x, _e239.y, _e239.z, _e234.w);
    let _e245 = (_e243.xyz * _e234.w);
    let _e253 = (_e80 * vec2<f32>(0.20278738f, -0.9792228f));
    let _e257 = (_e68 + vec2<f32>(_e253.x, _e253.y));
    let _e262 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e257.x, (1f - _e257.y)), _e85);
    let _e267 = (_e262.xyz / vec3(max(0.000001f, _e262.w)));
    let _e271 = vec4<f32>(_e267.x, _e267.y, _e267.z, _e262.w);
    let _e273 = (_e271.xyz * _e262.w);
    let _e281 = (_e80 * vec2<f32>(0.83580756f, -0.5490225f));
    let _e285 = (_e68 + vec2<f32>(_e281.x, _e281.y));
    let _e290 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e285.x, (1f - _e285.y)), _e85);
    let _e295 = (_e290.xyz / vec3(max(0.000001f, _e290.w)));
    let _e299 = vec4<f32>(_e295.x, _e295.y, _e295.z, _e290.w);
    let _e301 = (_e299.xyz * _e290.w);
    let _e310 = (_e68 + vec2<f32>(0f, 0f).xy);
    let _e315 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e310.x, (1f - _e310.y)), _e85);
    let _e320 = (_e315.xyz / vec3(max(0.000001f, _e315.w)));
    let _e324 = vec4<f32>(_e320.x, _e320.y, _e320.z, _e315.w);
    let _e326 = (_e324.xyz * _e315.w);
    let _e333 = (((((((((vec4<f32>(_e106.x, _e106.y, _e106.z, _e104.w) * 0.099999994f) + (vec4<f32>(_e133.x, _e133.y, _e133.z, _e131.w) * 0.099999994f)) + (vec4<f32>(_e161.x, _e161.y, _e161.z, _e159.w) * 0.099999994f)) + (vec4<f32>(_e189.x, _e189.y, _e189.z, _e187.w) * 0.099999994f)) + (vec4<f32>(_e217.x, _e217.y, _e217.z, _e215.w) * 0.099999994f)) + (vec4<f32>(_e245.x, _e245.y, _e245.z, _e243.w) * 0.099999994f)) + (vec4<f32>(_e273.x, _e273.y, _e273.z, _e271.w) * 0.099999994f)) + (vec4<f32>(_e301.x, _e301.y, _e301.z, _e299.w) * 0.099999994f)) + (vec4<f32>(_e326.x, _e326.y, _e326.z, _e324.w) * 0.19999999f));
    let _e338 = (_e333.xyz / vec3(max(0.000001f, _e333.w)));
    let _e342 = (((_e68 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(_e74, 1f));
    let _e346 = Controls._A[3i];
    phi_376_ = _e338.xyz;
    if (_e346 > 0f) {
        let _e348 = (_e342 * _e346);
        let _e349 = (_e68 + _e348);
        let _e354 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e349.x, (1f - _e349.y)), _e85);
        let _e361 = (_e68 - _e348);
        let _e366 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e361.x, (1f - _e361.y)), _e85);
        let _e373 = vec2<f32>((_e354.xyz / vec3(max(0.000001f, _e354.w))).x, (_e366.xyz / vec3(max(0.000001f, _e366.w))).z);
        phi_376_ = vec3<f32>(_e373.x, _e338.y, _e373.y);
    }
    let _e379 = phi_376_;
    let _e382 = Controls._A[1i];
    let _e391 = Controls._A[2i];
    let _e393 = ((_e379 * (1f - ((0.39f * _e382) * smoothstep(0.53f, 2f, length(_e342))))) + (vec3<f32>(0.009f, 0.011f, 0.023f) * _e391));
    let _e399 = (vec4<f32>(_e393.x, _e393.y, _e393.z, _e333.w).xyz * _e333.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e399.x, _e399.y, _e399.z, _e333.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
