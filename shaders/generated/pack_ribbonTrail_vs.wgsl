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

struct VertexOutput {
    @builtin(position) member: vec4<f32>,
    @location(0) member_1: vec4<f32>,
    @location(1) member_2: f32,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> global: u32;
var<private> global_1: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
var<private> out_u002e_var_u002e_TEXCOORD0_: vec4<f32>;
var<private> out_u002e_var_u002e_TEXCOORD1_: f32;

fn vs_main_1() {
    let _e47 = global;
    let _e48 = (_e47 % 6u);
    let _e58 = ((((_e47 / 6u) % 112u) * 2u) + select(select(select(_e48, 3u, (_e48 == 5u)), 1u, (_e48 == 4u)), 2u, (_e48 == 3u)));
    let _e61 = Controls.Clock[0i];
    let _e64 = Controls._A[3i];
    let _e68 = Controls._B[0i];
    let _e69 = ((_e61 * _e64) + _e68);
    let _e72 = Controls._A[2i];
    let _e73 = (_e47 / 672u);
    let _e75 = f32((_e73 / 2u));
    let _e77 = f32((_e73 % 2u));
    let _e81 = ((f32((_e58 / 2u)) * 0.008928572f) - 0.5f);
    let _e85 = ((f32((_e58 % 2u)) - 0.5f) * 2f);
    let _e94 = ((((_e69 * (0.94f + (0.21f * _e75))) + (_e75 * 3.25f)) + (_e81 * 1.88f)) + (0.14f * _e77));
    let _e101 = sin(((_e75 * 4f) + (_e69 * 0.7f)));
    let _e117 = Controls._A[1i];
    let _e122 = (vec2<f32>(cos(_e94), sin(_e94)) * ((vec2<f32>((504f + (22f * _e101)), ((244f + (38f * _e75)) + (19f * _e101))) + vec2((13f * _e77))) + vec2((_e85 * (_e117 + _e72)))));
    let _e126 = (_e122.y + (_e122.x * ((0.36f * _e101) - (0.058f * _e77))));
    let _e132 = Controls._A[0i];
    let _e136 = Controls._Size[2i];
    let _e139 = ((vec2<f32>((_e122.x - (_e126 * 0.14f)), _e126) * _e132) / vec2<f32>((_e136 * 360f), -360f));
    let _e142 = vec4<f32>(_e139.x, _e139.y, 0f, 1f);
    let _e145 = Controls._B[1i];
    let _e148 = Controls._B[2i];
    let _e151 = Controls._B[3i];
    let _e155 = mix(vec3<f32>(_e145, _e148, _e151), vec3<f32>(1f, 0.945f, 0.84f), vec3((1f - _e77)));
    global_1 = vec4<f32>(_e142.x, (_e139.y * -1f), _e142.z, _e142.w);
    out_u002e_var_u002e_TEXCOORD0_ = vec4<f32>(_e155.x, _e155.y, _e155.z, (((1f - (_e77 * 0.47f)) * pow(max(0f, (1f - ((4f * _e81) * _e81))), 2f)) * (0.86f + (0.45f * _e72))));
    out_u002e_var_u002e_TEXCOORD1_ = _e85;
    return;
}

@vertex 
fn vs_main(@builtin(vertex_index) param: u32) -> VertexOutput {
    global = param;
    vs_main_1();
    let _e5 = global_1;
    let _e6 = out_u002e_var_u002e_TEXCOORD0_;
    let _e7 = out_u002e_var_u002e_TEXCOORD1_;
    return VertexOutput(_e5, _e6, _e7);
}
