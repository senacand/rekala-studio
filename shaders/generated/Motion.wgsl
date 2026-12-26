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
    var phi_155_: f32;
    var phi_158_: f32;
    var phi_160_: vec3<f32>;
    var phi_162_: i32;
    var local: f32;
    var local_1: f32;
    var local_2: f32;
    var local_3: vec3<f32>;
    var local_4: f32;
    var local_5: f32;
    var phi_243_: f32;
    var phi_246_: vec3<f32>;
    var phi_248_: i32;
    var local_6: vec3<f32>;
    var local_7: f32;
    var phi_530_: vec4<f32>;
    var phi_531_: vec4<f32>;
    var phi_532_: vec4<f32>;

    let _e62 = global;
    let _e66 = Controls._Size[1i];
    let _e75 = Controls._Size;
    let _e76 = _e75.xy;
    let _e77 = (vec4<f32>(_e62.x, (_e66 - _e62.y), _e62.z, _e62.w).xy / _e76);
    let _e82 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e77.x, (1f - _e77.y)), 0f);
    let _e87 = (_e82.xyz / vec3(max(0.000001f, _e82.w)));
    let _e91 = vec4<f32>(_e87.x, _e87.y, _e87.z, _e82.w);
    let _e93 = Controls._A;
    let _e95 = Controls._B;
    let _e98 = Controls.Clock[2i];
    let _e99 = i32(_e98);
    let _e100 = (_e99 == 16i);
    if (_e100 || (_e99 == 17i)) {
        let _e103 = vec2(_e100);
        let _e111 = radians(_e93.z);
        let _e120 = select((((vec2<f32>(cos(_e111), -(sin(_e111))) * _e93.y) / _e76) * (_e66 * 0.0009259259f)), ((vec2<f32>(_e93.z, (1f - _e93.w)) - _e77) * _e93.y), _e103);
        phi_155_ = 0f;
        phi_158_ = 0f;
        phi_160_ = vec3<f32>(0f, 0f, 0f);
        phi_162_ = 0i;
        loop {
            let _e127 = phi_155_;
            let _e129 = phi_158_;
            let _e131 = phi_160_;
            let _e133 = phi_162_;
            local = _e129;
            local_1 = _e129;
            local_2 = _e129;
            local_3 = _e131;
            local_4 = _e127;
            local_5 = _e129;
            if (_e133 < 37i) {
                continue;
            } else {
                break;
            }
            continuing {
                let _e136 = (f32(_e133) + 0.5f);
                let _e137 = (_e136 * 0.027027028f);
                let _e141 = (0.3f + ((_e136 * 0.075675674f) * (1f - _e137)));
                let _e143 = (select((_e77 + ((_e120 * (_e93.w - 1f)) * 0.5f)), _e77, _e103) + (_e120 * _e137));
                let _e148 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e143.x, (1f - _e143.y)), 0f);
                let _e153 = (_e148.xyz / vec3(max(0.000001f, _e148.w)));
                phi_155_ = (_e127 + (_e148.w * _e141));
                phi_158_ = (_e129 + _e141);
                phi_160_ = (_e131 + ((vec4<f32>(_e153.x, _e153.y, _e153.z, _e148.w).xyz * _e148.w) * _e141));
                phi_162_ = (_e133 + 1i);
            }
        }
        let _e169 = local;
        let _e171 = local_1;
        let _e173 = local_2;
        let _e176 = local_3;
        let _e180 = mix((_e91.xyz * _e82.w), (_e176 / vec3<f32>(_e169, _e171, _e173)), vec3(_e93.x));
        let _e185 = vec4<f32>(_e180.x, _e180.y, _e180.z, _e91.w);
        let _e187 = local_4;
        let _e189 = local_5;
        let _e191 = mix(_e82.w, (_e187 / _e189), _e93.x);
        let _e196 = vec4<f32>(_e185.x, _e185.y, _e185.z, _e191);
        let _e200 = (_e196.xyz / vec3(max(_e191, 0.00001f)));
        phi_532_ = vec4<f32>(_e200.x, _e200.y, _e200.z, _e196.w);
    } else {
        let _e207 = (_e99 == 19i);
        if ((_e99 == 18i) || _e207) {
            let _e217 = radians(_e93.z);
            let _e228 = select(_e93.w, _e95.x, _e207);
            phi_243_ = 0f;
            phi_246_ = vec3<f32>(0f, 0f, 0f);
            phi_248_ = 0i;
            loop {
                let _e234 = phi_243_;
                let _e236 = phi_246_;
                let _e238 = phi_248_;
                local_6 = _e236;
                local_7 = _e234;
                if (_e238 < 52i) {
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e241 = (f32(_e238) + 0.5f);
                    let _e245 = select(((_e241 * 0.03846154f) - 1f), (_e241 * 0.01923077f), _e207);
                    let _e251 = select(exp((-2.8f * abs(_e245))), (1f - (_e241 * 0.016538462f)), _e207);
                    let _e253 = (_e77 + (select((((vec2<f32>(cos(_e217), -(sin(_e217))) * _e93.y) / _e76) * (_e66 * 0.0009259259f)), ((vec2<f32>(_e93.z, (1f - _e93.w)) - _e77) * _e93.y), vec2(_e207)) * _e245));
                    let _e258 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e253.x, (1f - _e253.y)), 0f);
                    let _e263 = (_e258.xyz / vec3(max(0.000001f, _e258.w)));
                    let _e268 = vec4<f32>(_e263.x, _e263.y, _e263.z, _e258.w).xyz;
                    phi_243_ = (_e234 + _e251);
                    phi_246_ = (_e236 + ((_e268 * _e251) * select(smoothstep((_e228 - 0.09f), (_e228 + 0.07f), dot(_e268, vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f, any((abs((_e253 - vec2<f32>(0.5f, 0.5f))) > vec2<f32>(0.5f, 0.5f))))));
                    phi_248_ = (_e238 + 1i);
                }
            }
            let _e287 = local_6;
            let _e292 = local_7;
            let _e297 = (vec3<f32>(1f, 1f, 1f) - ((vec3<f32>(1f, 1f, 1f) - _e91.xyz) * exp(((-(select(_e95.xyz, _e95.yzw, vec3(_e207))) * _e287) * ((_e93.x * 2.1f) / _e292)))));
            phi_531_ = vec4<f32>(_e297.x, _e297.y, _e297.z, _e91.w);
        } else {
            if (_e99 == 20i) {
                let _e312 = (((_e77 - vec2<f32>(_e93.z, (1f - _e93.w))) * _e76) / vec2(_e75.y));
                let _e313 = length(_e312);
                let _e318 = ((_e313 - _e93.y) / max(0.001f, _e95.x));
                let _e337 = (_e77 + ((((_e312 / vec2(max(0.0001f, _e313))) * ((sin(((_e318 * _e95.z) * 6.283185f)) * exp(((-(_e318) * _e318) * 1.8f))) * _e95.y)) / _e76) * (_e66 * 0.0009259259f)));
                let _e342 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e337.x, (1f - _e337.y)), 0f);
                let _e347 = (_e342.xyz / vec3(max(0.000001f, _e342.w)));
                phi_530_ = mix(_e91, vec4<f32>(_e347.x, _e347.y, _e347.z, _e342.w), vec4(_e93.x));
            } else {
                let _e359 = max(1.5f, ((_e93.y * _e75.y) * 0.0009259259f));
                let _e361 = radians(_e93.z);
                let _e362 = cos(_e361);
                let _e363 = sin(_e361);
                let _e365 = vec2<f32>(_e362, -(_e363));
                let _e366 = vec2<f32>(_e363, _e362);
                let _e368 = ((_e77 - vec2<f32>(0.5f, 0.5f)) * _e76);
                let _e374 = ((vec2<f32>(dot(_e368, _e365), dot(_e368, _e366)) / vec2(_e359)) + vec2<f32>(0.5f, 0.5f));
                let _e375 = floor(_e374);
                let _e383 = (vec2<f32>(0.5f, 0.5f) + ((((_e365 * _e375.x) + (_e366 * _e375.y)) * _e359) / _e76));
                let _e386 = (vec2((_e359 * 0.22f)) / _e76);
                let _e387 = (_e386 * vec2<f32>(1f, -1f));
                let _e388 = (_e383 + _e386);
                let _e393 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e388.x, (1f - _e388.y)), 0f);
                let _e398 = (_e393.xyz / vec3(max(0.000001f, _e393.w)));
                let _e404 = (_e383 - _e386);
                let _e409 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e404.x, (1f - _e404.y)), 0f);
                let _e414 = (_e409.xyz / vec3(max(0.000001f, _e409.w)));
                let _e421 = (_e383 + _e387);
                let _e426 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e421.x, (1f - _e421.y)), 0f);
                let _e431 = (_e426.xyz / vec3(max(0.000001f, _e426.w)));
                let _e438 = (_e383 - _e387);
                let _e443 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e438.x, (1f - _e438.y)), 0f);
                let _e448 = (_e443.xyz / vec3(max(0.000001f, _e443.w)));
                let _e461 = clamp((((dot(((((vec4<f32>(_e398.x, _e398.y, _e398.z, _e393.w).xyz + vec4<f32>(_e414.x, _e414.y, _e414.z, _e409.w).xyz) + vec4<f32>(_e431.x, _e431.y, _e431.z, _e426.w).xyz) + vec4<f32>(_e448.x, _e448.y, _e448.z, _e443.w).xyz) * 0.25f), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) - 0.5f) * _e95.x) + 0.5f), 0f, 1f);
                let _e465 = ((0.46f / _e359) + (0.19f * _e95.y));
                let _e478 = mix(mix(sqrt((max(0f, (1f - _e461)) * 0.31831f)), (0.71f - sqrt((_e461 * 0.25f))), (1f - smoothstep(0f, 0.28f, _e461))), -(_e465), smoothstep(0.93f, 1f, _e461));
                let _e488 = Controls._C[0i];
                let _e493 = mix(vec3<f32>(1f, 0.986f, 0.964f), vec3<f32>(_e95.z, _e95.w, _e488), vec3((1f - smoothstep((_e478 - _e465), (_e478 + _e465), length((fract(_e374) - vec2<f32>(0.5f, 0.5f)))))));
                let _e494 = _e91.xyz;
                let _e507 = mix(_e494, mix(_e493, clamp((_e494 + vec3(((dot(_e493, vec3<f32>(0.3333f, 0.3333f, 0.3333f)) - dot(_e494, vec3<f32>(0.2126f, 0.7152f, 0.0722f))) * 0.76f))), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(_e93.w)), vec3(_e93.x));
                phi_530_ = vec4<f32>(_e507.x, _e507.y, _e507.z, _e91.w);
            }
            let _e514 = phi_530_;
            phi_531_ = _e514;
        }
        let _e516 = phi_531_;
        phi_532_ = _e516;
    }
    let _e518 = phi_532_;
    let _e521 = (_e518.xyz * _e518.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e521.x, _e521.y, _e521.z, _e518.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
