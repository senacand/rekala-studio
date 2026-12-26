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
    var phi_381_: vec3<f32>;
    var phi_562_: vec3<f32>;
    var phi_585_: vec3<f32>;
    var phi_737_: f32;
    var phi_743_: vec4<f32>;

    let _e202 = global;
    let _e206 = Controls._Size[1i];
    let _e215 = Controls._Size;
    let _e217 = (vec4<f32>(_e202.x, (_e206 - _e202.y), _e202.z, _e202.w).xy / _e215.xy);
    switch bitcast<i32>(0u) {
        default: {
            let _e221 = (1f - _e217.y);
            let _e222 = vec2<f32>(_e217.x, _e221);
            let _e225 = Controls.Clock[2i];
            let _e226 = i32(_e225);
            if (_e226 == 302i) {
                let _e229 = ((_e222 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(1.7778f, 1f));
                let _e233 = (_e229.x + (0.112f * _e229.y));
                let _e236 = abs((_e233 + 0.105f));
                let _e237 = (_e236 - 0.082f);
                let _e240 = (abs(_e229.y) - 0.074f);
                phi_743_ = vec4<f32>(1f, 0.954f, 0.905f, (1f - smoothstep(-0.008f, 0.007f, min(min(max((abs(_e237) - 0.018f), _e240), max((abs(((_e229.y - 0.027f) + (_e236 * 1.22f))) - 0.021f), max(_e237, _e240))), max((abs(((_e229.y - 0.068f) + (1.88f * abs((_e233 - 0.112f))))) - 0.038f), _e240)))));
                break;
            }
            if (_e226 == 301i) {
                let _e266 = Controls._Size[2i];
                let _e272 = length(((_e222 - vec2<f32>(0.37f, 0.33f)) * vec2<f32>(_e266, 1f)));
                let _e277 = (_e222 * vec2<f32>(38f, 22f));
                let _e281 = fract((floor(_e277).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e286 = (_e281 + vec3(dot(_e281, (_e281.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e312 = fract((vec2<f32>(floor((_e222 * vec2<f32>(11f, 9f)).x), 11f).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e317 = (_e312 + vec3(dot(_e312, (_e312.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e324 = (0.32f * fract(((_e317.x + _e317.y) * _e317.z)));
                phi_381_ = mix(((mix(vec3<f32>(0.018f, 0.036f, 0.157f), vec3<f32>(0.16f, 0.59f, 0.66f), vec3(smoothstep(-0.03f, 0.78f, _e221))) + (vec3<f32>(0.15f, 0.33f, 0.29f) * exp((-7f * _e272)))) + vec3((step(0.89f, fract(((_e286.x + _e286.y) * _e286.z))) * (1f - smoothstep(0.015f, 0.135f, length((fract(_e277) - vec2<f32>(0.5f, 0.5f)))))))), vec3<f32>(0.89f, 1f, 1f), vec3((1f - smoothstep(0.123f, 0.133f, _e272))));
                if (_e221 > (0.39f + _e324)) {
                    let _e327 = (_e222 * vec2<f32>(33f, 18f));
                    let _e330 = abs((fract(_e327) - vec2<f32>(0.5f, 0.5f)));
                    let _e342 = fract((floor(_e327).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                    let _e347 = (_e342 + vec3(dot(_e342, (_e342.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                    phi_381_ = select(vec3<f32>(0.058f, 0.16f, 0.278f), vec3<f32>(0.99f, 0.73f, 0.41f), vec3(((((_e221 > (_e324 + 0.42999998f)) && (_e330.x < 0.22f)) && (_e330.y < 0.29f)) && (fract(((_e347.x + _e347.y) * _e347.z)) > 0.5f))));
                }
                let _e359 = phi_381_;
                let _e366 = select(_e359, vec3<f32>(0.01f, 0.034f, 0.122f), vec3((_e221 > (0.82f - (0.13f * sin((_e217.x * 4f)))))));
                phi_743_ = vec4<f32>(_e366.x, _e366.y, _e366.z, 1f);
                break;
            }
            let _e374 = Controls._Size[2i];
            let _e383 = length(((_e222 - vec2<f32>(0.62f, 0.395f)) * vec2<f32>(_e374, 1f)));
            let _e389 = (1f - smoothstep(0.145f, 0.156f, _e383));
            let _e398 = vec2<f32>((_e217.x * 7f), 0f);
            let _e400 = vec2<i32>(floor(_e398));
            let _e401 = fract(_e398);
            let _e405 = ((_e401 * _e401) * (vec2<f32>(3f, 3f) - (_e401 * 2f)));
            let _e415 = Controls._C[3i];
            let _e417 = (u32(_e415) * 2246822507u);
            let _e418 = (((bitcast<u32>(_e400.x) * 1367130551u) ^ (bitcast<u32>(_e400.y) * 2654435769u)) ^ _e417);
            let _e422 = ((_e418 ^ (_e418 >> bitcast<u32>(16u))) * 2146121005u);
            let _e426 = ((_e422 ^ (_e422 >> bitcast<u32>(15u))) * 2221713035u);
            let _e434 = (_e400 + vec2<i32>(1i, 0i));
            let _e442 = (((bitcast<u32>(_e434.x) * 1367130551u) ^ (bitcast<u32>(_e434.y) * 2654435769u)) ^ _e417);
            let _e446 = ((_e442 ^ (_e442 >> bitcast<u32>(16u))) * 2146121005u);
            let _e450 = ((_e446 ^ (_e446 >> bitcast<u32>(15u))) * 2221713035u);
            let _e460 = (_e400 + vec2<i32>(0i, 1i));
            let _e468 = (((bitcast<u32>(_e460.x) * 1367130551u) ^ (bitcast<u32>(_e460.y) * 2654435769u)) ^ _e417);
            let _e472 = ((_e468 ^ (_e468 >> bitcast<u32>(16u))) * 2146121005u);
            let _e476 = ((_e472 ^ (_e472 >> bitcast<u32>(15u))) * 2221713035u);
            let _e484 = (_e400 + vec2<i32>(1i, 1i));
            let _e492 = (((bitcast<u32>(_e484.x) * 1367130551u) ^ (bitcast<u32>(_e484.y) * 2654435769u)) ^ _e417);
            let _e496 = ((_e492 ^ (_e492 >> bitcast<u32>(16u))) * 2146121005u);
            let _e500 = ((_e496 ^ (_e496 >> bitcast<u32>(15u))) * 2221713035u);
            let _e512 = ((0.523f + (0.09f * sin(((_e217.x * 6.2f) - 1f)))) + (0.14f * mix(mix((f32(((_e426 ^ (_e426 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e450 ^ (_e450 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e405.x), mix((f32(((_e476 ^ (_e476 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e500 ^ (_e500 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e405.x), _e405.y)));
            phi_562_ = mix(mix(mix((mix(mix(vec3<f32>(0.085f, 0.086f, 0.31f), vec3<f32>(0.99f, 0.43f, 0.42f), vec3(smoothstep(-0.12f, 0.49f, _e221))), vec3<f32>(1f, 0.8f, 0.49f), vec3(smoothstep(0.31f, 0.64f, _e221))) + (vec3<f32>(0.41f, 0.27f, 0.11f) * exp((_e383 * -4.8f)))), vec3<f32>(1f, 0.962f, 0.77f), vec3(_e389)), vec3<f32>(0.48f, 0.23f, 0.38f), vec3(smoothstep((_e512 - 0.065f), (_e512 - 0.05f), _e221))), vec3<f32>(0.18f, 0.14f, 0.32f), vec3(smoothstep((_e512 - 0.009f), (_e512 + 0.004f), _e221)));
            if (_e221 > 0.63f) {
                let _e528 = fract((floor((_e222 * vec2<f32>(27f, 124f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e533 = (_e528 + vec3(dot(_e528, (_e528.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e539 = fract(((_e533.x + _e533.y) * _e533.z));
                phi_562_ = (mix(vec3<f32>(0.16f, 0.52f, 0.64f), vec3<f32>(0.03f, 0.11f, 0.27f), vec3(smoothstep(0.55f, 1f, _e221))) + (vec3((_e539 * 0.12f)) + ((vec3<f32>(0.99f, 0.49f, 0.23f) * exp((abs((((_e217.x - 0.62f) + (_e539 * 0.09f)) - 0.045f)) * -10f))) * _e539)));
            }
            let _e557 = phi_562_;
            let _e558 = (_e222 - vec2<f32>(0.238f, 0.57f));
            let _e563 = abs(_e558.x);
            phi_585_ = _e557;
            if (((_e563 < (0.023f + (_e558.y * 0.046f))) && (_e558.y > -0.37f)) && (_e558.y < 0.16f)) {
                phi_585_ = (mix(vec3<f32>(0.99f, 0.91f, 0.74f), vec3<f32>(0.85f, 0.13f, 0.18f), vec3(step(0.46f, fract(((_e558.y + 0.11f) * 7f))))) * mix(1f, 0.6f, step(_e558.x, -0.002f)));
            }
            let _e579 = phi_585_;
            let _e612 = vec2<f32>((_e217.x * 21f), 9f);
            let _e614 = vec2<i32>(floor(_e612));
            let _e615 = fract(_e612);
            let _e619 = ((_e615 * _e615) * (vec2<f32>(3f, 3f) - (_e615 * 2f)));
            let _e627 = (((bitcast<u32>(_e614.x) * 1367130551u) ^ (bitcast<u32>(_e614.y) * 2654435769u)) ^ _e417);
            let _e631 = ((_e627 ^ (_e627 >> bitcast<u32>(16u))) * 2146121005u);
            let _e635 = ((_e631 ^ (_e631 >> bitcast<u32>(15u))) * 2221713035u);
            let _e643 = (_e614 + vec2<i32>(1i, 0i));
            let _e651 = (((bitcast<u32>(_e643.x) * 1367130551u) ^ (bitcast<u32>(_e643.y) * 2654435769u)) ^ _e417);
            let _e655 = ((_e651 ^ (_e651 >> bitcast<u32>(16u))) * 2146121005u);
            let _e659 = ((_e655 ^ (_e655 >> bitcast<u32>(15u))) * 2221713035u);
            let _e669 = (_e614 + vec2<i32>(0i, 1i));
            let _e677 = (((bitcast<u32>(_e669.x) * 1367130551u) ^ (bitcast<u32>(_e669.y) * 2654435769u)) ^ _e417);
            let _e681 = ((_e677 ^ (_e677 >> bitcast<u32>(16u))) * 2146121005u);
            let _e685 = ((_e681 ^ (_e681 >> bitcast<u32>(15u))) * 2221713035u);
            let _e693 = (_e614 + vec2<i32>(1i, 1i));
            let _e701 = (((bitcast<u32>(_e693.x) * 1367130551u) ^ (bitcast<u32>(_e693.y) * 2654435769u)) ^ _e417);
            let _e705 = ((_e701 ^ (_e701 >> bitcast<u32>(16u))) * 2146121005u);
            let _e709 = ((_e705 ^ (_e705 >> bitcast<u32>(15u))) * 2221713035u);
            let _e721 = ((0.84f - (0.21f * cos(((_e217.x * 5.1f) - 0.36f)))) + (0.08f * mix(mix((f32(((_e635 ^ (_e635 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e659 ^ (_e659 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e619.x), mix((f32(((_e685 ^ (_e685 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e709 ^ (_e709 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e619.x), _e619.y)));
            phi_737_ = 1f;
            if ((_e226 == 90i) || (_e226 == 91i)) {
                phi_737_ = (1f - smoothstep(0.033f, 0.041f, length(max((abs(((_e222 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(1f, 0.6f))) - vec2<f32>(0.193f, 0.193f)), vec2<f32>(0f, 0f)))));
            }
            let _e746 = phi_737_;
            let _e747 = clamp(select(mix(select(select(_e579, vec3<f32>(0.08f, 0.06f, 0.18f), vec3(((((_e563 < 0.033f) && (abs((_e558.y + 0.31f)) < 0.014f)) || ((_e563 < 0.02f) && (abs((_e558.y + 0.355f)) < 0.05f))) || (((_e563 * 1.9f) < (_e558.y + 0.449f)) && (_e558.y < -0.39f))))), vec3<f32>(1f, 1f, 0.74f), vec3(((_e563 < 0.012f) && (abs((_e558.y + 0.353f)) < 0.023f)))), vec3<f32>(0.026f, 0.045f, 0.103f), vec3(smoothstep((_e721 - 0.008f), (_e721 + 0.003f), _e221))), vec3<f32>(0f, 1f, 0f), vec3((((_e226 == 86i) && (_e221 < 0.5f)) && (_e389 < 0.2f)))), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f));
            phi_743_ = vec4<f32>(_e747.x, _e747.y, _e747.z, _e746);
            break;
        }
    }
    let _e753 = phi_743_;
    let _e756 = (_e753.xyz * _e753.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e756.x, _e756.y, _e756.z, _e753.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
