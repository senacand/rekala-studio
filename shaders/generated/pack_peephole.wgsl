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
@group(0) @binding(7) 
var _StudioMoments: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_410_: vec2<f32>;
    var phi_758_: vec4<f32>;

    let _e178 = global;
    let _e182 = Controls._Size[1i];
    switch bitcast<i32>(0u) {
        default: {
            let _e191 = vec4<f32>(_e178.x, (_e182 - _e178.y), _e178.z, _e178.w).xy;
            let _e192 = Controls._Size;
            let _e193 = _e192.xy;
            let _e194 = (_e191 / _e193);
            let _e199 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e194.x, (1f - _e194.y)), 0f);
            let _e204 = (_e199.xyz / vec3(max(0.000001f, _e199.w)));
            let _e208 = vec4<f32>(_e204.x, _e204.y, _e204.z, _e199.w);
            let _e211 = Controls._A[0i];
            if (_e211 <= 0f) {
                phi_758_ = _e208;
                break;
            }
            let _e213 = vec2<i32>(_e193);
            let _e219 = vec2<f32>((f32(_e213.x) / f32(_e213.y)), 1f);
            let _e222 = (((_e194 - vec2<f32>(0.5f, 0.5f)) * 2f) * _e219);
            let _e225 = Controls._D[2i];
            let _e228 = Controls.Clock[0i];
            let _e231 = Controls._D[1i];
            let _e233 = (_e225 + (_e228 * _e231));
            let _e235 = floor((_e233 * 24f));
            let _e242 = fract(((_e191 + vec2<f32>((_e235 * 7.17f), (_e235 * 2.139f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e247 = (_e242 + vec3(dot(_e242, (_e242.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e257 = Controls._D[0i];
            let _e267 = fract((vec2<f32>(floor((_e222.y * 124f)), floor((_e233 * 21f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e272 = (_e267 + vec3(dot(_e267, (_e267.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e278 = fract(((_e272.x + _e272.y) * _e272.z));
            let _e281 = Controls._C[3i];
            let _e282 = (_e278 - 0.5f);
            let _e296 = Controls._C[2i];
            let _e300 = Controls._B[0i];
            let _e303 = Controls._B[1i];
            let _e315 = Controls._C[0i];
            let _e317 = ((_e222 - vec2<f32>(_e300, _e303)) - (vec2<f32>((0.008f * sin((_e233 * 2.13f))), (0.012f * cos((_e233 * 1.8f)))) * _e315));
            let _e324 = (_e317.x + ((((_e281 * _e282) * 0.045f) * step(0.37f, abs(_e282))) + (((sin(((13f * _e222.y) - (11f * _e233))) + sin(((26f * _e222.y) + (18f * _e233)))) * 0.0014f) * _e296)));
            let _e327 = vec2<f32>(_e324, _e317.y);
            let _e332 = length((_e327 * vec2<f32>((1f - (0.06f * _e315)), 1f)));
            let _e334 = atan2(_e317.y, _e324);
            let _e337 = Controls._A[1i];
            let _e338 = (_e332 - _e337);
            let _e339 = (_e327 / _e219);
            let _e342 = Controls._A[2i];
            let _e356 = Controls._C[1i];
            let _e360 = (_e339 * 0.5f);
            let _e365 = Controls._B[2i];
            let _e368 = Controls._B[3i];
            let _e369 = vec2<f32>(_e365, _e368);
            switch bitcast<i32>(0u) {
                default: {
                    let _e373 = Controls._D[3i];
                    if (_e373 <= 0f) {
                        phi_410_ = _e369;
                        break;
                    }
                    let _e375 = textureLoad(_StudioMoments, vec2<i32>(0i, 0i), 0i);
                    let _e378 = Controls._Grade4_[0i];
                    let _e381 = Controls._Grade4_[1i];
                    let _e386 = Controls._Grade4_[2i];
                    phi_410_ = mix(_e369, (vec2<f32>(_e378, _e381) + (_e375.xy * (_e386 / max(0.000001f, _e375.z)))), vec2(((smoothstep(0.00048f, 0.003f, _e375.z) * (1f - smoothstep(0.44f, 0.59f, _e375.z))) * _e373)));
                    break;
                }
            }
            let _e400 = phi_410_;
            let _e403 = ((vec2<f32>(0.5f, 0.5f) + (_e360 * (((0.609f + (_e342 * min(2.05f, (_e332 * _e332)))) + ((0.015f * _e296) * sin(((24f * _e332) - (3f * _e233))))) * (1f - (0.015f * _e356))))) + ((_e400 * 0.5f) / _e219));
            let _e404 = smoothstep(0.6f, 1.51f, _e332);
            let _e408 = Controls._A[3i];
            let _e419 = max(0f, (clamp((((_e404 * 2.3f) + (_e408 * 3.1f)) + (2.5f * smoothstep(-0.13f, 0.02f, _e338))), 0f, 4.6f) + min(0f, log2((_e182 * 0.00046296295f)))));
            let _e427 = (_e339 * ((0.00026f + ((0.00044f + (0.0023f * _e404)) + (0.0021f * _e296))) + (0.006f * _e281)));
            let _e432 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e403.x, (1f - _e403.y)), _e419);
            let _e440 = vec4<f32>(f32(), (_e432.xyz / vec3(max(0.000001f, _e432.w))).y, f32(), _e432.w).xyz;
            let _e441 = (_e403 + _e427);
            let _e446 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e441.x, (1f - _e441.y)), _e419);
            let _e456 = vec3<f32>((_e446.xyz / vec3(max(0.000001f, _e446.w))).x, _e440.y, _e440.z);
            let _e457 = (_e403 - _e427);
            let _e462 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e457.x, (1f - _e457.y)), _e419);
            let _e473 = (_e338 + 0.035f);
            let _e487 = (vec2<f32>(0.5f, 0.5f) + (_e360 * (0.82f - (0.16f * _e338))));
            let _e492 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e487.x, (1f - _e487.y)), 4.7f);
            let _e497 = (_e492.xyz / vec3(max(0.000001f, _e492.w)));
            let _e510 = (0.5f + (0.5f * sin(((_e334 * 3.1f) + (0.4f * sin((_e233 * 1.2f)))))));
            let _e518 = (_e338 - 0.17f);
            let _e527 = (_e338 - 0.313f);
            let _e542 = pow(max(dot(normalize((_e327 + vec2<f32>(0.0001f, 0.0001f))), vec2<f32>(0.683f, 0.73f)), 0f), 12f);
            let _e572 = (_e338 + 0.078f);
            let _e580 = (_e338 + 0.11f);
            let _e587 = (_e327 * 17f);
            let _e588 = floor(_e587);
            let _e591 = fract((_e588.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e596 = (_e591 + vec3(dot(_e591, (_e591.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e608 = fract(((_e588 + vec2<f32>(9f, 9f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e613 = (_e608 + vec3(dot(_e608, (_e608.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e623 = fract(((_e588 - vec2<f32>(18f, 18f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e628 = (_e623 + vec3(dot(_e623, (_e623.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e647 = fract(((_e588 + vec2<f32>(3f, 3f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e652 = (_e647 + vec3(dot(_e647, (_e647.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e660 = (length(((fract(_e587) - vec2<f32>(0.26f, 0.26f)) - (vec2<f32>(fract(((_e613.x + _e613.y) * _e613.z)), fract(((_e628.x + _e628.y) * _e628.z))) * 0.48f))) * mix(4f, 21f, fract(((_e652.x + _e652.y) * _e652.z))));
            let _e672 = (_e403 + vec2<f32>((0.018f * _e296), 0.004f));
            let _e677 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e672.x, (1f - _e672.y)), 1f);
            let _e682 = (_e677.xyz / vec3(max(0.000001f, _e677.w)));
            let _e712 = (_e222.y - ((fract((_e233 * 0.56f)) - 0.5f) * 2f));
            let _e732 = (((((((((((mix((vec3<f32>(_e456.x, _e456.y, (_e462.xyz / vec3(max(0.000001f, _e462.w))).z) * (1f - ((0.47f + (0.112f * _e296)) * smoothstep((_e337 * 0.56f), (_e337 + 0.08f), _e332)))), mix(((((vec3<f32>(0.042f, 0.06f, 0.105f) * (0.81f + (0.12f * sin(((_e334 * 4f) + (_e233 * 0.2f)))))) + ((vec4<f32>(_e497.x, _e497.y, _e497.z, _e492.w).xyz * exp((abs((_e338 - 0.09f)) * -16f))) * 0.081f)) + ((vec3<f32>(0.031f, 0.042f, 0.076f) * exp((-225f * (_e518 * _e518)))) * (0.6f + (0.52f * _e510)))) + ((vec3<f32>(0.052f, 0.065f, 0.098f) * exp((-361f * (_e527 * _e527)))) * _e510)), vec3<f32>(0.013f, 0.014f, 0.031f), vec3((0.64f * smoothstep(0.05f, 0.55f, _e338)))), vec3(smoothstep(-0.027f, 0.027f, _e338))) + ((vec3<f32>(0.36f, 0.58f, 0.8f) * exp((-324f * (_e473 * _e473)))) * ((0.041f + ((0.21f * _e510) * _e510)) + (0.12f * _e542)))) + (((vec3<f32>(0.42f, 0.61f, 0.87f) * exp((abs((_e338 - 0.118f)) * -165f))) * (0.1f + (0.41f * _e542))) * _e510)) + (((vec3<f32>(0.61f, 0.51f, 0.44f) * exp((-1296f * (_e572 * _e572)))) * _e542) * 0.33f)) + ((vec3<f32>(0.01984f, 0.028800001f, 0.0384f) * exp((-49f * (_e580 * _e580)))) * _e510)) + (((vec3<f32>(0.72f, 0.86f, 0.99f) * (0.064f + (0.07f * _e404))) * smoothstep(0.83f, 1f, fract(((_e596.x + _e596.y) * _e596.z)))) * exp((-(_e660) * _e660)))) + (((vec3<f32>(0.93f, 0.22f, 0.64f) * ((0.055f * _e296) + (0.13f * _e281))) * vec4<f32>(_e682.x, _e682.y, _e682.z, _e677.w).xyz) * step(_e332, _e337))) * (1f + ((smoothstep(650f, 1400f, _e182) * (0.012f + (0.064f * _e296))) * sin((((_e222.y * 251f) + (_e233 * 1.3f)) * 6.28f))))) + vec3(((0.029f * _e296) * _e278))) + (((vec3<f32>(0.15f, 0.36f, 0.5f) * _e296) * exp((-1296f * (_e712 * _e712)))) * (0.3f + (0.7f * _e278)))) * (1f - (0.145f * smoothstep(0.79f, 2.06f, length(_e222))))) + vec3(((0.78f * ((fract(((_e247.x + _e247.y) * _e247.z)) - 0.5f) * _e257)) * (0.031f + (0.038f * _e296)))));
            phi_758_ = mix(_e208, vec4<f32>(_e732.x, _e732.y, _e732.z, _e432.w), vec4(clamp(_e211, 0f, 1f)));
            break;
        }
    }
    let _e741 = phi_758_;
    let _e744 = (_e741.xyz * _e741.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e744.x, _e744.y, _e744.z, _e741.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
