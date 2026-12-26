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
    var phi_390_: f32;
    var phi_391_: f32;
    var phi_392_: f32;
    var phi_393_: f32;

    let _e97 = global;
    let _e101 = Controls._Size[1i];
    let _e110 = Controls._Size;
    let _e116 = Controls._Size[2i];
    let _e122 = Controls.Clock[0i];
    let _e125 = Controls._A[2i];
    let _e129 = Controls._A[3i];
    let _e130 = ((_e122 * _e125) + _e129);
    let _e133 = Controls._A[1i];
    let _e137 = (_e130 - (_e133 * floor((_e130 / _e133))));
    let _e140 = Controls._A[0i];
    let _e142 = ((((vec4<f32>(_e97.x, (_e101 - _e97.y), _e97.z, _e97.w).xy / _e110.xy) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>((2f * _e116), -2f)) / vec2(_e140));
    let _e144 = floor((_e137 * 24f));
    if (_e144 < 1f) {
        let _e156 = (abs((_e142 - vec2<f32>(0.025f, 0.126f))) * vec2<f32>(55.555557f, 20.833334f));
        let _e161 = (pow(_e156.x, 0.53f) + pow(_e156.y, 0.53f));
        let _e162 = fwidth(_e161);
        phi_393_ = (2f - (smoothstep(0f, 0.013f, abs(((_e142.y + 0.003f) - ((0.009f * _e142.x) * _e142.x)))) + smoothstep(0f, max(0.09f, (_e162 * 1.35f)), abs((_e161 - 1f)))));
    } else {
        if (_e144 < 3f) {
            let _e172 = (abs(_e142) * vec2<f32>(1.8518518f, 9.523809f));
            let _e177 = (pow(_e172.x, 0.53f) + pow(_e172.y, 0.53f));
            let _e178 = fwidth(_e177);
            let _e184 = (_e142 - vec2<f32>(0.064f, 0.236f));
            let _e191 = (length(_e184) * 9.174313f);
            let _e196 = fwidth(_e191);
            let _e205 = (abs((_e142 - vec2<f32>(-0.225f, 0.155f))) * vec2<f32>(55.555557f, 16.949152f));
            let _e210 = (pow(_e205.x, 0.53f) + pow(_e205.y, 0.53f));
            let _e211 = fwidth(_e210);
            let _e220 = length((_e142 - vec2<f32>(0.163f, -0.178f)));
            phi_392_ = ((3f - ((smoothstep(0f, max(0.09f, (_e178 * 1.35f)), abs((_e177 - 1f))) + smoothstep(0f, max(0.13f, (_e196 * 1.3f)), abs((_e191 - (0.79f + (0.187f * cos((5f * (atan2(_e184.y, (_e184.x + 0.00001f)) + 0.28f))))))))) + smoothstep(0f, max(0.09f, (_e211 * 1.35f)), abs((_e210 - 1f))))) + exp((-3844f * (_e220 * _e220))));
        } else {
            if (_e144 < 5f) {
                let _e227 = (abs(_e142) * vec2<f32>(14.492754f, 2.2831051f));
                let _e232 = (pow(_e227.x, 0.53f) + pow(_e227.y, 0.53f));
                let _e233 = fwidth(_e232);
                let _e239 = (_e142 - vec2<f32>(-0.24f, -0.161f));
                let _e246 = (length(_e239) * 10.869565f);
                let _e251 = fwidth(_e246);
                let _e260 = (abs((_e142 - vec2<f32>(0.285f, -0.18f))) * vec2<f32>(38.461536f, 18.867926f));
                let _e265 = (pow(_e260.x, 0.53f) + pow(_e260.y, 0.53f));
                let _e266 = fwidth(_e265);
                phi_391_ = (3f - ((smoothstep(0f, max(0.09f, (_e233 * 1.35f)), abs((_e232 - 1f))) + smoothstep(0f, max(0.13f, (_e251 * 1.3f)), abs((_e246 - (0.79f + (0.187f * cos((5f * (atan2(_e239.y, (_e239.x + 0.00001f)) + -0.13f))))))))) + smoothstep(0f, max(0.09f, (_e266 * 1.35f)), abs((_e265 - 1f)))));
            } else {
                if (_e144 < 8f) {
                    let _e276 = (abs(_e142) * vec2<f32>(10.204082f, 6.5789475f));
                    let _e281 = (pow(_e276.x, 0.53f) + pow(_e276.y, 0.53f));
                    let _e282 = fwidth(_e281);
                    let _e288 = (_e142 - vec2<f32>(0.272f, 0.01f));
                    let _e295 = (length(_e288) * 17.54386f);
                    let _e300 = fwidth(_e295);
                    let _e307 = (_e142 - vec2<f32>(-0.323f, -0.052f));
                    let _e314 = (length(_e307) * 18.867926f);
                    let _e319 = fwidth(_e314);
                    let _e328 = length((_e142 - vec2<f32>(0.079f, 0.195f)));
                    phi_390_ = ((3f - ((smoothstep(0f, max(0.09f, (_e282 * 1.35f)), abs((_e281 - 1f))) + smoothstep(0f, max(0.13f, (_e300 * 1.3f)), abs((_e295 - (0.79f + (0.187f * cos((5f * (atan2(_e288.y, (_e288.x + 0.00001f)) + 0.52f))))))))) + smoothstep(0f, max(0.13f, (_e319 * 1.3f)), abs((_e314 - (0.79f + (0.187f * cos((5f * (atan2(_e307.y, (_e307.x + 0.00001f)) + -0.14f)))))))))) + exp((-8464f * (_e328 * _e328))));
                } else {
                    let _e334 = (abs(_e142) * vec2<f32>(22.727272f, 12.820513f));
                    let _e339 = (pow(_e334.x, 0.53f) + pow(_e334.y, 0.53f));
                    let _e340 = fwidth(_e339);
                    let _e348 = (abs((_e142 - vec2<f32>(0.098f, -0.17f))) * vec2<f32>(50f, 25.641026f));
                    let _e353 = (pow(_e348.x, 0.53f) + pow(_e348.y, 0.53f));
                    let _e354 = fwidth(_e353);
                    let _e363 = length((_e142 - vec2<f32>(-0.098f, -0.116f)));
                    phi_390_ = ((2f - (smoothstep(0f, max(0.09f, (_e340 * 1.35f)), abs((_e339 - 1f))) + smoothstep(0f, max(0.09f, (_e354 * 1.35f)), abs((_e353 - 1f))))) + exp((-9216f * (_e363 * _e363))));
                }
                let _e369 = phi_390_;
                phi_391_ = _e369;
            }
            let _e371 = phi_391_;
            phi_392_ = _e371;
        }
        let _e373 = phi_392_;
        phi_393_ = _e373;
    }
    let _e375 = phi_393_;
    let _e378 = Controls._B[0i];
    let _e381 = Controls._B[1i];
    let _e384 = Controls._B[2i];
    let _e390 = ((vec3<f32>(_e378, _e381, _e384) * clamp(_e375, 0f, 1f)) * (1f - smoothstep(0.365f, 0.429f, _e137)));
    let _e396 = clamp(max(_e390.x, max(_e390.y, _e390.z)), 0f, 1f);
    let _e399 = (_e390 / vec3(max(0.00001f, _e396)));
    let _e405 = (vec4<f32>(_e399.x, _e399.y, _e399.z, _e396).xyz * _e396);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e405.x, _e405.y, _e405.z, _e396);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
