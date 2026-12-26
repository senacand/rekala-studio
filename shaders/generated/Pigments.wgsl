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
    var phi_519_: vec3<f32>;
    var phi_520_: vec3<f32>;
    var phi_521_: vec3<f32>;
    var phi_522_: vec3<f32>;
    var phi_523_: vec3<f32>;
    var phi_524_: vec3<f32>;
    var phi_525_: vec3<f32>;
    var phi_526_: vec3<f32>;
    var phi_527_: vec3<f32>;

    let _e114 = global;
    let _e118 = Controls._Size[1i];
    let _e127 = Controls._Size;
    let _e129 = (vec4<f32>(_e114.x, (_e118 - _e114.y), _e114.z, _e114.w).xy / _e127.xy);
    let _e134 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e129.x, (1f - _e129.y)), 0f);
    let _e139 = (_e134.xyz / vec3(max(0.000001f, _e134.w)));
    let _e145 = Controls._A;
    let _e147 = Controls._B;
    let _e148 = vec4<f32>(_e139.x, _e139.y, _e139.z, _e134.w).xyz;
    let _e149 = dot(_e148, vec3<f32>(0.2126f, 0.7152f, 0.0722f));
    let _e152 = Controls.Clock[2i];
    let _e153 = i32(_e152);
    if (_e153 == 22i) {
        let _e161 = Controls._C[0i];
        let _e167 = (0.5f * _e145.z);
        phi_527_ = mix(vec3<f32>(_e145.w, _e147.x, _e147.y), vec3<f32>(_e147.z, _e147.w, _e161), vec3(smoothstep((_e145.y - _e167), (_e145.y + _e167), _e149)));
    } else {
        if (_e153 == 23i) {
            let _e175 = radians(_e145.y);
            let _e176 = cos(_e175);
            let _e186 = (((_e148 * _e176) + (cross(vec3<f32>(0.57735f, 0.57735f, 0.57735f), _e148) * sin(_e175))) + ((vec3<f32>(0.57735f, 0.57735f, 0.57735f) * dot(vec3<f32>(0.57735f, 0.57735f, 0.57735f), _e148)) * (1f - _e176)));
            phi_526_ = mix(vec3(_e149), (_e186 + vec3((_e149 - dot(_e186, vec3<f32>(0.2126f, 0.7152f, 0.0722f))))), vec3((1f + (_e145.z * (1f - (max(max(_e139.x, _e139.y), _e139.z) - min(min(_e139.x, _e139.y), _e139.z)))))));
        } else {
            if (_e153 == 24i) {
                phi_525_ = mix(_e148, vec3(_e149), vec3(smoothstep((_e145.z * (1f - _e145.w)), (_e145.z + 0.01f), (360f * abs((fract(((fract((atan2((1.73205f * (_e139.y - _e139.z)), ((((2f * _e139.x) - _e139.y) - _e139.z) + 0.00000001f)) * 0.15915494f)) - (_e145.y * 0.0027777778f)) + 0.5f)) - 0.5f))))));
            } else {
                if (_e153 == 25i) {
                    let _e234 = (0.5f * _e145.z);
                    phi_524_ = mix(_e148, (vec3<f32>(1f, 1f, 1f) - _e148), smoothstep(vec3((_e145.y - _e234)), vec3(((_e145.y + _e234) + 0.0001f)), _e148));
                } else {
                    if (_e153 == 26i) {
                        phi_523_ = mix(_e148, (vec3<f32>(1f, 1f, 1f) - _e148), _e145.yzw);
                    } else {
                        if (_e153 == 27i) {
                            let _e272 = mix(clamp((abs(((fract((vec3((_e145.z * 0.0027777778f)) + vec3<f32>(0f, 0.6666667f, 0.3333333f))) * 6f) - vec3<f32>(3f, 3f, 3f))) - vec3<f32>(1f, 1f, 1f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), clamp((abs(((fract((vec3((_e145.w * 0.0027777778f)) + vec3<f32>(0f, 0.6666667f, 0.3333333f))) * 6f) - vec3<f32>(3f, 3f, 3f))) - vec3<f32>(1f, 1f, 1f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(smoothstep((_e145.y - 0.33f), (_e145.y + 0.33f), _e149)));
                            phi_522_ = (_e148 + ((_e272 - vec3(dot(_e272, vec3<f32>(0.2126f, 0.7152f, 0.0722f)))) * sqrt(clamp((_e149 * (1f - _e149)), 0f, 1f))));
                        } else {
                            if (_e153 == 28i) {
                                let _e286 = mix(_e148, vec3(_e149), vec3(_e145.y));
                                phi_521_ = ((mix(((_e286 * 2f) * _e149), (vec3<f32>(1f, 1f, 1f) - (((vec3<f32>(1f, 1f, 1f) - _e286) * 2f) * (1f - _e149))), vec3(smoothstep(0.37f, 0.61f, _e149))) * (1f - _e145.z)) + vec3(_e145.z));
                            } else {
                                if (_e153 == 29i) {
                                    let _e305 = Controls._Size[2i];
                                    let _e312 = fract((floor(((_e129 * vec2<f32>(_e305, 1f)) * 1080f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e317 = (_e312 + vec3(dot(_e312, (_e312.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e325 = (_e129 * vec2<f32>(67f, 144f));
                                    let _e327 = vec2<i32>(floor(_e325));
                                    let _e328 = fract(_e325);
                                    let _e332 = ((_e328 * _e328) * (vec2<f32>(3f, 3f) - (_e328 * 2f)));
                                    let _e342 = Controls._C[3i];
                                    let _e344 = (u32(_e342) * 2246822507u);
                                    let _e345 = (((bitcast<u32>(_e327.x) * 1367130551u) ^ (bitcast<u32>(_e327.y) * 2654435769u)) ^ _e344);
                                    let _e349 = ((_e345 ^ (_e345 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e353 = ((_e349 ^ (_e349 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e361 = (_e327 + vec2<i32>(1i, 0i));
                                    let _e369 = (((bitcast<u32>(_e361.x) * 1367130551u) ^ (bitcast<u32>(_e361.y) * 2654435769u)) ^ _e344);
                                    let _e373 = ((_e369 ^ (_e369 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e377 = ((_e373 ^ (_e373 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e387 = (_e327 + vec2<i32>(0i, 1i));
                                    let _e395 = (((bitcast<u32>(_e387.x) * 1367130551u) ^ (bitcast<u32>(_e387.y) * 2654435769u)) ^ _e344);
                                    let _e399 = ((_e395 ^ (_e395 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e403 = ((_e399 ^ (_e399 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e411 = (_e327 + vec2<i32>(1i, 1i));
                                    let _e419 = (((bitcast<u32>(_e411.x) * 1367130551u) ^ (bitcast<u32>(_e411.y) * 2654435769u)) ^ _e344);
                                    let _e423 = ((_e419 ^ (_e419 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e427 = ((_e423 ^ (_e423 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e447 = pow(clamp((_e149 + ((0.5f * _e145.z) * (((0.7f * fract(((_e317.x + _e317.y) * _e317.z))) + (0.3f * mix(mix((f32(((_e353 ^ (_e353 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e377 ^ (_e377 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e332.x), mix((f32(((_e403 ^ (_e403 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e427 ^ (_e427 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e332.x), _e332.y))) - 0.5f))), 0f, 1f), _e145.y);
                                    phi_520_ = (mix(vec3<f32>(0.025f, 0.071f, 0.28f), vec3<f32>(0.99f, 0.976f, 0.91f), vec3(_e447)) + (((vec3<f32>(0f, 0.23f, 0.27f) * _e447) * (1f - _e447)) * 3f));
                                } else {
                                    if (_e153 == 30i) {
                                        let _e460 = clamp(((_e149 * _e145.y) + _e145.z), 0f, 1f);
                                        phi_519_ = mix(mix(mix(mix(vec3<f32>(0.015f, 0.006f, 0.1f), vec3<f32>(0.56f, 0.04f, 0.71f), vec3(smoothstep(0.05f, 0.35f, _e460))), vec3<f32>(1f, 0.26f, 0.04f), vec3(smoothstep(0.35f, 0.61f, _e460))), vec3<f32>(1f, 0.89f, 0.16f), vec3(smoothstep(0.62f, 0.86f, _e460))), vec3<f32>(1f, 1f, 1f), vec3(smoothstep(0.82f, 1f, _e460)));
                                    } else {
                                        let _e476 = mix(_e148, vec3(_e149), vec3(_e145.z));
                                        phi_519_ = (mix((vec3<f32>(0.86f, 0.9f, 1.12f) * _e145.y), vec3<f32>(1f, 0.99f, 0.98f), ((_e476 * 0.62f) + (smoothstep(vec3<f32>(-0.09f, -0.09f, -0.09f), vec3<f32>(1.07f, 1.07f, 1.07f), _e476) * 0.38f))) + (vec3<f32>(0.11f, 0.015f, -0.09f) * _e145.w));
                                    }
                                    let _e488 = phi_519_;
                                    phi_520_ = _e488;
                                }
                                let _e490 = phi_520_;
                                phi_521_ = _e490;
                            }
                            let _e492 = phi_521_;
                            phi_522_ = _e492;
                        }
                        let _e494 = phi_522_;
                        phi_523_ = _e494;
                    }
                    let _e496 = phi_523_;
                    phi_524_ = _e496;
                }
                let _e498 = phi_524_;
                phi_525_ = _e498;
            }
            let _e500 = phi_525_;
            phi_526_ = _e500;
        }
        let _e502 = phi_526_;
        phi_527_ = _e502;
    }
    let _e504 = phi_527_;
    let _e508 = Controls._A[0i];
    let _e511 = mix(_e148, clamp(_e504, vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e508, 0f, 1f)));
    let _e517 = (vec4<f32>(_e511.x, _e511.y, _e511.z, _e134.w).xyz * _e134.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e517.x, _e517.y, _e517.z, _e134.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
