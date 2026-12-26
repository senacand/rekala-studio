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
    var phi_186_: f32;
    var phi_189_: i32;
    var local: f32;
    var phi_240_: f32;
    var phi_243_: f32;
    var phi_245_: i32;
    var local_1: f32;
    var local_2: f32;
    var local_3: f32;
    var phi_324_: vec2<f32>;
    var phi_327_: f32;
    var phi_329_: f32;
    var phi_331_: i32;
    var local_4: f32;
    var phi_502_: vec4<f32>;
    var phi_503_: f32;
    var phi_504_: f32;
    var phi_515_: vec4<f32>;
    var phi_516_: f32;
    var phi_517_: f32;
    var phi_553_: vec4<f32>;
    var phi_554_: f32;
    var phi_555_: f32;
    var phi_625_: f32;
    var phi_628_: f32;
    var phi_636_: vec2<f32>;
    var phi_649_: f32;
    var phi_660_: vec4<f32>;
    var phi_661_: f32;
    var phi_662_: f32;
    var phi_670_: vec4<f32>;
    var local_5: vec4<f32>;
    var local_6: f32;

    let _e90 = global;
    let _e94 = Controls._Size[1i];
    let _e103 = Controls._Size;
    let _e104 = _e103.xy;
    let _e105 = (vec4<f32>(_e90.x, (_e94 - _e90.y), _e90.z, _e90.w).xy / _e104);
    switch bitcast<i32>(0u) {
        default: {
            let _e111 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e105.x, (1f - _e105.y)), 0f);
            let _e116 = (_e111.xyz / vec3(max(0.000001f, _e111.w)));
            let _e120 = vec4<f32>(_e116.x, _e116.y, _e116.z, _e111.w);
            let _e122 = Controls._A;
            let _e124 = Controls._B;
            let _e127 = Controls.Clock[2i];
            let _e128 = i32(_e127);
            if (_e128 <= 85i) {
                let _e561 = Controls._Size[2i];
                let _e562 = vec2<f32>(_e561, 1f);
                let _e563 = ((_e105 - vec2<f32>(_e122.z, (1f - _e122.w))) * _e562);
                let _e565 = radians(_e124.y);
                let _e566 = sin(_e565);
                let _e567 = cos(_e565);
                let _e582 = (((vec2<f32>(((_e563.x * _e567) - (_e563.y * _e566)), ((_e563.y * _e567) + (_e563.x * _e566))) / _e562) * 2f) / vec2<f32>(_e122.y, _e124.x));
                let _e585 = Controls._C[0i];
                let _e587 = (length(_e582) - 1f);
                let _e589 = (_e128 == 85i);
                if ((_e128 == 82i) || _e589) {
                    phi_636_ = _e582;
                    if _e589 {
                        phi_636_ = vec2<f32>((_e582.x + _e582.y), (_e582.y - _e582.x));
                    }
                    let _e631 = phi_636_;
                    let _e635 = ((abs(_e631) - vec2<f32>(1f, 1f)) + vec2(_e585));
                    phi_649_ = ((length(max(vec2<f32>(0f, 0f), _e635)) + min(0f, max(_e635.x, _e635.y))) - _e585);
                } else {
                    if (_e128 == 83i) {
                        phi_628_ = (_e587 + (0.01f * _e585));
                    } else {
                        phi_625_ = _e587;
                        if (_e128 == 84i) {
                            let _e597 = vec2<f32>(abs(_e582.x), _e582.y);
                            let _e601 = (0.302481f + asin((0.56f / length(vec2<f32>(0.44f, 1.41f)))));
                            let _e605 = vec2<f32>(cos(_e601), -(sin(_e601)));
                            phi_625_ = (select(dot((_e597 + vec2<f32>(0f, 0.98f)), _e605), (length((_e597 - vec2<f32>(0.44f, 0.43f))) - 0.56f), (_e582.y >= (vec2<f32>(0.44f, 0.43f) + (_e605 * 0.56f)).y)) + (_e585 * 0.065f));
                        }
                        let _e620 = phi_625_;
                        phi_628_ = _e620;
                    }
                    let _e624 = phi_628_;
                    phi_649_ = _e624;
                }
                let _e645 = phi_649_;
                let _e646 = fwidth(_e645);
                let _e648 = max(0.001f, (_e646 * 0.5f));
                phi_660_ = _e120;
                phi_661_ = _e124.w;
                phi_662_ = (1f - smoothstep((-(_e648) - _e124.z), (_e648 + _e124.z), _e645));
            } else {
                if (_e128 == 86i) {
                    let _e509 = _e124.xyz;
                    let _e512 = (_e509 - vec3(dot(_e509, vec3<f32>(0.2126f, 0.7152f, 0.0722f))));
                    let _e513 = _e120.xyz;
                    let _e516 = (_e513 - vec3(dot(_e513, vec3<f32>(0.2126f, 0.7152f, 0.0722f))));
                    let _e518 = length((_e516 - _e512));
                    let _e541 = clamp((_e513 - ((((_e512 * clamp((dot(_e516, _e512) / max(0.001f, dot(_e512, _e512))), 0f, 1f)) * _e122.w) * (1f - smoothstep(_e122.y, ((_e122.y + 0.13f) + (2f * _e122.z)), _e518))) * _e122.x)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f));
                    phi_553_ = vec4<f32>(_e541.x, _e541.y, _e541.z, _e120.w);
                    phi_554_ = _e124.w;
                    phi_555_ = smoothstep(_e122.y, ((_e122.y + 0.0001f) + _e122.z), _e518);
                } else {
                    if (_e128 == 87i) {
                        let _e495 = (_e122.z * 0.5f);
                        phi_515_ = _e120;
                        phi_516_ = _e122.w;
                        phi_517_ = smoothstep((_e122.y - _e495), ((_e122.y + _e495) + 0.0001f), dot(_e120.xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
                    } else {
                        if (_e128 == 88i) {
                            let _e456 = radians(_e122.z);
                            let _e460 = vec2<f32>(cos(_e456), -(sin(_e456)));
                            let _e464 = Controls._Size[2i];
                            let _e465 = vec2<f32>(_e464, 1f);
                            let _e479 = (_e122.w * 0.4f);
                            phi_502_ = _e120;
                            phi_503_ = _e124.x;
                            phi_504_ = (1f - smoothstep(((_e122.y - _e479) - 0.0001f), ((_e122.y + _e479) + 0.0001f), ((((dot(((_e105 - vec2<f32>(0.5f, 0.5f)) * _e465), _e460) / dot(abs(_e460), _e465)) + 0.5f) * (1f - (_e122.w * 0.82f))) + (0.41f * _e122.w))));
                        } else {
                            if (_e128 == 89i) {
                                let _e267 = Controls.Clock[0i];
                                let _e270 = ((_e124.y * _e267) + _e124.z);
                                let _e273 = Controls._Size[2i];
                                phi_324_ = ((((_e105 * vec2<f32>(_e273, 1f)) * 6f) / vec2(_e122.z)) + vec2((_e270 * 0.23f)));
                                phi_327_ = 0.516f;
                                phi_329_ = 0f;
                                phi_331_ = 0i;
                                loop {
                                    let _e284 = phi_324_;
                                    let _e286 = phi_327_;
                                    let _e288 = phi_329_;
                                    let _e290 = phi_331_;
                                    local_4 = _e288;
                                    if (_e290 < 5i) {
                                        continue;
                                    } else {
                                        break;
                                    }
                                    continuing {
                                        let _e293 = vec2<i32>(floor(_e284));
                                        let _e294 = fract(_e284);
                                        let _e298 = ((_e294 * _e294) * (vec2<f32>(3f, 3f) - (_e294 * 2f)));
                                        let _e308 = Controls._C[3i];
                                        let _e310 = (u32(_e308) * 2246822507u);
                                        let _e311 = (((bitcast<u32>(_e293.x) * 1367130551u) ^ (bitcast<u32>(_e293.y) * 2654435769u)) ^ _e310);
                                        let _e315 = ((_e311 ^ (_e311 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e319 = ((_e315 ^ (_e315 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e327 = (_e293 + vec2<i32>(1i, 0i));
                                        let _e335 = (((bitcast<u32>(_e327.x) * 1367130551u) ^ (bitcast<u32>(_e327.y) * 2654435769u)) ^ _e310);
                                        let _e339 = ((_e335 ^ (_e335 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e343 = ((_e339 ^ (_e339 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e353 = (_e293 + vec2<i32>(0i, 1i));
                                        let _e361 = (((bitcast<u32>(_e353.x) * 1367130551u) ^ (bitcast<u32>(_e353.y) * 2654435769u)) ^ _e310);
                                        let _e365 = ((_e361 ^ (_e361 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e369 = ((_e365 ^ (_e365 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e377 = (_e293 + vec2<i32>(1i, 1i));
                                        let _e385 = (((bitcast<u32>(_e377.x) * 1367130551u) ^ (bitcast<u32>(_e377.y) * 2654435769u)) ^ _e310);
                                        let _e389 = ((_e385 ^ (_e385 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e393 = ((_e389 ^ (_e389 >> bitcast<u32>(15u))) * 2221713035u);
                                        phi_324_ = (vec2<f32>(((1.66f * _e284.x) - (1.2f * _e284.y)), ((1.2f * _e284.x) + (1.66f * _e284.y))) + vec2<f32>((3.7f + (_e270 * 0.11f)), (-7.3f - (_e270 * 0.15f))));
                                        phi_327_ = (_e286 * 0.5f);
                                        phi_329_ = (_e288 + (_e286 * mix(mix((f32(((_e319 ^ (_e319 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e343 ^ (_e343 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e298.x), mix((f32(((_e369 ^ (_e369 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e393 ^ (_e393 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e298.x), _e298.y)));
                                        phi_331_ = (_e290 + 1i);
                                    }
                                }
                                let _e424 = local_4;
                                let _e433 = (0.5f * _e122.w);
                                let _e435 = ((((_e122.y * (1.02f + _e122.w)) - 0.01f) - _e433) - clamp(((1.72f * _e424) - 0.34f), 0f, 1f));
                                let _e449 = mix(_e120.xyz, vec3<f32>(1f, 0.59f, 0.12f), vec3((_e122.x * (1f - smoothstep(0f, (_e124.x + 0.0001f), abs(_e435))))));
                                local_5 = vec4<f32>(_e449.x, _e449.y, _e449.z, _e120.w);
                                local_6 = smoothstep(((_e122.w * -0.5f) - 0.001f), (_e433 + 0.001f), _e435);
                            } else {
                                if (_e128 == 90i) {
                                    phi_240_ = 0f;
                                    phi_243_ = 1f;
                                    phi_245_ = 0i;
                                    loop {
                                        let _e195 = phi_240_;
                                        let _e197 = phi_243_;
                                        let _e199 = phi_245_;
                                        local_1 = _e197;
                                        local_2 = _e195;
                                        local_3 = _e195;
                                        if (_e199 < 32i) {
                                            continue;
                                        } else {
                                            break;
                                        }
                                        continuing {
                                            let _e201 = f32(_e199);
                                            let _e202 = (_e201 * 2.399963f);
                                            let _e215 = (_e105 + ((((vec2<f32>(cos(_e202), sin(_e202)) * _e122.y) * sqrt(((_e201 + 1f) * 0.03125f))) / _e104) * (_e94 * 0.0009259259f)));
                                            let _e220 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e215.x, (1f - _e215.y)), 0f);
                                            phi_240_ = max(_e195, _e220.w);
                                            phi_243_ = min(_e197, _e220.w);
                                            phi_245_ = (_e199 + 1i);
                                        }
                                    }
                                    let _e226 = _e124.xyz;
                                    let _e228 = local_1;
                                    let _e237 = local_2;
                                    let _e241 = local_3;
                                    let _e246 = (clamp((_e122.x * mix(_e241, smoothstep(0.14f, 1f, _e237), _e122.z)), 0f, 1f) * (1f - _e111.w));
                                    let _e250 = ((mix(_e120.xyz, _e226, vec3((((1f - _e228) * _e122.w) * _e122.x))).xyz * _e111.w) + (_e226 * _e246));
                                    let _e251 = (_e246 + _e111.w);
                                    let _e259 = (vec4<f32>(_e250.x, _e250.y, _e250.z, _e251).xyz / vec3(max(_e251, 0.000001f)));
                                    phi_670_ = vec4<f32>(_e259.x, _e259.y, _e259.z, _e251);
                                    break;
                                } else {
                                    let _e139 = (_e94 * 0.0009259259f);
                                    phi_186_ = 0f;
                                    phi_189_ = 0i;
                                    loop {
                                        let _e143 = phi_186_;
                                        let _e145 = phi_189_;
                                        local = _e143;
                                        if (_e145 < 36i) {
                                            continue;
                                        } else {
                                            break;
                                        }
                                        continuing {
                                            let _e147 = f32(_e145);
                                            let _e148 = (_e147 * 2.399963f);
                                            let _e159 = ((_e105 - ((vec2<f32>(_e122.z, _e122.w) / _e104) * _e139)) + ((((vec2<f32>(cos(_e148), sin(_e148)) * _e122.y) * sqrt((_e147 * 0.027777778f))) / _e104) * _e139));
                                            let _e164 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e159.x, (1f - _e159.y)), 0f);
                                            phi_186_ = (_e143 + _e164.w);
                                            phi_189_ = (_e145 + 1i);
                                        }
                                    }
                                    let _e170 = local;
                                    let _e176 = (clamp(((_e170 * 0.027777778f) * _e122.x), 0f, 1f) * (1f - _e111.w));
                                    let _e180 = ((_e120.xyz * _e111.w) + (_e124.xyz * _e176));
                                    let _e181 = (_e176 + _e111.w);
                                    let _e189 = (vec4<f32>(_e180.x, _e180.y, _e180.z, _e181).xyz / vec3(max(_e181, 0.000001f)));
                                    phi_670_ = vec4<f32>(_e189.x, _e189.y, _e189.z, _e181);
                                    break;
                                }
                            }
                            let _e698 = local_5;
                            phi_502_ = _e698;
                            phi_503_ = 0f;
                            let _e702 = local_6;
                            phi_504_ = _e702;
                        }
                        let _e488 = phi_502_;
                        let _e490 = phi_503_;
                        let _e492 = phi_504_;
                        phi_515_ = _e488;
                        phi_516_ = _e490;
                        phi_517_ = _e492;
                    }
                    let _e504 = phi_515_;
                    let _e506 = phi_516_;
                    let _e508 = phi_517_;
                    phi_553_ = _e504;
                    phi_554_ = _e506;
                    phi_555_ = _e508;
                }
                let _e549 = phi_553_;
                let _e551 = phi_554_;
                let _e553 = phi_555_;
                phi_660_ = _e549;
                phi_661_ = _e551;
                phi_662_ = _e553;
            }
            let _e657 = phi_660_;
            let _e659 = phi_661_;
            let _e661 = phi_662_;
            phi_670_ = vec4<f32>(_e657.x, _e657.y, _e657.z, (_e657.w * mix(1f, mix(_e661, (1f - _e661), _e659), _e122.x)));
            break;
        }
    }
    let _e674 = phi_670_;
    let _e677 = (_e674.xyz * _e674.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e677.x, _e677.y, _e677.z, _e674.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
