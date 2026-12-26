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
    var phi_172_: vec4<f32>;
    var phi_175_: i32;
    var local: vec4<f32>;
    var phi_341_: vec3<f32>;
    var phi_344_: i32;
    var local_1: vec3<f32>;
    var phi_521_: vec3<f32>;
    var phi_586_: vec3<f32>;
    var phi_587_: vec3<f32>;
    var phi_588_: vec3<f32>;
    var phi_589_: vec4<f32>;
    var phi_590_: vec3<f32>;
    var phi_591_: vec4<f32>;
    var phi_592_: vec3<f32>;
    var phi_593_: vec4<f32>;
    var phi_594_: vec3<f32>;
    var phi_595_: vec4<f32>;
    var phi_596_: vec3<f32>;
    var phi_597_: vec4<f32>;
    var phi_598_: vec3<f32>;
    var phi_599_: vec4<f32>;
    var phi_600_: vec3<f32>;
    var phi_601_: vec4<f32>;
    var phi_602_: vec3<f32>;
    var phi_603_: vec4<f32>;
    var phi_604_: vec3<f32>;
    var phi_605_: vec4<f32>;
    var phi_606_: vec3<f32>;
    var phi_607_: vec4<f32>;
    var phi_608_: vec3<f32>;
    var phi_614_: vec4<f32>;

    let _e59 = global;
    let _e63 = Controls._Size[1i];
    let _e65 = (_e63 - _e59.y);
    let _e71 = vec4<f32>(_e59.x, _e65, _e59.z, _e59.w).xy;
    let _e72 = Controls._Size;
    let _e73 = _e72.xy;
    let _e74 = (_e71 / _e73);
    switch bitcast<i32>(0u) {
        default: {
            let _e80 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e74.x, (1f - _e74.y)), 0f);
            let _e85 = (_e80.xyz / vec3(max(0.000001f, _e80.w)));
            let _e89 = vec4<f32>(_e85.x, _e85.y, _e85.z, _e80.w);
            let _e91 = Controls._A;
            let _e92 = _e89.xyz;
            let _e95 = Controls.Clock[2i];
            let _e96 = i32(_e95);
            if (_e96 == 0i) {
                let _e104 = ((((_e92 * exp2(_e91.x)) - vec3<f32>(0.5f, 0.5f, 0.5f)) * _e91.y) + vec3<f32>(0.5f, 0.5f, 0.5f));
                let _e111 = (0.32f * _e91.w);
                phi_607_ = _e89;
                phi_608_ = (mix(vec3(dot(_e104, vec3<f32>(0.2126f, 0.7152f, 0.0722f))), _e104, vec3(_e91.z)) * vec3<f32>((1f + _e111), 1f, (1f - _e111)));
            } else {
                if (_e96 == 1i) {
                    let _e120 = (0.5f * _e91.z);
                    phi_605_ = _e89;
                    phi_606_ = (_e92 * (1f - (_e91.x * smoothstep((_e91.y - _e120), (_e91.y + _e120), length(((_e74 - vec2<f32>(0.5f, 0.5f)) * 1.4142135f))))));
                } else {
                    if (_e96 == 2i) {
                        let _e131 = (_e92 * _e80.w);
                        let _e135 = vec4<f32>(_e131.x, _e131.y, _e131.z, _e80.w);
                        phi_172_ = _e135;
                        phi_175_ = 1i;
                        loop {
                            let _e137 = phi_172_;
                            let _e139 = phi_175_;
                            local = _e137;
                            if (_e139 <= 32i) {
                                continue;
                            } else {
                                break;
                            }
                            continuing {
                                let _e141 = f32(_e139);
                                let _e142 = (_e141 * 2.3999631f);
                                let _e154 = (_e74 + (((vec2<f32>(cos(_e142), sin(_e142)) * (sqrt((_e141 * 0.03125f)) * _e91.x)) / _e73) * (_e63 * 0.0009259259f)));
                                let _e159 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e154.x, (1f - _e154.y)), 0f);
                                let _e164 = (_e159.xyz / vec3(max(0.000001f, _e159.w)));
                                let _e170 = (vec4<f32>(_e164.x, _e164.y, _e164.z, _e159.w).xyz * _e159.w);
                                phi_172_ = (_e137 + vec4<f32>(_e170.x, _e170.y, _e170.z, _e159.w));
                                phi_175_ = (_e139 + 1i);
                            }
                        }
                        let _e178 = local;
                        let _e182 = mix(_e135, (_e178 * vec4<f32>(0.030303031f, 0.030303031f, 0.030303031f, 0.030303031f)), vec4(_e91.y));
                        phi_603_ = vec4<f32>(vec4<f32>().x, vec4<f32>().y, vec4<f32>().z, _e182.w);
                        phi_604_ = (_e182.xyz / vec3(max(0.00001f, _e182.w)));
                    } else {
                        if (_e96 == 3i) {
                            let _e202 = Controls.Clock[1i];
                            let _e207 = fract(((floor((_e71 / vec2(max(0.25f, _e91.y)))) + vec2(_e202)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                            let _e212 = (_e207 + vec3(dot(_e207, (_e207.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                            phi_601_ = _e89;
                            phi_602_ = (_e92 + vec3((_e91.x * (fract(((_e212.x + _e212.y) * _e212.z)) - 0.5f))));
                        } else {
                            if (_e96 == 4i) {
                                let _e224 = (_e74 - vec2<f32>(0.5f, 0.5f));
                                let _e230 = (_e74 + (_e224 * ((2f * _e91.x) * dot(_e224, _e224))));
                                let _e232 = (_e224 * _e91.y);
                                let _e233 = (_e230 + _e232);
                                let _e238 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e233.x, (1f - _e233.y)), 0f);
                                let _e248 = vec2<f32>(_e230.x, (1f - _e230.y));
                                let _e249 = textureSampleLevel(_Source, sampler_Source, _e248, 0f);
                                let _e256 = (_e230 - _e232);
                                let _e261 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e256.x, (1f - _e256.y)), 0f);
                                let _e269 = textureSampleLevel(_Source, sampler_Source, _e248, 0f);
                                phi_599_ = vec4<f32>(vec4<f32>().x, vec4<f32>().y, vec4<f32>().z, _e269.w);
                                phi_600_ = select(vec3<f32>((_e238.xyz / vec3(max(0.000001f, _e238.w))).x, (_e249.xyz / vec3(max(0.000001f, _e249.w))).y, (_e261.xyz / vec3(max(0.000001f, _e261.w))).z), vec3<f32>(0f, 0f, 0f), vec3(any((abs((_e230 - vec2<f32>(0.5f, 0.5f))) > vec2<f32>(0.5f, 0.5f)))));
                            } else {
                                if (_e96 == 5i) {
                                    phi_597_ = _e89;
                                    phi_598_ = mix(_e92, _e91.yzw, vec3(_e91.x));
                                } else {
                                    if (_e96 == 6i) {
                                        phi_341_ = vec3<f32>(0f, 0f, 0f);
                                        phi_344_ = 0i;
                                        loop {
                                            let _e289 = phi_341_;
                                            let _e291 = phi_344_;
                                            local_1 = _e289;
                                            if (_e291 < 28i) {
                                                continue;
                                            } else {
                                                break;
                                            }
                                            continuing {
                                                let _e293 = f32(_e291);
                                                let _e294 = (_e293 * 2.39996f);
                                                let _e306 = (_e74 + ((((vec2<f32>(cos(_e294), sin(_e294)) * sqrt((_e293 * 0.035714287f))) * _e91.z) / _e73) * (_e63 * 0.0009259259f)));
                                                let _e311 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e306.x, (1f - _e306.y)), 0f);
                                                let _e316 = (_e311.xyz / vec3(max(0.000001f, _e311.w)));
                                                let _e322 = (vec4<f32>(_e316.x, _e316.y, _e316.z, _e311.w).xyz * _e311.w);
                                                phi_341_ = (_e289 + (_e322 * smoothstep((_e91.y - 0.06f), (_e91.y + 0.06f), dot(_e322, vec3<f32>(0.2126f, 0.7152f, 0.0722f)))));
                                                phi_344_ = (_e291 + 1i);
                                            }
                                        }
                                        let _e333 = local_1;
                                        let _e335 = ((_e333 * _e91.x) * vec3<f32>(0.035714287f, 0.035714287f, 0.035714287f));
                                        let _e344 = (_e80.w + ((1f - _e80.w) * clamp(max(_e335.x, max(_e335.y, _e335.z)), 0f, 1f)));
                                        phi_595_ = vec4<f32>(vec4<f32>().x, vec4<f32>().y, vec4<f32>().z, _e344);
                                        phi_596_ = (((_e92 * _e80.w) + _e335) / vec3(max(0.00001f, _e344)));
                                    } else {
                                        if (_e96 == 7i) {
                                            phi_593_ = _e89;
                                            phi_594_ = mix(_e92, vec3((_e91.y + ((1f - _e91.y) * dot(_e92, vec3<f32>(0.2126f, 0.7152f, 0.0722f))))), vec3(_e91.x));
                                        } else {
                                            if (_e96 == 8i) {
                                                let _e370 = max(1f, ((_e91.x * _e72.y) * 0.0009259259f));
                                                let _e376 = (((floor((_e71 / vec2(_e370))) + vec2<f32>(0.5f, 0.5f)) * _e370) / _e73);
                                                let _e381 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e376.x, (1f - _e376.y)), 0f);
                                                let _e386 = (_e381.xyz / vec3(max(0.000001f, _e381.w)));
                                                phi_591_ = vec4<f32>(vec4<f32>().x, vec4<f32>().y, vec4<f32>().z, mix(_e80.w, _e381.w, _e91.y));
                                                phi_592_ = mix(_e92, vec4<f32>(_e386.x, _e386.y, _e386.z, _e381.w).xyz, vec3(_e91.y));
                                            } else {
                                                if (_e96 == 9i) {
                                                    let _e405 = ((_e91.xy / _e73) * (_e63 * 0.0009259259f));
                                                    let _e406 = (_e74 + _e405);
                                                    let _e411 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e406.x, (1f - _e406.y)), 0f);
                                                    let _e418 = (_e74 - _e405);
                                                    let _e423 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e418.x, (1f - _e418.y)), 0f);
                                                    let _e435 = max(_e80.w, max(_e411.w, _e423.w));
                                                    phi_589_ = vec4<f32>(vec4<f32>().x, vec4<f32>().y, vec4<f32>().z, _e435);
                                                    phi_590_ = (vec3<f32>(((_e411.xyz / vec3(max(0.000001f, _e411.w))).x * _e411.w), (_e85.y * _e80.w), ((_e423.xyz / vec3(max(0.000001f, _e423.w))).z * _e423.w)) / vec3(max(_e435, 0.00001f)));
                                                } else {
                                                    if (_e96 == 10i) {
                                                        phi_521_ = _e92;
                                                        if any((abs((_e74 - vec2<f32>(0.5f, 0.5f))) > (vec2<f32>(0.5f, 0.5f) - _e91.yx))) {
                                                            let _e453 = Controls._B[0i];
                                                            phi_521_ = vec3<f32>(_e91.z, _e91.w, _e453);
                                                        }
                                                        let _e458 = phi_521_;
                                                        phi_588_ = _e458;
                                                    } else {
                                                        if (_e96 == 11i) {
                                                            let _e464 = max(1f, (floor((_e91.x + 0.5f)) - 1f));
                                                            phi_587_ = mix(_e92, (round((_e92 * _e464)) / vec3(_e464)), vec3(_e91.y));
                                                        } else {
                                                            if (_e96 == 12i) {
                                                                let _e481 = Controls.Clock[1i];
                                                                phi_586_ = (_e92 * (1f - (_e91.x * (0.5f + (0.5f * cos((6.283185f * ((((_e65 * 1080f) / _e72.y) / max(1f, _e91.y)) - ((_e481 * _e91.z) * 0.016666668f)))))))));
                                                            } else {
                                                                if (_e96 == 13i) {
                                                                    let _e498 = mix(_e74, (vec2<f32>(1f, 1f) - _e74), step(vec2<f32>(0.5f, 0.5f), _e91.xy));
                                                                    let _e503 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e498.x, (1f - _e498.y)), 0f);
                                                                    let _e508 = (_e503.xyz / vec3(max(0.000001f, _e503.w)));
                                                                    phi_614_ = vec4<f32>(_e508.x, _e508.y, _e508.z, _e503.w);
                                                                    break;
                                                                }
                                                                phi_586_ = _e92;
                                                            }
                                                            let _e514 = phi_586_;
                                                            phi_587_ = _e514;
                                                        }
                                                        let _e516 = phi_587_;
                                                        phi_588_ = _e516;
                                                    }
                                                    let _e518 = phi_588_;
                                                    phi_589_ = _e89;
                                                    phi_590_ = _e518;
                                                }
                                                let _e520 = phi_589_;
                                                let _e522 = phi_590_;
                                                phi_591_ = _e520;
                                                phi_592_ = _e522;
                                            }
                                            let _e524 = phi_591_;
                                            let _e526 = phi_592_;
                                            phi_593_ = _e524;
                                            phi_594_ = _e526;
                                        }
                                        let _e528 = phi_593_;
                                        let _e530 = phi_594_;
                                        phi_595_ = _e528;
                                        phi_596_ = _e530;
                                    }
                                    let _e532 = phi_595_;
                                    let _e534 = phi_596_;
                                    phi_597_ = _e532;
                                    phi_598_ = _e534;
                                }
                                let _e536 = phi_597_;
                                let _e538 = phi_598_;
                                phi_599_ = _e536;
                                phi_600_ = _e538;
                            }
                            let _e540 = phi_599_;
                            let _e542 = phi_600_;
                            phi_601_ = _e540;
                            phi_602_ = _e542;
                        }
                        let _e544 = phi_601_;
                        let _e546 = phi_602_;
                        phi_603_ = _e544;
                        phi_604_ = _e546;
                    }
                    let _e548 = phi_603_;
                    let _e550 = phi_604_;
                    phi_605_ = _e548;
                    phi_606_ = _e550;
                }
                let _e552 = phi_605_;
                let _e554 = phi_606_;
                phi_607_ = _e552;
                phi_608_ = _e554;
            }
            let _e556 = phi_607_;
            let _e558 = phi_608_;
            phi_614_ = vec4<f32>(_e558.x, _e558.y, _e558.z, _e556.w);
            break;
        }
    }
    let _e565 = phi_614_;
    let _e568 = (_e565.xyz * _e565.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e568.x, _e568.y, _e568.z, _e565.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
