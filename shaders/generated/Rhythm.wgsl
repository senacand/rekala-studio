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
    var phi_768_: vec2<f32>;
    var phi_771_: i32;
    var phi_815_: vec4<f32>;
    var phi_816_: bool;
    var phi_899_: vec2<f32>;
    var phi_900_: vec2<f32>;
    var phi_901_: vec2<f32>;
    var phi_902_: vec2<f32>;
    var phi_903_: vec2<f32>;
    var phi_904_: vec2<f32>;
    var phi_905_: vec2<f32>;
    var phi_906_: vec2<f32>;
    var phi_907_: vec2<f32>;
    var phi_957_: vec4<f32>;
    var local: vec2<f32>;
    var local_1: vec2<f32>;

    let _e70 = global;
    let _e74 = Controls._Size[1i];
    let _e83 = Controls._Size;
    let _e84 = _e83.xy;
    let _e85 = (vec4<f32>(_e70.x, (_e74 - _e70.y), _e70.z, _e70.w).xy / _e84);
    switch bitcast<i32>(0u) {
        default: {
            let _e89 = (1f - _e85.y);
            let _e91 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e85.x, _e89), 0f);
            let _e96 = (_e91.xyz / vec3(max(0.000001f, _e91.w)));
            let _e100 = vec4<f32>(_e96.x, _e96.y, _e96.z, _e91.w);
            let _e102 = Controls._A;
            let _e104 = Controls._B;
            let _e107 = Controls.Clock[0i];
            let _e111 = ((_e107 * _e102.w) + _e104.x);
            let _e115 = Controls._Size[2i];
            let _e116 = vec2<f32>(_e115, 1f);
            let _e117 = ((_e85 - vec2<f32>(0.5f, 0.5f)) * _e116);
            let _e120 = Controls.Clock[2i];
            let _e121 = i32(_e120);
            if (_e121 == 92i) {
                let _e126 = vec2<f32>((_e111 * 5f), 2f);
                let _e128 = vec2<i32>(floor(_e126));
                let _e129 = fract(_e126);
                let _e133 = ((_e129 * _e129) * (vec2<f32>(3f, 3f) - (_e129 * 2f)));
                let _e143 = Controls._C[3i];
                let _e145 = (u32(_e143) * 2246822507u);
                let _e146 = (((bitcast<u32>(_e128.x) * 1367130551u) ^ (bitcast<u32>(_e128.y) * 2654435769u)) ^ _e145);
                let _e150 = ((_e146 ^ (_e146 >> bitcast<u32>(16u))) * 2146121005u);
                let _e154 = ((_e150 ^ (_e150 >> bitcast<u32>(15u))) * 2221713035u);
                let _e162 = (_e128 + vec2<i32>(1i, 0i));
                let _e170 = (((bitcast<u32>(_e162.x) * 1367130551u) ^ (bitcast<u32>(_e162.y) * 2654435769u)) ^ _e145);
                let _e174 = ((_e170 ^ (_e170 >> bitcast<u32>(16u))) * 2146121005u);
                let _e178 = ((_e174 ^ (_e174 >> bitcast<u32>(15u))) * 2221713035u);
                let _e188 = (_e128 + vec2<i32>(0i, 1i));
                let _e196 = (((bitcast<u32>(_e188.x) * 1367130551u) ^ (bitcast<u32>(_e188.y) * 2654435769u)) ^ _e145);
                let _e200 = ((_e196 ^ (_e196 >> bitcast<u32>(16u))) * 2146121005u);
                let _e204 = ((_e200 ^ (_e200 >> bitcast<u32>(15u))) * 2221713035u);
                let _e212 = (_e128 + vec2<i32>(1i, 1i));
                let _e220 = (((bitcast<u32>(_e212.x) * 1367130551u) ^ (bitcast<u32>(_e212.y) * 2654435769u)) ^ _e145);
                let _e224 = ((_e220 ^ (_e220 >> bitcast<u32>(16u))) * 2146121005u);
                let _e228 = ((_e224 ^ (_e224 >> bitcast<u32>(15u))) * 2221713035u);
                let _e241 = ((radians(_e102.z) * (mix(mix((f32(((_e154 ^ (_e154 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e178 ^ (_e178 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e133.x), mix((f32(((_e204 ^ (_e204 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e228 ^ (_e228 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e133.x), _e133.y) - 0.5f)) * 2f);
                let _e243 = vec2<f32>((_e111 * 13f), 1f);
                let _e245 = vec2<i32>(floor(_e243));
                let _e246 = fract(_e243);
                let _e250 = ((_e246 * _e246) * (vec2<f32>(3f, 3f) - (_e246 * 2f)));
                let _e258 = (((bitcast<u32>(_e245.x) * 1367130551u) ^ (bitcast<u32>(_e245.y) * 2654435769u)) ^ _e145);
                let _e262 = ((_e258 ^ (_e258 >> bitcast<u32>(16u))) * 2146121005u);
                let _e266 = ((_e262 ^ (_e262 >> bitcast<u32>(15u))) * 2221713035u);
                let _e274 = (_e245 + vec2<i32>(1i, 0i));
                let _e282 = (((bitcast<u32>(_e274.x) * 1367130551u) ^ (bitcast<u32>(_e274.y) * 2654435769u)) ^ _e145);
                let _e286 = ((_e282 ^ (_e282 >> bitcast<u32>(16u))) * 2146121005u);
                let _e290 = ((_e286 ^ (_e286 >> bitcast<u32>(15u))) * 2221713035u);
                let _e300 = (_e245 + vec2<i32>(0i, 1i));
                let _e308 = (((bitcast<u32>(_e300.x) * 1367130551u) ^ (bitcast<u32>(_e300.y) * 2654435769u)) ^ _e145);
                let _e312 = ((_e308 ^ (_e308 >> bitcast<u32>(16u))) * 2146121005u);
                let _e316 = ((_e312 ^ (_e312 >> bitcast<u32>(15u))) * 2221713035u);
                let _e324 = (_e245 + vec2<i32>(1i, 1i));
                let _e332 = (((bitcast<u32>(_e324.x) * 1367130551u) ^ (bitcast<u32>(_e324.y) * 2654435769u)) ^ _e145);
                let _e336 = ((_e332 ^ (_e332 >> bitcast<u32>(16u))) * 2146121005u);
                let _e340 = ((_e336 ^ (_e336 >> bitcast<u32>(15u))) * 2221713035u);
                let _e352 = vec2<f32>((_e111 * 17f), 7f);
                let _e354 = vec2<i32>(floor(_e352));
                let _e355 = fract(_e352);
                let _e359 = ((_e355 * _e355) * (vec2<f32>(3f, 3f) - (_e355 * 2f)));
                let _e367 = (((bitcast<u32>(_e354.x) * 1367130551u) ^ (bitcast<u32>(_e354.y) * 2654435769u)) ^ _e145);
                let _e371 = ((_e367 ^ (_e367 >> bitcast<u32>(16u))) * 2146121005u);
                let _e375 = ((_e371 ^ (_e371 >> bitcast<u32>(15u))) * 2221713035u);
                let _e383 = (_e354 + vec2<i32>(1i, 0i));
                let _e391 = (((bitcast<u32>(_e383.x) * 1367130551u) ^ (bitcast<u32>(_e383.y) * 2654435769u)) ^ _e145);
                let _e395 = ((_e391 ^ (_e391 >> bitcast<u32>(16u))) * 2146121005u);
                let _e399 = ((_e395 ^ (_e395 >> bitcast<u32>(15u))) * 2221713035u);
                let _e409 = (_e354 + vec2<i32>(0i, 1i));
                let _e417 = (((bitcast<u32>(_e409.x) * 1367130551u) ^ (bitcast<u32>(_e409.y) * 2654435769u)) ^ _e145);
                let _e421 = ((_e417 ^ (_e417 >> bitcast<u32>(16u))) * 2146121005u);
                let _e425 = ((_e421 ^ (_e421 >> bitcast<u32>(15u))) * 2221713035u);
                let _e433 = (_e354 + vec2<i32>(1i, 1i));
                let _e441 = (((bitcast<u32>(_e433.x) * 1367130551u) ^ (bitcast<u32>(_e433.y) * 2654435769u)) ^ _e145);
                let _e445 = ((_e441 ^ (_e441 >> bitcast<u32>(16u))) * 2146121005u);
                let _e449 = ((_e445 ^ (_e445 >> bitcast<u32>(15u))) * 2221713035u);
                let _e462 = sin(_e241);
                let _e463 = cos(_e241);
                phi_907_ = ((vec2<f32>(0.5f, 0.5f) + (vec2<f32>(((_e117.x * _e463) - (_e117.y * _e462)), ((_e117.y * _e463) + (_e117.x * _e462))) / (_e116 * (1f + _e104.y)))) + (((((vec2<f32>(mix(mix((f32(((_e266 ^ (_e266 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e290 ^ (_e290 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e250.x), mix((f32(((_e316 ^ (_e316 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e340 ^ (_e340 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e250.x), _e250.y), mix(mix((f32(((_e375 ^ (_e375 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e399 ^ (_e399 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e359.x), mix((f32(((_e425 ^ (_e425 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e449 ^ (_e449 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e359.x), _e359.y)) - vec2<f32>(0.5f, 0.5f)) * _e102.y) * 2f) / _e84) * (_e74 * 0.0009259259f)));
            } else {
                if (_e121 == 93i) {
                    let _e499 = vec2<f32>(_e104.y, (1f - _e104.z));
                    phi_906_ = (_e499 + ((_e85 - _e499) / vec2((1f + (_e102.y * exp((-(fract((((_e107 + _e104.x) * _e102.z) * 0.016666668f))) * (1.8f + (8f * _e102.w)))))))));
                } else {
                    if (_e121 == 94i) {
                        let _e509 = radians(_e104.y);
                        let _e510 = cos(_e509);
                        let _e511 = sin(_e509);
                        phi_905_ = (_e85 + ((((vec2<f32>(_e511, _e510) * _e102.y) * sin((6.2831855f * ((dot(_e117, vec2<f32>(_e510, -(_e511))) * _e102.z) - _e111)))) / _e84) * (_e74 * 0.0009259259f)));
                    } else {
                        if (_e121 == 95i) {
                            let _e534 = (((_e117 * vec2<f32>(11f, 5f)) / vec2(_e102.z)) + (vec2<f32>(0.32f, 1.27f) * _e111));
                            let _e536 = vec2<i32>(floor(_e534));
                            let _e537 = fract(_e534);
                            let _e541 = ((_e537 * _e537) * (vec2<f32>(3f, 3f) - (_e537 * 2f)));
                            let _e551 = Controls._C[3i];
                            let _e553 = (u32(_e551) * 2246822507u);
                            let _e554 = (((bitcast<u32>(_e536.x) * 1367130551u) ^ (bitcast<u32>(_e536.y) * 2654435769u)) ^ _e553);
                            let _e558 = ((_e554 ^ (_e554 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e562 = ((_e558 ^ (_e558 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e570 = (_e536 + vec2<i32>(1i, 0i));
                            let _e578 = (((bitcast<u32>(_e570.x) * 1367130551u) ^ (bitcast<u32>(_e570.y) * 2654435769u)) ^ _e553);
                            let _e582 = ((_e578 ^ (_e578 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e586 = ((_e582 ^ (_e582 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e596 = (_e536 + vec2<i32>(0i, 1i));
                            let _e604 = (((bitcast<u32>(_e596.x) * 1367130551u) ^ (bitcast<u32>(_e596.y) * 2654435769u)) ^ _e553);
                            let _e608 = ((_e604 ^ (_e604 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e612 = ((_e608 ^ (_e608 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e620 = (_e536 + vec2<i32>(1i, 1i));
                            let _e628 = (((bitcast<u32>(_e620.x) * 1367130551u) ^ (bitcast<u32>(_e620.y) * 2654435769u)) ^ _e553);
                            let _e632 = ((_e628 ^ (_e628 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e636 = ((_e632 ^ (_e632 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e648 = (_e534.yx + vec2<f32>(7.3f, 7.3f));
                            let _e650 = vec2<i32>(floor(_e648));
                            let _e651 = fract(_e648);
                            let _e655 = ((_e651 * _e651) * (vec2<f32>(3f, 3f) - (_e651 * 2f)));
                            let _e663 = (((bitcast<u32>(_e650.x) * 1367130551u) ^ (bitcast<u32>(_e650.y) * 2654435769u)) ^ _e553);
                            let _e667 = ((_e663 ^ (_e663 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e671 = ((_e667 ^ (_e667 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e679 = (_e650 + vec2<i32>(1i, 0i));
                            let _e687 = (((bitcast<u32>(_e679.x) * 1367130551u) ^ (bitcast<u32>(_e679.y) * 2654435769u)) ^ _e553);
                            let _e691 = ((_e687 ^ (_e687 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e695 = ((_e691 ^ (_e691 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e705 = (_e650 + vec2<i32>(0i, 1i));
                            let _e713 = (((bitcast<u32>(_e705.x) * 1367130551u) ^ (bitcast<u32>(_e705.y) * 2654435769u)) ^ _e553);
                            let _e717 = ((_e713 ^ (_e713 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e721 = ((_e717 ^ (_e717 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e729 = (_e650 + vec2<i32>(1i, 1i));
                            let _e737 = (((bitcast<u32>(_e729.x) * 1367130551u) ^ (bitcast<u32>(_e729.y) * 2654435769u)) ^ _e553);
                            let _e741 = ((_e737 ^ (_e737 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e745 = ((_e741 ^ (_e741 >> bitcast<u32>(15u))) * 2221713035u);
                            phi_904_ = (_e85 + ((((((vec2<f32>(mix(mix((f32(((_e562 ^ (_e562 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e586 ^ (_e586 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e541.x), mix((f32(((_e612 ^ (_e612 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e636 ^ (_e636 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e541.x), _e541.y), mix(mix((f32(((_e671 ^ (_e671 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e695 ^ (_e695 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e655.x), mix((f32(((_e721 ^ (_e721 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e745 ^ (_e745 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e655.x), _e655.y)) - vec2<f32>(0.5f, 0.5f)) * _e102.y) * mix(1f, _e89, _e104.y)) * 2f) / _e84) * (_e74 * 0.0009259259f)));
                        } else {
                            if (_e121 == 96i) {
                                let _e771 = vec2<f32>(_e102.z, (1f - _e102.w));
                                let _e779 = (1f + (_e102.y * sin((((_e107 * _e104.x) + _e104.y) * 6.2831855f))));
                                phi_903_ = (_e771 + ((_e85 - _e771) * vec2<f32>(_e779, (1f / _e779))));
                            } else {
                                if (_e121 == 97i) {
                                    let _e789 = ((_e85 * _e102.yz) + _e104.xy);
                                    phi_902_ = select(fract(_e789), (vec2<f32>(1f, 1f) - abs(((fract((_e789 * 0.5f)) * 2f) - vec2<f32>(1f, 1f)))), vec2((_e102.w > 0.5f)));
                                } else {
                                    if (_e121 == 98i) {
                                        phi_768_ = _e85;
                                        phi_771_ = 0i;
                                        loop {
                                            let _e805 = phi_768_;
                                            let _e807 = phi_771_;
                                            phi_815_ = vec4<f32>();
                                            phi_816_ = false;
                                            local_1 = _e805;
                                            if (_e807 < 10i) {
                                                let _e810 = ((_e805 - vec2<f32>(_e102.z, (1f - _e102.w))) * _e116);
                                                let _e811 = radians(_e104.x);
                                                let _e812 = sin(_e811);
                                                let _e813 = cos(_e811);
                                                let _e825 = (vec2<f32>(((_e810.x * _e813) - (_e810.y * _e812)), ((_e810.y * _e813) + (_e810.x * _e812))) / (_e116 * _e102.y));
                                                let _e827 = abs(_e825);
                                                local = (_e825 + vec2<f32>(0.5f, 0.5f));
                                                if any((_e827 > vec2<f32>(0.5f, 0.5f))) {
                                                    phi_815_ = vec4<f32>();
                                                    phi_816_ = false;
                                                    break;
                                                }
                                                if any((_e827 > vec2((0.5f - _e104.y)))) {
                                                    let _e838 = Controls._A[0i];
                                                    let _e841 = mix(_e100.xyz, vec3<f32>(1f, 1f, 1f), vec3(clamp(_e838, 0f, 1f)));
                                                    phi_815_ = vec4<f32>(_e841.x, _e841.y, _e841.z, _e91.w);
                                                    phi_816_ = true;
                                                    break;
                                                }
                                                continue;
                                            } else {
                                                break;
                                            }
                                            continuing {
                                                let _e1002 = local;
                                                phi_768_ = _e1002;
                                                phi_771_ = (_e807 + 1i);
                                            }
                                        }
                                        let _e848 = phi_815_;
                                        let _e850 = phi_816_;
                                        phi_957_ = _e848;
                                        if _e850 {
                                            break;
                                        }
                                        let _e1010 = local_1;
                                        phi_901_ = _e1010;
                                    } else {
                                        if (_e121 == 99i) {
                                            let _e856 = radians(_e102.y);
                                            let _e863 = (vec2<f32>(cos(_e856), -(sin(_e856))) * select(1f, -1f, (_e104.x > 0.5f)));
                                            phi_900_ = (_e85 - (((_e863 * 2f) * max(0f, dot(_e863, ((_e85 - vec2<f32>(_e102.z, (1f - _e102.w))) * _e116)))) / _e116));
                                        } else {
                                            if (_e121 == 100i) {
                                                let _e874 = (_e104.y > 0.5f);
                                                phi_899_ = fract((_e85 + (((select(vec2<f32>(1f, 0f), vec2<f32>(0f, 1f), vec2(_e874)) * (_e102.z * (select(1f, -1f, (fract((floor((select(_e85.y, _e85.x, _e874) * _e102.y)) * 0.5f)) > 0.25f)) * sin((_e111 * 6.2831855f))))) / _e84) * (_e74 * 0.0009259259f))));
                                            } else {
                                                let _e900 = ((_e85 - vec2<f32>(_e102.z, (1f - _e102.w))) * _e116);
                                                let _e905 = ((_e104.x * _e107) + _e104.y);
                                                phi_899_ = (vec2<f32>(1f, 1f) - abs(((fract((vec2<f32>(((((atan2(_e900.y, (_e900.x + 0.00000001f)) * 0.15915494f) + 0.5f) * _e104.z) + _e905), ((_e102.y / max(0.008f, length(_e900))) - (_e905 * 1.65f))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            }
                                            let _e927 = phi_899_;
                                            phi_900_ = _e927;
                                        }
                                        let _e929 = phi_900_;
                                        phi_901_ = _e929;
                                    }
                                    let _e931 = phi_901_;
                                    phi_902_ = _e931;
                                }
                                let _e933 = phi_902_;
                                phi_903_ = _e933;
                            }
                            let _e935 = phi_903_;
                            phi_904_ = _e935;
                        }
                        let _e937 = phi_904_;
                        phi_905_ = _e937;
                    }
                    let _e939 = phi_905_;
                    phi_906_ = _e939;
                }
                let _e941 = phi_906_;
                phi_907_ = _e941;
            }
            let _e943 = phi_907_;
            let _e949 = (vec2<f32>(1f, 1f) - abs(((fract((_e943 * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
            let _e954 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e949.x, (1f - _e949.y)), 0f);
            let _e959 = (_e954.xyz / vec3(max(0.000001f, _e954.w)));
            let _e966 = Controls._A[0i];
            let _e968 = (_e100.xyz * _e91.w);
            let _e974 = (vec4<f32>(_e959.x, _e959.y, _e959.z, _e954.w).xyz * _e954.w);
            let _e981 = mix(vec4<f32>(_e968.x, _e968.y, _e968.z, _e91.w), vec4<f32>(_e974.x, _e974.y, _e974.z, _e954.w), vec4(clamp(_e966, 0f, 1f)));
            let _e986 = (_e981.xyz / vec3(max(_e981.w, 0.000001f)));
            phi_957_ = vec4<f32>(_e986.x, _e986.y, _e986.z, _e981.w);
            break;
        }
    }
    let _e992 = phi_957_;
    let _e995 = (_e992.xyz * _e992.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e995.x, _e995.y, _e995.z, _e992.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
