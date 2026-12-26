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
    @location(1) member_2: vec3<f32>,
    @location(2) member_3: f32,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> global: u32;
var<private> global_1: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
var<private> out_u002e_var_u002e_TEXCOORD0_: vec2<f32>;
var<private> out_u002e_var_u002e_TEXCOORD1_: vec3<f32>;
var<private> out_u002e_var_u002e_TEXCOORD2_: f32;

fn vs_main_1() {
    let _e44 = global;
    let _e45 = (_e44 / 6u);
    let _e46 = (_e44 % 6u);
    let _e48 = (_e46 == 4u);
    let _e65 = ((vec2<f32>(f32((_e45 % 29u)), f32((_e45 / 29u))) + vec2<f32>(select(0f, 1f, (((_e46 == 2u) || _e48) || (_e46 == 5u))), select(0f, 1f, (((_e46 == 1u) || (_e46 == 3u)) || _e48)))) * 0.038896553f);
    let _e66 = (_e65 - vec2<f32>(0.064f, 0.064f));
    let _e69 = Controls._A[0i];
    let _e72 = Controls._A[1i];
    let _e76 = Controls._B[1i];
    let _e82 = Controls._A[2i];
    let _e83 = radians(_e82);
    let _e86 = Controls._A[3i];
    let _e87 = radians(_e86);
    let _e90 = Controls._B[0i];
    let _e93 = Controls._B[2i];
    let _e95 = vec2<f32>((f32(select(-1i, 1i, (_e76 > 0.5f))) * 0.54499f), 0.83844f);
    let _e97 = (vec2<f32>(_e69, _e72) * (_e65 - vec2<f32>(0.564f, 0.564f)));
    let _e98 = dot(_e97, _e95);
    let _e100 = (0.00013f + (_e90 * 0.0063f));
    let _e102 = (_e83 + (_e98 * _e100));
    let _e109 = (_e97 + (_e95 * (((sin(_e102) - sin(_e83)) / _e100) - _e98)));
    let _e111 = cos(_e102);
    let _e116 = ((_e66.x * 2f) - 1f);
    let _e126 = (((cos(_e83) - _e111) / _e100) + (((sin(((_e66.y * 3.86f) + _e93)) * _e116) * 6.4f) - ((4f * _e116) * _e116)));
    let _e129 = cos(_e87);
    let _e131 = sin(_e87);
    let _e133 = ((_e109.y * _e129) - (_e126 * _e131));
    let _e137 = ((_e109.y * _e131) + (_e126 * _e129));
    let _e139 = Controls._LayerToCanvas;
    let _e140 = transpose(_e139);
    let _e147 = mat3x3<f32>(_e140[0].xyz, _e140[1].xyz, _e140[2].xyz);
    let _e148 = (vec2<f32>(_e109.x, _e133) * vec2<f32>(0.0018518518f, 0.0018518518f));
    let _e153 = (vec3<f32>(0f, 0f, 1f) * _e147);
    let _e156 = Controls._LayerSize[3i];
    let _e164 = ((vec3<f32>(_e148.x, _e148.y, 1f) * _e147) + ((_e153 * ((_e156 * _e137) * 0.0006329114f)) / vec3(max(0.00001f, _e153.z))));
    let _e168 = Controls._Size[2i];
    let _e172 = vec4<f32>((_e164.x / _e168), f32(), 0f, _e164.z);
    global_1 = vec4<f32>(_e172.x, (_e164.y * -1f), _e172.z, _e172.w);
    out_u002e_var_u002e_TEXCOORD0_ = _e66;
    out_u002e_var_u002e_TEXCOORD1_ = vec3<f32>(_e109.x, _e133, _e137);
    out_u002e_var_u002e_TEXCOORD2_ = _e111;
    return;
}

@vertex 
fn vs_main(@builtin(vertex_index) param: u32) -> VertexOutput {
    global = param;
    vs_main_1();
    let _e6 = global_1;
    let _e7 = out_u002e_var_u002e_TEXCOORD0_;
    let _e8 = out_u002e_var_u002e_TEXCOORD1_;
    let _e9 = out_u002e_var_u002e_TEXCOORD2_;
    return VertexOutput(_e6, _e7, _e8, _e9);
}
