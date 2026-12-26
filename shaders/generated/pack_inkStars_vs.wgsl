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
    @location(1) @interpolate(flat) member_2: vec4<f32>,
    @location(2) @interpolate(flat) member_3: vec3<f32>,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
var<private> global: u32;
var<private> global_1: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
var<private> out_u002e_var_u002e_TEXCOORD0_: vec2<f32>;
var<private> out_u002e_var_u002e_COLOR0_: vec4<f32>;
var<private> out_u002e_var_u002e_TEXCOORD1_: vec3<f32>;

fn vs_main_1() {
    var phi_375_: vec4<f32>;
    var phi_376_: vec2<f32>;
    var phi_377_: vec4<f32>;
    var phi_378_: vec3<f32>;

    let _e84 = global;
    switch bitcast<i32>(0u) {
        default: {
            let _e86 = (_e84 / 6u);
            let _e87 = (_e84 % 6u);
            let _e90 = Controls._A[0i];
            if (_e86 >= u32(_e90)) {
                phi_375_ = vec4<f32>(-2f, -2f, 0f, 1f);
                phi_376_ = vec2<f32>();
                phi_377_ = vec4<f32>();
                phi_378_ = vec3<f32>();
                break;
            }
            let _e94 = (_e87 == 4u);
            let _e111 = Controls._D[1i];
            let _e114 = vec2<f32>((f32(_e86) + 0.47f), ((_e111 * 31f) + 0.77f));
            let _e117 = fract((_e114.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e122 = (_e117 + vec3(dot(_e117, (_e117.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e128 = fract(((_e122.x + _e122.y) * _e122.z));
            let _e132 = fract(((_e114 + vec2<f32>(23.42f, 23.42f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e137 = (_e132 + vec3(dot(_e132, (_e132.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e143 = fract(((_e137.x + _e137.y) * _e137.z));
            let _e147 = fract(((_e114 - vec2<f32>(13.2f, 13.2f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e152 = (_e147 + vec3(dot(_e147, (_e147.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e158 = fract(((_e152.x + _e152.y) * _e152.z));
            let _e163 = fract(((_e114.yx + vec2<f32>(0.74f, 0.74f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e168 = (_e163 + vec3(dot(_e163, (_e163.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e174 = fract(((_e168.x + _e168.y) * _e168.z));
            let _e177 = Controls.Clock[0i];
            let _e180 = Controls._D[2i];
            let _e184 = Controls._D[3i];
            let _e185 = ((_e177 * _e180) + _e184);
            let _e195 = ((6.28318f * _e128) + ((_e185 * (0.057f + (0.15f * _e174))) * f32(i32(sign((_e158 - 0.45f))))));
            let _e206 = Controls._Size[2i];
            let _e231 = Controls._A[3i];
            let _e233 = mix((vec2<f32>((_e206 * cos(_e195)), sin(_e195)) * ((sqrt(_e143) * 1.13f) + (0.026f * cos(((_e185 * 1.18f) + (_e128 * 21f)))))), vec2<f32>(((((_e128 * 2f) - 1f) * _e206) + (0.1f * sin(((_e185 * 0.81f) + (_e128 * 7f))))), ((fract((_e143 + (_e185 * (0.018f + (0.05f * _e174))))) * 2.18f) - 1.09f)), vec2(_e231));
            let _e236 = Controls._C[0i];
            let _e239 = Controls._C[1i];
            let _e249 = (0.5f + (0.5f * sin(((_e185 * (1.77f + _e158)) + (_e174 * 31.8f)))));
            let _e255 = Controls._A[1i];
            let _e261 = Controls._A[2i];
            let _e267 = Controls._B[3i];
            let _e276 = Controls._C[2i];
            let _e279 = Controls._C[3i];
            let _e282 = Controls._D[0i];
            let _e287 = fract(((_e114 - vec2<f32>(4f, 4f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e292 = (_e287 + vec3(dot(_e287, (_e287.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e301 = mix(vec3<f32>(_e276, _e279, _e282), vec3<f32>(1f, 0.988f, 0.949f), vec3(step(0.45f, fract(((_e292.x + _e292.y) * _e292.z)))));
            let _e302 = (((vec2<f32>(select(0f, 1f, (((_e87 == 2u) || _e94) || (_e87 == 5u))), select(0f, 1f, (((_e87 == 1u) || (_e87 == 3u)) || _e94))) * 2f) - vec2<f32>(1f, 1f)) * 1.35f);
            let _e305 = ((_e128 * 4.17f) + (_e185 * 0.15f));
            let _e306 = cos(_e305);
            let _e307 = sin(_e305);
            let _e316 = ((_e233 + ((_e302 * mat2x2<f32>(vec2<f32>(_e306, -(_e307)), vec2<f32>(_e307, _e306))) * (((0.01f + ((0.08f * _e158) * _e158)) * _e255) * ((0.96f + (0.2f * _e249)) + (0.38f * _e261))))) / vec2<f32>(_e206, 1f));
            let _e324 = Controls._B[0i];
            let _e337 = fract(((_e114 + vec2<f32>(3.4f, 3.4f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e342 = (_e337 + vec3(dot(_e337, (_e337.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e352 = fract(((_e114 + vec2<f32>(7.54f, 7.54f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e357 = (_e352 + vec3(dot(_e352, (_e352.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            phi_375_ = vec4<f32>(_e316.x, _e316.y, 0f, 1f);
            phi_376_ = _e302;
            phi_377_ = vec4<f32>(_e301.x, _e301.y, _e301.z, ((mix(1f, smoothstep(_e267, (_e267 + 0.28f), length((_e233 - vec2<f32>(_e236, -(_e239))))), clamp((_e267 * 10f), 0f, 1f)) * mix(1f, (0.12f + (0.88f * _e249)), _e324)) * (0.77f + (0.23f * _e158))));
            phi_378_ = vec3<f32>(fract(((_e342.x + _e342.y) * _e342.z)), fract(((_e357.x + _e357.y) * _e357.z)), _e128);
            break;
        }
    }
    let _e366 = phi_375_;
    let _e368 = phi_376_;
    let _e370 = phi_377_;
    let _e372 = phi_378_;
    global_1 = vec4<f32>(_e366.x, (_e366.y * -1f), _e366.z, _e366.w);
    out_u002e_var_u002e_TEXCOORD0_ = _e368;
    out_u002e_var_u002e_COLOR0_ = _e370;
    out_u002e_var_u002e_TEXCOORD1_ = _e372;
    return;
}

@vertex 
fn vs_main(@builtin(vertex_index) param: u32) -> VertexOutput {
    global = param;
    vs_main_1();
    let _e6 = global_1;
    let _e7 = out_u002e_var_u002e_TEXCOORD0_;
    let _e8 = out_u002e_var_u002e_COLOR0_;
    let _e9 = out_u002e_var_u002e_TEXCOORD1_;
    return VertexOutput(_e6, _e7, _e8, _e9);
}
