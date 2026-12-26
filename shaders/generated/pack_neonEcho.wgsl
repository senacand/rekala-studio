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
@group(0) @binding(5) 
var _Subject: texture_2d<f32>;
@group(0) @binding(6) 
var _CameraSource: texture_2d<f32>;
@group(0) @binding(7) 
var _StudioMoments: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_321_: vec2<f32>;
    var phi_427_: vec3<f32>;
    var phi_430_: i32;
    var local: vec3<f32>;
    var phi_542_: f32;

    let _e189 = global;
    let _e193 = Controls._Size[1i];
    let _e201 = vec4<f32>(_e189.x, (_e193 - _e189.y), _e189.z, _e189.w).xy;
    let _e202 = Controls._Size;
    let _e204 = (_e201 / _e202.xy);
    let _e207 = Controls._Size[2i];
    let _e211 = (((_e204 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(_e207, 1f));
    let _e215 = vec2<f32>(_e204.x, (1f - _e204.y));
    let _e216 = textureSample(_Source, sampler_Source, _e215);
    let _e221 = (_e216.xyz / vec3(max(0.000001f, _e216.w)));
    let _e226 = vec4<f32>(_e221.x, _e221.y, _e221.z, _e216.w).xyz;
    let _e227 = textureSampleLevel(_Subject, sampler_Source, _e215, 0f);
    let _e229 = textureSampleLevel(_Source, sampler_Source, _e215, 0f);
    let _e234 = (_e229.xyz / vec3(max(0.000001f, _e229.w)));
    let _e243 = Controls._C[1i];
    let _e246 = Controls._C[2i];
    let _e249 = smoothstep((_e243 - _e246), (_e243 + _e246), dot(vec4<f32>(_e234.x, _e234.y, _e234.z, _e229.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e252 = Controls._C[0i];
    let _e261 = Controls._B[0i];
    let _e264 = Controls._B[1i];
    let _e265 = vec2<f32>(_e261, _e264);
    switch bitcast<i32>(0u) {
        default: {
            let _e269 = Controls._D[2i];
            if (_e269 <= 0f) {
                phi_321_ = _e265;
                break;
            }
            let _e271 = textureLoad(_StudioMoments, vec2<i32>(0i, 0i), 0i);
            let _e274 = Controls._D[3i];
            let _e277 = Controls._Grade4_[0i];
            let _e282 = Controls._Grade4_[1i];
            phi_321_ = mix(_e265, (vec2<f32>(_e274, _e277) + (_e271.xy * (_e282 / max(0.000001f, _e271.z)))), vec2(((smoothstep(0.00048f, 0.003f, _e271.z) * (1f - smoothstep(0.44f, 0.59f, _e271.z))) * _e269)));
            break;
        }
    }
    let _e296 = phi_321_;
    let _e299 = Controls._B[2i];
    let _e302 = Controls._A[0i];
    let _e305 = Controls.Clock[0i];
    let _e308 = Controls._C[3i];
    let _e312 = Controls._D[0i];
    let _e313 = ((_e305 * _e308) + _e312);
    let _e317 = Controls._A[2i];
    let _e325 = fract(((_e201 + vec2(floor((24f * _e313)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e330 = (_e325 + vec3(dot(_e325, (_e325.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e340 = Controls._A[1i];
    let _e342 = (_e340 * smoothstep(0.03f, 1.66f, _e302));
    let _e346 = Controls._A[3i];
    let _e347 = (smoothstep(0.13f, 0.54f, _e302) * _e346);
    let _e348 = (_e211 - _e296);
    let _e351 = Controls._B[3i];
    let _e354 = (_e348 / vec2((_e299 * _e351)));
    let _e355 = length(_e348);
    let _e363 = (((atan2(_e348.y, _e348.x) - (0.54f * _e302)) + (_e355 * 0.91f)) + ((0.65f * _e313) * _e317));
    let _e376 = (_e355 * ((1f + (0.029f * sin(((_e363 * 7f) + (_e302 * 1.76f))))) + (0.045f * sin(((_e363 * 4f) - (_e302 * 2.3f))))));
    let _e389 = (0.5f + (0.5f * sin((((19f * _e376) + (2.21f * _e302)) + (sin(((_e363 * 3f) + sin((_e302 * 1.8f)))) * 0.96f)))));
    let _e404 = ((_e376 - 0.8f) + (0.19f * _e302));
    phi_427_ = (mix(mix(vec3<f32>(0.075f, 0.024f, 0.216f), vec3<f32>(0.85f, 0.075f, 0.47f), vec3(((0.34f + (0.33f * _e389)) + (0.17f * cos((_e363 * 2f)))))), vec3<f32>(0.37f, 0.31f, 1f), vec3((smoothstep(0.8f, 0.92f, _e389) * 0.72f))) + (vec3<f32>(0.45f, 0.53f, 0.92f) * exp((-36f * (_e404 * _e404)))));
    phi_430_ = 0i;
    loop {
        let _e411 = phi_427_;
        let _e413 = phi_430_;
        local = _e411;
        if (_e413 < 3i) {
            continue;
        } else {
            break;
        }
        continuing {
            let _e415 = f32(_e413);
            let _e419 = (_e415 * 2f);
            let _e427 = (((_e363 - (0.48f * _e376)) + (0.57f * sin((((2.4f * _e376) - _e419) + (_e302 * 0.55f))))) + (_e415 * 1.9f));
            let _e447 = smoothstep(0.34f, 1.03f, ((_e376 + (0.191f * cos(((5f * _e363) + _e419)))) + (0.13f * _e415)));
            let _e450 = (abs(sin(((2f * _e427) + (0.45f * sin(((5f * _e427) + _e302)))))) - (((0.041f + (0.158f * _e415)) + (0.18f * smoothstep(0.71f, 1.84f, _e376))) * _e447));
            let _e457 = (_e450 - 0.072f);
            phi_427_ = (mix(_e411, vec3<f32>(0.018f, 0.003f, 0.072f), vec3((((1f - smoothstep(-0.054f, 0.098f, _e450)) * _e447) * 0.89f))) + (((vec3<f32>(0.85f, 0.075f, 0.47f) * exp((-961f * (_e457 * _e457)))) * _e447) * 0.59f));
            phi_430_ = (_e413 + 1i);
        }
    }
    let _e466 = textureSampleLevel(_CameraSource, sampler_Source, _e215, 0f);
    let _e483 = (_e376 - 0.23f);
    let _e491 = local;
    let _e497 = ((_e354 - vec2<f32>(0f, 0.019f)) * vec2<f32>(3.1645567f, 3.1645567f));
    switch bitcast<i32>(0u) {
        default: {
            let _e503 = (vec2<f32>(abs(_e497.x), _e497.y) - vec2<f32>(0.51f, 0.36f));
            let _e505 = (_e503.y > 0f);
            let _e507 = select(vec2<f32>(1f, 1.16f), vec2<f32>(1f, 1.68f), vec2(_e505));
            if (dot(_e503, _e507) < 0f) {
                phi_542_ = ((select(-1f, 1f, _e505) * dot(_e503, normalize(vec2<f32>(-(_e507.y), _e507.x)))) - 0.49f);
                break;
            }
            phi_542_ = (length(_e503) - 0.49f);
            break;
        }
    }
    let _e522 = phi_542_;
    let _e523 = fwidth(_e522);
    let _e525 = clamp((0.6f * _e523), 0.006f, 0.08f);
    let _e526 = length(_e354);
    let _e534 = (_e526 - 0.405f);
    let _e540 = (_e522 * _e522);
    let _e556 = length((_e354 - vec2<f32>(0.16f, 0.162f)));
    let _e572 = smoothstep(1.17f, 2.94f, _e302);
    let _e581 = fract((vec2<f32>(floor((_e211.y * 193f)), floor((_e313 * 48f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e586 = (_e581 + vec3(dot(_e581, (_e581.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e592 = fract(((_e586.x + _e586.y) * _e586.z));
    let _e603 = (_e592 - 0.5f);
    let _e618 = (_e204 + vec2<f32>(((0.052f * _e603) + (0.025f * sin(((141f * _e211.y) - (29f * _e302))))), 0.003f));
    let _e623 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e618.x, (1f - _e618.y)), 1f);
    let _e628 = (_e623.xyz / vec3(max(0.000001f, _e623.w)));
    let _e640 = Controls._D[1i];
    let _e642 = mix(_e226, mix((((mix(mix(_e226, mix(_e491, ((((vec3<f32>(0.016f, 0.007f, 0.069f) + (pow(max(_e466.xyz, vec3<f32>(0f, 0f, 0f)), vec3<f32>(1.5f, 1.5f, 1.5f)) * vec3<f32>(0.228f, 0.306f, 1.04f))) + (vec3<f32>(0.648f, 0.041f, -0.425f) * smoothstep(0.865f, 0.927f, _e466.x))) + ((vec3<f32>(0.32f, 0.03f, 0.12f) * smoothstep(0.081f, 0.31f, (_e466.x - _e466.y))) * smoothstep(0.65f, 0.92f, _e466.x))) + (vec3<f32>(0.08f, 0.043f, 0.125f) * exp((-16f * (_e483 * _e483))))), vec3(select((select(_e249, (1f - _e249), (_e252 > 1.5f)) * _e229.w), _e227.w, (_e252 < 0.5f)))), vec3((_e342 * 0.94f))), (mix(((mix(vec3<f32>(0.031f, 0.024f, 0.104f), vec3<f32>(0.058f, 0.34f, 0.71f), vec3(smoothstep(-0.12f, 0.53f, -(_e354.y)))) + (vec3<f32>(0.04f, 0.33f, 0.6f) * exp((-1444f * (_e534 * _e534))))) + (vec3<f32>(0.08f, 0.68f, 0.97f) * ((0.36f * exp((-64f * _e540))) + (0.12f * exp((-11.56f * _e540)))))), vec3<f32>(0.754f, 1f, 0.994f), vec3((1f - smoothstep(-(_e525), _e525, _e522)))) + (vec3<f32>(0.14f, 0.3f, 0.45f) * exp((-289f * (_e556 * _e556))))), vec3(((1f - smoothstep(0.397f, 0.535f, _e526)) * _e347))) + (((vec3<f32>(0.08f, 0.67f, 0.87f) * _e347) * 0.18f) * exp((-2.7224998f * (_e526 * _e526))))) * ((1f + ((0.063f * _e342) * sin((871f * _e211.y)))) + ((0.083f * _e572) * _e603))) + ((vec3<f32>(0.64f, 0.13f, 0.67f) * (0.17f * _e572)) * (fract(((_e330.x + _e330.y) * _e330.z)) - 0.5f))), (vec4<f32>(_e628.x, _e628.y, _e628.z, _e623.w).xyz * vec3<f32>(1f, 0.34f, 0.79f)), vec3((0.52f * (step(0.91f, _e592) * smoothstep(2.28f, 2.87f, _e302))))), vec3(_e640));
    let _e648 = (vec4<f32>(_e642.x, _e642.y, _e642.z, _e216.w).xyz * _e216.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e648.x, _e648.y, _e648.z, _e216.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
