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
    let _e62 = global;
    let _e66 = Controls._Size[1i];
    let _e75 = Controls._Size;
    let _e81 = Controls._Size[2i];
    let _e87 = Controls._A[3i];
    let _e89 = min(_e87, (0.955f * _e81));
    let _e91 = min(1f, (_e89 * 1.0416667f));
    let _e93 = ((((vec4<f32>(_e62.x, (_e66 - _e62.y), _e62.z, _e62.w).xy / _e75.xy) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e81), -2f)) / vec2(_e91));
    let _e94 = (_e89 / _e91);
    let _e98 = ((abs(_e93) - vec2<f32>(_e94, 0.237f)) + vec2<f32>(0.095f, 0.095f));
    let _e107 = (2f / _e66);
    let _e108 = (-2f / _e66);
    let _e113 = Controls._C[1i];
    let _e116 = Controls._C[2i];
    let _e119 = Controls._C[3i];
    let _e120 = vec3<f32>(_e113, _e116, _e119);
    let _e130 = mix(vec3<f32>(0.043f, 0.079f, 0.171f), vec3<f32>(0.159f, 0.283f, 0.396f), vec3(clamp(((0.44f + ((0.29f * _e93.x) / _e94)) + (0.88f * _e93.y)), 0f, 1f)));
    let _e133 = Controls._B[3i];
    let _e134 = step(0.5f, _e133);
    let _e137 = ((0.09f - _e94) + (0.342f * _e134));
    let _e140 = ((_e94 - 0.09f) - _e137);
    let _e141 = ((_e93.x - _e137) / _e140);
    let _e143 = (_e141 * 64f);
    let _e146 = clamp(i32(floor(_e143)), 0i, 63i);
    let _e153 = Controls.Meter[(_e146 / 4i)][bitcast<u32>((_e146 % 4i))];
    let _e156 = Controls._A[2i];
    let _e167 = Controls._B[0i];
    let _e169 = (0.0078125f * (_e167 * _e140));
    let _e174 = ((abs(vec2<f32>(((fract(_e143) - 0.5f) * (_e140 * 0.015625f)), _e93.y)) - vec2<f32>(_e169, (0.016f + (0.115f * clamp((_e153 * _e156), 0f, 1f))))) + vec2(_e169));
    let _e191 = Controls._A[1i];
    let _e199 = (_e93 - vec2<f32>((0.218f - _e94), 0f));
    let _e200 = length(_e199);
    let _e203 = Controls._A[0i];
    let _e206 = Controls._B[1i];
    let _e207 = (_e203 * _e206);
    let _e213 = ((1f - smoothstep(_e108, _e107, ((_e200 - 0.125f) - (0.015f * _e207)))) * _e134);
    let _e231 = (abs(vec2<f32>((abs(_e199.x) - 0.031f), _e199.y)) + vec2<f32>(-0.009000001f, -0.045f));
    let _e253 = Controls._C[0i];
    let _e262 = max((((1f - smoothstep(_e108, _e107, ((length(max(_e174, vec2<f32>(0f, 0f))) + min(max(_e174.x, _e174.y), 0f)) - _e169))) * step(0f, _e141)) * step(_e141, 1f)), max(_e213, (((1f - smoothstep(_e108, _e107, (abs(((_e200 - 0.149f) - (0.032f * _e207))) - 0.006f))) * _e134) * (0.14f + (0.68f * _e207)))));
    let _e265 = Controls._B[2i];
    let _e269 = (_e262 + (((1f - smoothstep(_e108, _e107, ((length(max(_e98, vec2<f32>(0f, 0f))) + min(max(_e98.x, _e98.y), 0f)) - 0.095f))) * _e265) * (1f - _e262)));
    let _e273 = mix(_e130, mix(mix(mix(_e120, _e130, vec3<f32>(0.68f, 0.68f, 0.68f)), _e120, vec3(smoothstep(-0.002f, 0.002f, (_e191 - _e141)))), mix(_e120, (_e130 * 0.56f), vec3(mix((1f - smoothstep(_e108, _e107, ((length(max(_e231, vec2<f32>(0f, 0f))) + min(max(_e231.x, _e231.y), 0f)) - 0.007f))), (1f - smoothstep(_e108, _e107, max((-0.036f - _e199.x), (((abs(_e199.y) * 0.866f) + (_e199.x * 0.5f)) - 0.033f)))), step(0.5f, _e253)))), vec3(_e213)), vec3((_e262 / max(0.00001f, _e269))));
    let _e279 = (vec4<f32>(_e273.x, _e273.y, _e273.z, _e269).xyz * _e269);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e279.x, _e279.y, _e279.z, _e269);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
