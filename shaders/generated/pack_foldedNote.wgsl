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
var<private> in_u002e_var_u002e_TEXCOORD0_1: vec2<f32>;
var<private> in_u002e_var_u002e_TEXCOORD1_1: vec3<f32>;
var<private> in_u002e_var_u002e_TEXCOORD2_1: f32;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_227_: vec3<f32>;

    let _e64 = in_u002e_var_u002e_TEXCOORD0_1;
    let _e65 = in_u002e_var_u002e_TEXCOORD1_1;
    let _e66 = in_u002e_var_u002e_TEXCOORD2_1;
    let _e69 = Controls._A[0i];
    let _e72 = Controls._A[1i];
    let _e73 = vec2<f32>(_e69, _e72);
    let _e76 = Controls._B[3i];
    let _e79 = Controls._LayerSize[2i];
    let _e81 = select(1f, _e79, (_e79 > 0f));
    let _e82 = (_e64 - vec2<f32>(0.5f, 0.5f));
    let _e86 = ((abs(_e82) * _e73) - (_e73 * 0.5f));
    let _e95 = ((min(max(_e86.x, _e86.y), 0f) + length(max((_e86 + vec2<f32>(0.7f, 0.7f)), vec2<f32>(0f, 0f)))) - 0.7f);
    let _e96 = fwidth(_e95);
    let _e97 = max(0.35f, _e96);
    let _e100 = smoothstep((-0.68f * _e97), (0.68f * _e97), _e95);
    let _e101 = (1f - _e100);
    let _e102 = dpdy(_e65);
    let _e103 = dpdx(_e65);
    let _e108 = clamp(dot(normalize(cross(_e102, _e103)), normalize(vec3<f32>(0.29f, 0.45f, -0.87f))), 0f, 1f);
    let _e111 = Controls._LayerToCanvas;
    let _e112 = transpose(_e111);
    let _e120 = ((_e82 * _e73) * vec2<f32>(0.0018518518f, 0.0018518518f));
    let _e124 = (vec3<f32>(_e120.x, _e120.y, 1f) * mat3x3<f32>(_e112[0].xyz, _e112[1].xyz, _e112[2].xyz));
    let _e128 = Controls._Size[2i];
    let _e139 = (vec2<f32>(0.5f, 0.5f) + ((vec4<f32>((_e124.x / _e128), -(_e124.y), 0f, _e124.z).xy * 0.5f) / vec2(max(0.00001f, _e124.z))));
    let _e140 = clamp(_e139, vec2<f32>(0f, 0f), vec2<f32>(1f, 1f));
    let _e145 = textureSample(_Source, sampler_Source, vec2<f32>(_e140.x, (1f - _e140.y)));
    let _e155 = select(0f, clamp((_e145.w / max(0.00001f, _e81)), 0f, 1f), (all((_e139 >= vec2<f32>(0f, 0f))) && all((_e139 <= vec2<f32>(1f, 1f)))));
    let _e158 = exp((-0.21f * abs(_e95)));
    let _e159 = (1f - _e108);
    let _e165 = (1f - _e76);
    let _e172 = Controls._C[0i];
    let _e175 = Controls._C[1i];
    let _e178 = Controls._C[2i];
    let _e180 = ((mix(vec3<f32>(1f, 0.999f, 0.988f), vec3<f32>(0.685f, 0.844f, 1f), vec3(((_e159 * _e159) + (0.11f * _e158)))) - (vec3<f32>(0.067f, 0.015f, 0f) * _e165)) * vec3<f32>(_e172, _e175, _e178));
    let _e183 = Controls._C[3i];
    let _e186 = Controls._D[0i];
    let _e189 = Controls._D[1i];
    phi_227_ = mix(_e180, (vec3<f32>(_e183, _e186, _e189) + ((mix(vec3<f32>(0.106f, 0.591f, 0.754f), vec3<f32>(0.016f, 0.448f, 0.623f), vec3(_e76)) * _e165) * 0.25f)), vec3((_e155 * 0.996f)));
    if (_e66 < 0f) {
        phi_227_ = (mix((_e180 * 0.55f), _e180, vec3(_e108)) - vec3((_e155 * 0.033f)));
    }
    let _e205 = phi_227_;
    let _e213 = mix((_e180 * 0.84f), (_e205 + (vec3<f32>(0.028f, 0.046f, 0.068f) * _e158)), vec3(_e101));
    let _e217 = (_e81 * (_e101 + ((0.33f * _e100) * exp((max(_e95, 0f) * -0.22f)))));
    let _e223 = (vec4<f32>(_e213.x, _e213.y, _e213.z, _e217).xyz * _e217);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e223.x, _e223.y, _e223.z, _e217);
    return;
}

@fragment 
fn fs_main(@location(0) in_u002e_var_u002e_TEXCOORD0_: vec2<f32>, @location(1) in_u002e_var_u002e_TEXCOORD1_: vec3<f32>, @location(2) in_u002e_var_u002e_TEXCOORD2_: f32) -> @location(0) vec4<f32> {
    in_u002e_var_u002e_TEXCOORD0_1 = in_u002e_var_u002e_TEXCOORD0_;
    in_u002e_var_u002e_TEXCOORD1_1 = in_u002e_var_u002e_TEXCOORD1_;
    in_u002e_var_u002e_TEXCOORD2_1 = in_u002e_var_u002e_TEXCOORD2_;
    fs_main_1();
    let _e7 = out_u002e_var_u002e_SV_Target;
    return _e7;
}
