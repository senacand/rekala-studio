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
    @location(0) member_1: vec2<f32>,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> global: u32;
var<private> global_1: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
var<private> out_u002e_var_u002e_TEXCOORD0_: vec2<f32>;

fn vs_main_1() {
    let _e31 = global;
    let _e32 = (_e31 % 6u);
    let _e36 = (_e32 == 4u);
    let _e41 = (f32((_e31 / 6u)) + select(0f, 1f, (((_e32 == 2u) || _e36) || (_e32 == 5u))));
    let _e42 = (_e41 * 0.0052083335f);
    let _e47 = select(-1f, 1f, (((_e32 == 1u) || (_e32 == 3u)) || _e36));
    let _e48 = (1f - _e42);
    let _e51 = Controls._B[2i];
    let _e54 = Controls._B[3i];
    let _e55 = vec2<f32>(_e51, _e54);
    let _e61 = Controls._C[0i];
    let _e64 = Controls._C[1i];
    let _e65 = vec2<f32>(_e61, _e64);
    let _e73 = Controls._C[2i];
    let _e76 = Controls._C[3i];
    let _e77 = vec2<f32>(_e73, _e76);
    let _e85 = Controls._D[0i];
    let _e88 = Controls._D[1i];
    let _e89 = vec2<f32>(_e85, _e88);
    let _e95 = (_e42 + 0.001f);
    let _e96 = (0.999f - _e42);
    let _e100 = (3f * _e96);
    let _e113 = (_e42 - 0.001f);
    let _e114 = (1.001f - _e42);
    let _e118 = (3f * _e114);
    let _e133 = normalize(((((((_e55 * ((_e96 * _e96) * _e96)) + (_e65 * ((_e100 * _e96) * _e95))) + (_e77 * ((_e100 * _e95) * _e95))) + (_e89 * ((_e95 * _e95) * _e95))) - ((((_e55 * ((_e114 * _e114) * _e114)) + (_e65 * ((_e118 * _e114) * _e113))) + (_e77 * ((_e118 * _e113) * _e113))) + (_e89 * ((_e113 * _e113) * _e113)))) + vec2<f32>(0.0000001f, 0f)));
    let _e141 = Controls._A[1i];
    let _e148 = Controls._Size[2i];
    let _e150 = ((((((_e55 * ((_e48 * _e48) * _e48)) + (_e65 * (((3f * _e48) * _e48) * _e42))) + (_e77 * (0.00008138021f * ((_e48 * _e41) * _e41)))) + (_e89 * (0.0000001412851f * ((_e41 * _e41) * _e41)))) + (((vec2<f32>(_e133.y, -(_e133.x)) * _e47) * (_e141 + 3f)) * vec2<f32>(0.0009259259f, 0.0009259259f))) / vec2<f32>(_e148, -1f));
    let _e153 = vec4<f32>(_e150.x, _e150.y, 0f, 1f);
    global_1 = vec4<f32>(_e153.x, (_e150.y * -1f), _e153.z, _e153.w);
    out_u002e_var_u002e_TEXCOORD0_ = vec2<f32>(_e42, _e47);
    return;
}

@vertex 
fn vs_main(@builtin(vertex_index) param: u32) -> VertexOutput {
    global = param;
    vs_main_1();
    let _e4 = global_1;
    let _e5 = out_u002e_var_u002e_TEXCOORD0_;
    return VertexOutput(_e4, _e5);
}
