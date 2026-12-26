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
    var phi_183_: vec2<f32>;
    var phi_186_: f32;
    var phi_188_: f32;
    var phi_190_: i32;
    var phi_310_: vec2<f32>;
    var phi_313_: f32;
    var phi_315_: f32;
    var phi_317_: i32;
    var local: f32;
    var local_1: f32;
    var phi_442_: vec2<f32>;
    var phi_445_: f32;
    var phi_447_: f32;
    var phi_449_: i32;
    var local_2: f32;
    var local_3: f32;
    var phi_569_: vec2<f32>;
    var phi_572_: f32;
    var phi_574_: f32;
    var phi_576_: i32;
    var local_4: f32;
    var local_5: f32;
    var local_6: f32;
    var local_7: f32;
    var phi_727_: vec4<f32>;

    let _e77 = global;
    let _e81 = Controls._Size[1i];
    let _e90 = Controls._Size;
    let _e92 = (vec4<f32>(_e77.x, (_e81 - _e77.y), _e77.z, _e77.w).xy / _e90.xy);
    switch bitcast<i32>(0u) {
        default: {
            let _e98 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e92.x, (1f - _e92.y)), 0f);
            let _e103 = (_e98.xyz / vec3(max(0.000001f, _e98.w)));
            let _e107 = vec4<f32>(_e103.x, _e103.y, _e103.z, _e98.w);
            let _e109 = Controls._A;
            let _e111 = Controls._B;
            let _e113 = Controls._D;
            let _e118 = (_e92 - vec2<f32>(_e111.x, (1f - _e111.y)));
            let _e130 = (1f - smoothstep((0.05f + (0.42f * (1f - _e113.z))), (1.05f + (0.42f * _e113.z)), length((_e118 / max(vec2<f32>(0.001f, 0.001f), _e111.zw)))));
            if (_e130 <= 0f) {
                phi_727_ = _e107;
                break;
            }
            let _e134 = Controls.Clock[0i];
            let _e138 = ((_e134 * _e109.w) + _e113.x);
            let _e141 = Controls._Size[2i];
            let _e151 = (((_e118 * vec2<f32>(_e141, 1f)) / vec2(max(0.04f, _e109.y))) - (vec2<f32>(_e113.y, 0.21f) * _e138));
            phi_183_ = ((_e151 * 0.72f) + vec2<f32>((0.07f * _e138), 7f));
            phi_186_ = 0.516f;
            phi_188_ = 0f;
            phi_190_ = 0i;
            loop {
                let _e157 = phi_183_;
                let _e159 = phi_186_;
                let _e161 = phi_188_;
                let _e163 = phi_190_;
                local = _e161;
                if (_e163 < 5i) {
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e166 = vec2<i32>(floor(_e157));
                    let _e167 = fract(_e157);
                    let _e171 = ((_e167 * _e167) * (vec2<f32>(3f, 3f) - (_e167 * 2f)));
                    let _e181 = Controls._C[3i];
                    let _e183 = (u32(_e181) * 2246822507u);
                    let _e184 = (((bitcast<u32>(_e166.x) * 1367130551u) ^ (bitcast<u32>(_e166.y) * 2654435769u)) ^ _e183);
                    let _e188 = ((_e184 ^ (_e184 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e192 = ((_e188 ^ (_e188 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e200 = (_e166 + vec2<i32>(1i, 0i));
                    let _e208 = (((bitcast<u32>(_e200.x) * 1367130551u) ^ (bitcast<u32>(_e200.y) * 2654435769u)) ^ _e183);
                    let _e212 = ((_e208 ^ (_e208 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e216 = ((_e212 ^ (_e212 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e226 = (_e166 + vec2<i32>(0i, 1i));
                    let _e234 = (((bitcast<u32>(_e226.x) * 1367130551u) ^ (bitcast<u32>(_e226.y) * 2654435769u)) ^ _e183);
                    let _e238 = ((_e234 ^ (_e234 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e242 = ((_e238 ^ (_e238 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e250 = (_e166 + vec2<i32>(1i, 1i));
                    let _e258 = (((bitcast<u32>(_e250.x) * 1367130551u) ^ (bitcast<u32>(_e250.y) * 2654435769u)) ^ _e183);
                    let _e262 = ((_e258 ^ (_e258 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e266 = ((_e262 ^ (_e262 >> bitcast<u32>(15u))) * 2221713035u);
                    phi_183_ = (vec2<f32>(((1.66f * _e157.x) - (1.2f * _e157.y)), ((1.2f * _e157.x) + (1.66f * _e157.y))) + vec2<f32>((3.7f + (_e138 * 0.11f)), (-7.3f - (_e138 * 0.15f))));
                    phi_186_ = (_e159 * 0.5f);
                    phi_188_ = (_e161 + (_e159 * mix(mix((f32(((_e192 ^ (_e192 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e216 ^ (_e216 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e171.x), mix((f32(((_e242 ^ (_e242 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e266 ^ (_e266 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e171.x), _e171.y)));
                    phi_190_ = (_e163 + 1i);
                }
            }
            phi_310_ = ((_e151.yx * 0.82f) + vec2<f32>(-2.3f, (-0.08f * _e138)));
            phi_313_ = 0.516f;
            phi_315_ = 0f;
            phi_317_ = 0i;
            loop {
                let _e302 = phi_310_;
                let _e304 = phi_313_;
                let _e306 = phi_315_;
                let _e308 = phi_317_;
                local_1 = _e306;
                if (_e308 < 5i) {
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e311 = vec2<i32>(floor(_e302));
                    let _e312 = fract(_e302);
                    let _e316 = ((_e312 * _e312) * (vec2<f32>(3f, 3f) - (_e312 * 2f)));
                    let _e326 = Controls._C[3i];
                    let _e328 = (u32(_e326) * 2246822507u);
                    let _e329 = (((bitcast<u32>(_e311.x) * 1367130551u) ^ (bitcast<u32>(_e311.y) * 2654435769u)) ^ _e328);
                    let _e333 = ((_e329 ^ (_e329 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e337 = ((_e333 ^ (_e333 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e345 = (_e311 + vec2<i32>(1i, 0i));
                    let _e353 = (((bitcast<u32>(_e345.x) * 1367130551u) ^ (bitcast<u32>(_e345.y) * 2654435769u)) ^ _e328);
                    let _e357 = ((_e353 ^ (_e353 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e361 = ((_e357 ^ (_e357 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e371 = (_e311 + vec2<i32>(0i, 1i));
                    let _e379 = (((bitcast<u32>(_e371.x) * 1367130551u) ^ (bitcast<u32>(_e371.y) * 2654435769u)) ^ _e328);
                    let _e383 = ((_e379 ^ (_e379 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e387 = ((_e383 ^ (_e383 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e395 = (_e311 + vec2<i32>(1i, 1i));
                    let _e403 = (((bitcast<u32>(_e395.x) * 1367130551u) ^ (bitcast<u32>(_e395.y) * 2654435769u)) ^ _e328);
                    let _e407 = ((_e403 ^ (_e403 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e411 = ((_e407 ^ (_e407 >> bitcast<u32>(15u))) * 2221713035u);
                    phi_310_ = (vec2<f32>(((1.66f * _e302.x) - (1.2f * _e302.y)), ((1.2f * _e302.x) + (1.66f * _e302.y))) + vec2<f32>((3.7f + (_e138 * -0.11f)), (-7.3f - (_e138 * -0.15f))));
                    phi_313_ = (_e304 * 0.5f);
                    phi_315_ = (_e306 + (_e304 * mix(mix((f32(((_e337 ^ (_e337 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e361 ^ (_e361 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e316.x), mix((f32(((_e387 ^ (_e387 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e411 ^ (_e411 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e316.x), _e316.y)));
                    phi_317_ = (_e308 + 1i);
                }
            }
            let _e442 = local;
            let _e444 = local_1;
            let _e450 = (_e151 + ((vec2<f32>(_e442, _e444) - vec2<f32>(0.5f, 0.5f)) * (_e109.z * 2.65f)));
            phi_442_ = ((_e450 * 0.73f) + vec2<f32>(-9.4f, (0.03f * _e138)));
            phi_445_ = 0.516f;
            phi_447_ = 0f;
            phi_449_ = 0i;
            loop {
                let _e456 = phi_442_;
                let _e458 = phi_445_;
                let _e460 = phi_447_;
                let _e462 = phi_449_;
                local_2 = _e460;
                local_3 = _e460;
                local_4 = _e460;
                local_7 = _e460;
                if (_e462 < 5i) {
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e465 = vec2<i32>(floor(_e456));
                    let _e466 = fract(_e456);
                    let _e470 = ((_e466 * _e466) * (vec2<f32>(3f, 3f) - (_e466 * 2f)));
                    let _e480 = Controls._C[3i];
                    let _e482 = (u32(_e480) * 2246822507u);
                    let _e483 = (((bitcast<u32>(_e465.x) * 1367130551u) ^ (bitcast<u32>(_e465.y) * 2654435769u)) ^ _e482);
                    let _e487 = ((_e483 ^ (_e483 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e491 = ((_e487 ^ (_e487 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e499 = (_e465 + vec2<i32>(1i, 0i));
                    let _e507 = (((bitcast<u32>(_e499.x) * 1367130551u) ^ (bitcast<u32>(_e499.y) * 2654435769u)) ^ _e482);
                    let _e511 = ((_e507 ^ (_e507 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e515 = ((_e511 ^ (_e511 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e525 = (_e465 + vec2<i32>(0i, 1i));
                    let _e533 = (((bitcast<u32>(_e525.x) * 1367130551u) ^ (bitcast<u32>(_e525.y) * 2654435769u)) ^ _e482);
                    let _e537 = ((_e533 ^ (_e533 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e541 = ((_e537 ^ (_e537 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e549 = (_e465 + vec2<i32>(1i, 1i));
                    let _e557 = (((bitcast<u32>(_e549.x) * 1367130551u) ^ (bitcast<u32>(_e549.y) * 2654435769u)) ^ _e482);
                    let _e561 = ((_e557 ^ (_e557 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e565 = ((_e561 ^ (_e561 >> bitcast<u32>(15u))) * 2221713035u);
                    phi_442_ = (vec2<f32>(((1.66f * _e456.x) - (1.2f * _e456.y)), ((1.2f * _e456.x) + (1.66f * _e456.y))) + vec2<f32>((3.7f + (_e138 * 0.044f)), (-7.3f - (_e138 * 0.060000002f))));
                    phi_445_ = (_e458 * 0.5f);
                    phi_447_ = (_e460 + (_e458 * mix(mix((f32(((_e491 ^ (_e491 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e515 ^ (_e515 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e470.x), mix((f32(((_e541 ^ (_e541 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e565 ^ (_e565 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e470.x), _e470.y)));
                    phi_449_ = (_e462 + 1i);
                }
            }
            let _e597 = local_2;
            let _e600 = local_3;
            phi_569_ = ((_e450 * vec2<f32>(1.25f, 2.2f)) + vec2<f32>((2.5f * _e597), (_e109.z * _e600)));
            phi_572_ = 0.516f;
            phi_574_ = 0f;
            phi_576_ = 0i;
            loop {
                let _e605 = phi_569_;
                let _e607 = phi_572_;
                let _e609 = phi_574_;
                let _e611 = phi_576_;
                local_5 = _e609;
                local_6 = _e609;
                if (_e611 < 5i) {
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e614 = vec2<i32>(floor(_e605));
                    let _e615 = fract(_e605);
                    let _e619 = ((_e615 * _e615) * (vec2<f32>(3f, 3f) - (_e615 * 2f)));
                    let _e629 = Controls._C[3i];
                    let _e631 = (u32(_e629) * 2246822507u);
                    let _e632 = (((bitcast<u32>(_e614.x) * 1367130551u) ^ (bitcast<u32>(_e614.y) * 2654435769u)) ^ _e631);
                    let _e636 = ((_e632 ^ (_e632 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e640 = ((_e636 ^ (_e636 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e648 = (_e614 + vec2<i32>(1i, 0i));
                    let _e656 = (((bitcast<u32>(_e648.x) * 1367130551u) ^ (bitcast<u32>(_e648.y) * 2654435769u)) ^ _e631);
                    let _e660 = ((_e656 ^ (_e656 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e664 = ((_e660 ^ (_e660 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e674 = (_e614 + vec2<i32>(0i, 1i));
                    let _e682 = (((bitcast<u32>(_e674.x) * 1367130551u) ^ (bitcast<u32>(_e674.y) * 2654435769u)) ^ _e631);
                    let _e686 = ((_e682 ^ (_e682 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e690 = ((_e686 ^ (_e686 >> bitcast<u32>(15u))) * 2221713035u);
                    let _e698 = (_e614 + vec2<i32>(1i, 1i));
                    let _e706 = (((bitcast<u32>(_e698.x) * 1367130551u) ^ (bitcast<u32>(_e698.y) * 2654435769u)) ^ _e631);
                    let _e710 = ((_e706 ^ (_e706 >> bitcast<u32>(16u))) * 2146121005u);
                    let _e714 = ((_e710 ^ (_e710 >> bitcast<u32>(15u))) * 2221713035u);
                    phi_569_ = (vec2<f32>(((1.66f * _e605.x) - (1.2f * _e605.y)), ((1.2f * _e605.x) + (1.66f * _e605.y))) + vec2<f32>((3.7f + (_e138 * 0.11f)), (-7.3f - (_e138 * 0.15f))));
                    phi_572_ = (_e607 * 0.5f);
                    phi_574_ = (_e609 + (_e607 * mix(mix((f32(((_e640 ^ (_e640 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e664 ^ (_e664 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e619.x), mix((f32(((_e690 ^ (_e690 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e714 ^ (_e714 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e619.x), _e619.y)));
                    phi_576_ = (_e611 + 1i);
                }
            }
            let _e745 = local_4;
            let _e748 = local_5;
            let _e751 = smoothstep(0.37f, 0.86f, ((_e745 * 0.62f) + (0.38f * _e748)));
            let _e755 = local_6;
            let _e759 = (1f - smoothstep(0.008f, (0.13f + (0.07f * _e113.z)), abs((0.575f - _e755))));
            let _e774 = Controls._C;
            let _e777 = local_7;
            let _e784 = mix(_e107.xyz, (_e774.xyz * ((0.74f + (0.38f * _e777)) + (0.12f * _e759))), vec3(((_e130 * _e109.x) * (1f - exp((clamp(((_e751 * 0.94f) + (_e759 * (0.14f + (0.32f * _e751)))), 0f, 1f) * -1.5f))))));
            phi_727_ = vec4<f32>(_e784.x, _e784.y, _e784.z, _e98.w);
            break;
        }
    }
    let _e790 = phi_727_;
    let _e793 = (_e790.xyz * _e790.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e793.x, _e793.y, _e793.z, _e790.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
