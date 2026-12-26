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
    @location(1) member_2: vec2<f32>,
    @location(2) member_3: vec2<f32>,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> global: u32;
var<private> global_1: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
var<private> out_u002e_var_u002e_TEXCOORD0_: vec2<f32>;
var<private> out_u002e_var_u002e_TEXCOORD1_: vec2<f32>;
var<private> out_u002e_var_u002e_TEXCOORD2_: vec2<f32>;

fn vs_main_1() {
    var quad: array<vec2<f32>, 6>;

    let _e71 = global;
    quad = array<vec2<f32>, 6>(vec2<f32>(-1f, -1f), vec2<f32>(1f, -1f), vec2<f32>(1f, 1f), vec2<f32>(-1f, -1f), vec2<f32>(1f, 1f), vec2<f32>(-1f, 1f));
    let _e72 = (_e71 / 6u);
    let _e76 = Controls._C[3i];
    let _e79 = ((_e72 * 47u) + (u32(_e76) * 128657u));
    let _e81 = Controls._A;
    let _e83 = Controls._B;
    let _e85 = Controls._D;
    let _e88 = Controls.Clock[0i];
    let _e92 = ((_e88 * _e81.w) + _e85.x);
    let _e93 = (_e79 + 2u);
    let _e97 = ((_e93 ^ (_e93 >> bitcast<u32>(16u))) * 2146121005u);
    let _e101 = ((_e97 ^ (_e97 >> bitcast<u32>(15u))) * 2221713035u);
    let _e107 = f32(((_e101 ^ (_e101 >> bitcast<u32>(16u))) >> bitcast<u32>(8u)));
    let _e108 = (_e107 * 0.000000059604645f);
    let _e110 = (_e79 + 3u);
    let _e114 = ((_e110 ^ (_e110 >> bitcast<u32>(16u))) * 2146121005u);
    let _e118 = ((_e114 ^ (_e114 >> bitcast<u32>(15u))) * 2221713035u);
    let _e127 = (mix(0.046f, 0.24f, _e108) * mix(0.72f, 1.28f, (f32(((_e118 ^ (_e118 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f)));
    let _e129 = radians(_e83.x);
    let _e130 = sin(_e129);
    let _e131 = cos(_e129);
    let _e132 = vec2<f32>(_e130, _e131);
    let _e134 = vec2<f32>(_e131, -(_e130));
    let _e137 = Controls._Size[2i];
    let _e138 = vec2<f32>(_e137, 1f);
    let _e139 = (_e79 + 4u);
    let _e143 = ((_e139 ^ (_e139 >> bitcast<u32>(16u))) * 2146121005u);
    let _e147 = ((_e143 ^ (_e143 >> bitcast<u32>(15u))) * 2221713035u);
    let _e154 = (f32(((_e147 ^ (_e147 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000374507f);
    let _e155 = (_e79 + 5u);
    let _e159 = ((_e155 ^ (_e155 >> bitcast<u32>(16u))) * 2146121005u);
    let _e163 = ((_e159 ^ (_e159 >> bitcast<u32>(15u))) * 2221713035u);
    let _e173 = ((_e92 * (0.8f + (f32(((_e163 ^ (_e163 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f))) + _e154);
    let _e174 = (_e79 + 6u);
    let _e178 = ((_e174 ^ (_e174 >> bitcast<u32>(16u))) * 2146121005u);
    let _e182 = ((_e178 ^ (_e178 >> bitcast<u32>(15u))) * 2221713035u);
    let _e198 = (_e173 * 0.63f);
    let _e220 = (0.5f + (0.5f * sin(((_e92 * (1.4f + (f32(((_e182 ^ (_e182 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.00000017881393f))) + _e154))));
    let _e224 = (_e79 + 7u);
    let _e228 = ((_e224 ^ (_e224 >> bitcast<u32>(16u))) * 2146121005u);
    let _e232 = ((_e228 ^ (_e228 >> bitcast<u32>(15u))) * 2221713035u);
    let _e249 = Controls._Size[1i];
    let _e251 = max((((_e81.z * mix(0.28f, 1.25f, _e108)) * mix(0.55f, 1.3f, (f32(((_e232 ^ (_e232 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f))) * mix(1f, (0.72f + (0.55f * _e220)), _e85.y)), (626.4f / _e249));
    let _e252 = (_e138 + vec2<f32>(0.42f, 0.42f));
    let _e256 = ((_e79 ^ (_e79 >> bitcast<u32>(16u))) * 2146121005u);
    let _e260 = ((_e256 ^ (_e256 >> bitcast<u32>(15u))) * 2221713035u);
    let _e268 = (_e79 + 1u);
    let _e272 = ((_e268 ^ (_e268 >> bitcast<u32>(16u))) * 2146121005u);
    let _e276 = ((_e272 ^ (_e272 >> bitcast<u32>(15u))) * 2221713035u);
    let _e290 = (((fract((vec2<f32>((f32(((_e260 ^ (_e260 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e276 ^ (_e276 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f)) + (((_e132 * (_e92 * _e127)) + ((_e134 * (_e83.y * _e127)) * ((0.37f * sin(_e173)) + (0.19f * cos(_e198))))) / _e252))) * _e252) - vec2<f32>(0.21f, 0.21f)) / _e138);
    let _e315 = quad[(_e71 % 6u)];
    let _e322 = (_e315 * min(212f, ((_e251 * (3.65f + (4.1f * _e85.w))) + 1f)));
    let _e328 = ((((_e290 * 2f) - vec2<f32>(1f, 1f)) + (_e322 / (_e138 * 540f))) * vec2<f32>(1f, -1f));
    global_1 = vec4<f32>(_e328.x, _e328.y, 0f, 1f);
    out_u002e_var_u002e_TEXCOORD0_ = _e322;
    out_u002e_var_u002e_TEXCOORD1_ = (normalize((_e132 + ((_e134 * _e83.y) * ((0.37f * cos(_e173)) - (0.12f * sin(_e198)))))) * select(1f, -1f, (_e81.w < 0f)));
    out_u002e_var_u002e_TEXCOORD2_ = vec2<f32>(_e251, ((((_e81.x * mix(1f, smoothstep(0.04f, 0.53f, length(((_e290 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(1.3f, 1f)))), _e85.z)) * clamp(((_e81.y * 720f) - f32(_e72)), 0f, 1f)) * (0.28f + (_e107 * 0.00000004172325f))) * mix(1f, (0.13f + (0.87f * _e220)), _e85.y)));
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
