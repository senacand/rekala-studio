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
    let _e41 = global;
    let _e45 = Controls._Size[1i];
    let _e54 = Controls._Size;
    let _e60 = Controls._Size[2i];
    let _e63 = (((vec4<f32>(_e41.x, (_e45 - _e41.y), _e41.z, _e41.w).xy / _e54.xy) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e60), -2f));
    let _e66 = Controls.Clock[0i];
    let _e69 = Controls._A[3i];
    let _e73 = Controls._B[0i];
    let _e74 = ((_e66 * _e69) + _e73);
    let _e78 = (_e74 * 45f);
    let _e83 = fract((vec2<f32>(floor((_e63.y * 307f)), floor(_e78)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e88 = (_e83 + vec3(dot(_e83, (_e83.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e94 = fract(((_e88.x + _e88.y) * _e88.z));
    let _e102 = fract((vec2<f32>(floor((_e63.y * 13f)), floor((_e74 * 22f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e107 = (_e102 + vec3(dot(_e102, (_e102.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e113 = fract(((_e107.x + _e107.y) * _e107.z));
    let _e117 = Controls._A[1i];
    let _e127 = fract(((floor(((_e63 * vec2<f32>(248f, 503f)) / vec2(_e117))) + vec2(floor((_e74 * 46f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e132 = (_e127 + vec3(dot(_e127, (_e127.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e138 = fract(((_e132.x + _e132.y) * _e132.z));
    let _e145 = (sin(((_e63.y * 19f) + _e78)) * 0.11f);
    let _e164 = Controls._A[0i];
    let _e165 = (clamp(((0.22f + (0.76f * smoothstep(0.46f, 0.82f, (_e113 + (0.33f * _e94))))) + ((step(0.986f, _e94) * step(0.61f, _e113)) * _e138)), 0f, 1f) * _e164);
    let _e169 = Controls._A[2i];
    let _e171 = mix(vec3(_e138), vec3<f32>((_e138 + _e145), ((_e94 * 0.34f) + (_e138 * 0.6f)), (((_e138 * 0.75f) + 0.31f) - _e145)), vec3(_e169));
    let _e177 = (vec4<f32>(_e171.x, _e171.y, _e171.z, _e165).xyz * _e165);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e177.x, _e177.y, _e177.z, _e165);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
