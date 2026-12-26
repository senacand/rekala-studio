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
    var phi_150_: f32;

    let _e30 = global;
    let _e34 = Controls._Size[1i];
    let _e43 = Controls._Size;
    let _e45 = (vec4<f32>(_e30.x, (_e34 - _e30.y), _e30.z, _e30.w).xy / _e43.xy);
    let _e50 = textureSample(_Source, sampler_Source, vec2<f32>(_e45.x, (1f - _e45.y)));
    let _e55 = (_e50.xyz / vec3(max(0.000001f, _e50.w)));
    let _e61 = Controls._CanvasToLayer;
    let _e62 = transpose(_e61);
    let _e73 = Controls._Size[2i];
    let _e74 = (2f * _e73);
    let _e76 = ((_e45 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(_e74, -2f));
    let _e80 = (vec3<f32>(_e76.x, _e76.y, 1f) * mat3x3<f32>(_e62[0].xyz, _e62[1].xyz, _e62[2].xyz));
    let _e86 = ((_e80.xy / vec2(max(0.000001f, _e80.z))) * 540f);
    let _e90 = Controls._LayerSize[2i];
    let _e91 = (_e90 > 0f);
    let _e93 = Controls._LayerSize;
    let _e100 = Controls._A[0i];
    let _e103 = Controls._A[1i];
    let _e105 = ((select(vec2<f32>(_e74, 2f), _e93.xy, vec2(_e91)) * 270f) + vec2<f32>(_e100, _e103));
    let _e111 = Controls._A[2i];
    let _e112 = min(min(_e105.x, _e105.y), _e111);
    let _e115 = Controls._A[3i];
    phi_150_ = _e112;
    if ((_e86.y > 0f) && ((_e86.x * mix(-1f, 1f, _e115)) > 0f)) {
        let _e127 = Controls._B[0i];
        phi_150_ = mix(_e112, min((0.14f * _e112), 6f), _e127);
    }
    let _e130 = phi_150_;
    let _e134 = ((abs(_e86) - _e105) + vec2(_e130));
    let _e142 = ((min(max(_e134.x, _e134.y), 0f) + length(max(_e134, vec2<f32>(0f, 0f)))) - _e130);
    let _e143 = fwidth(_e142);
    let _e150 = Controls._B[1i];
    let _e153 = Controls._B[2i];
    let _e156 = Controls._B[3i];
    let _e160 = Controls._C[1i];
    let _e169 = select(1f, _e90, _e91);
    let _e172 = Controls._C[0i];
    let _e179 = ((((1f - smoothstep(0f, max(0.5f, _e143), (_e142 + 0.3f))) * _e172) * (1f - clamp((_e50.w / max(_e169, 0.00001f)), 0f, 1f))) * _e169);
    let _e180 = (_e50.w + _e179);
    let _e187 = (((vec4<f32>(_e55.x, _e55.y, _e55.z, _e50.w).xyz * _e50.w) + ((vec3<f32>(_e150, _e153, _e156) * (1f + (_e160 * (((-0.14f * _e86.y) / _e105.y) - ((0.18f * _e86.x) / _e105.x))))) * _e179)) / vec3(max(_e180, 0.00001f)));
    let _e193 = (vec4<f32>(_e187.x, _e187.y, _e187.z, _e180).xyz * _e180);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e193.x, _e193.y, _e193.z, _e180);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
