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
@group(0) @binding(7) 
var _StudioMoments: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_120_: vec2<f32>;

    let _e40 = global;
    let _e44 = Controls._Size[1i];
    let _e53 = Controls._Size;
    let _e58 = Controls._Size[2i];
    let _e59 = vec2<f32>(_e58, 1f);
    let _e65 = Controls._B[2i];
    let _e68 = Controls._B[3i];
    let _e69 = vec2<f32>(_e65, _e68);
    switch bitcast<i32>(0u) {
        default: {
            let _e73 = Controls._C[0i];
            if (_e73 <= 0f) {
                phi_120_ = _e69;
                break;
            }
            let _e75 = textureLoad(_StudioMoments, vec2<i32>(0i, 0i), 0i);
            let _e78 = Controls._C[1i];
            let _e81 = Controls._C[2i];
            let _e86 = Controls._C[3i];
            phi_120_ = mix(_e69, (vec2<f32>(_e78, _e81) + (_e75.xy * (_e86 / max(0.000001f, _e75.z)))), vec2(((smoothstep(0.00048f, 0.003f, _e75.z) * (1f - smoothstep(0.44f, 0.59f, _e75.z))) * _e73)));
            break;
        }
    }
    let _e100 = phi_120_;
    let _e103 = Controls._B[0i];
    let _e106 = Controls._B[1i];
    let _e110 = Controls._A[2i];
    let _e113 = (((((vec4<f32>(_e40.x, (_e44 - _e40.y), _e40.z, _e40.w).xy / _e53.xy) - vec2<f32>(0.5f, 0.5f)) * 2f) * _e59) - mix(_e100, vec2<f32>(_e103, _e106), vec2(_e110)));
    let _e116 = Controls._A[3i];
    let _e122 = (vec2<f32>(0.5f, 0.5f) + (((_e100 + (_e113 / vec2(_e116))) * 0.5f) / _e59));
    let _e133 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e122.x, (1f - _e122.y)), 0f);
    let _e138 = (_e133.xyz / vec3(max(0.000001f, _e133.w)));
    let _e143 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(_e138.x, _e138.y, _e138.z, _e133.w), vec4((all((_e122 >= vec2<f32>(0f, 0f))) && all((_e122 <= vec2<f32>(1f, 1f))))));
    let _e144 = length(_e113);
    let _e150 = max(0.001f, (2f / _e44));
    let _e159 = Controls._A[1i];
    let _e179 = Controls._A[0i];
    let _e180 = (_e179 * max(((1f - smoothstep(0.003f, (0.003f + _e150), abs((_e144 - _e159)))) * smoothstep(0.19f, 0.21f, abs((fract(((atan2(_e113.y, (_e113.x + 0.00001f)) + 0.785398f) * 0.6366199f)) - 0.5f)))), ((1f - smoothstep(0.002f, (0.002f + _e150), min(abs(_e113.x), abs(_e113.y)))) * (1f - smoothstep(0.014f, (0.014f + _e150), _e144)))));
    let _e182 = (1f - _e180);
    let _e184 = (_e180 + (_e143.w * _e182));
    let _e192 = ((((_e143.xyz * _e143.w) * _e182) + (vec3<f32>(0.23f, 0.91f, 0.96f) * _e180)) / vec3(max(0.00001f, _e184)));
    let _e198 = (vec4<f32>(_e192.x, _e192.y, _e192.z, _e184).xyz * _e184);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e198.x, _e198.y, _e198.z, _e184);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
