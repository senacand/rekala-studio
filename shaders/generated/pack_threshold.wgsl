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
    var phi_170_: vec2<f32>;

    let _e82 = global;
    let _e86 = Controls._Size[1i];
    let _e95 = Controls._Size;
    let _e97 = (vec4<f32>(_e82.x, (_e86 - _e82.y), _e82.z, _e82.w).xy / _e95.xy);
    let _e100 = Controls._Size[2i];
    let _e104 = (((_e97 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(_e100, 1f));
    let _e108 = vec2<f32>(_e97.x, (1f - _e97.y));
    let _e109 = textureSample(_Source, sampler_Source, _e108);
    let _e114 = (_e109.xyz / vec3(max(0.000001f, _e109.w)));
    let _e121 = Controls._B[0i];
    let _e123 = textureSampleLevel(_Source, sampler_Source, _e108, (_e121 * 3.1f));
    let _e128 = (_e123.xyz / vec3(max(0.000001f, _e123.w)));
    let _e136 = Controls._A[0i];
    let _e141 = Controls._A[1i];
    phi_170_ = _e97;
    if (_e141 > 0.5f) {
        phi_170_ = vec2<f32>((1f - _e97.x), vec2<f32>().y);
    }
    let _e148 = phi_170_;
    let _e153 = ((_e148.x - (1.1f - (1.21f * _e136))) + (0.038f * _e104.y));
    let _e155 = smoothstep(0.86f, 1f, _e136);
    let _e159 = (((1f - _e148.x) + mix(-0.04f, 0.09f, _e155)) - (0.028f * _e104.y));
    let _e169 = min(_e153, _e159);
    let _e170 = smoothstep(-0.012f, 0.012f, _e169);
    let _e216 = Controls._A[2i];
    let _e224 = Controls._A[3i];
    let _e229 = (_e104.x + 1f);
    let _e238 = mix((mix((mix(mix((((((vec3<f32>(0.013f, 0.014f, 0.031f) + (vec3<f32>(0.049f, 0.061f, 0.096f) * (0.84f + (0.16f * sin(((5.7f * _e104.y) + (2.2f * _e104.x))))))) + (vec3<f32>(0.1f, 0.105f, 0.13f) * smoothstep(-0.09f, 0f, _e153))) + (vec3<f32>(0.51f, 0.39f, 0.26f) * exp((abs((_e153 + 0.013f)) * -109f)))) + (vec3<f32>(0.29f, 0.23f, 0.22f) * exp((abs((_e153 + 0.063f)) * -83f)))) + (vec3<f32>(0.26f, 0.18f, 0.085f) * exp((abs((_e159 + 0.016f)) * -110f)))), (vec3<f32>(0.19f, 0.159f, 0.148f) + vec3((0.085f * sin(((29f * _e104.y) + (25f * _e153)))))), vec3((1f - smoothstep(0.096f, 0.123f, length((vec2<f32>((_e153 + 0.085f), (_e104.y + 0.39f)) * vec2<f32>(2.6f, 1f))))))), vec4<f32>(_e128.x, _e128.y, _e128.z, _e123.w).xyz, vec3(_e170)) + (((vec3<f32>(0.78f, 0.52f, 0.29f) * exp((abs(_e169) * -14f))) * (0.34f + (0.78f * _e216))) * _e136)), vec3<f32>(1f, 0.91f, 0.78f), vec3(((_e224 * 0.32f) * _e170))) + ((vec3<f32>(0.046f, 0.0299f, 0.01932f) * exp((-0.80999994f * (_e229 * _e229)))) * _e136)), vec4<f32>(_e114.x, _e114.y, _e114.z, _e109.w).xyz, vec3(_e155));
    let _e244 = (vec4<f32>(_e238.x, _e238.y, _e238.z, _e109.w).xyz * _e109.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e244.x, _e244.y, _e244.z, _e109.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
