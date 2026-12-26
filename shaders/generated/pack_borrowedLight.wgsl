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
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_743_: vec3<f32>;
    var phi_757_: vec3<f32>;

    let _e189 = global;
    let _e193 = Controls._Size[1i];
    let _e202 = Controls._Size;
    let _e204 = (vec4<f32>(_e189.x, (_e193 - _e189.y), _e189.z, _e189.w).xy / _e202.xy);
    let _e207 = Controls._Size[2i];
    let _e211 = (((_e204 - vec2<f32>(0.5f, 0.5f)) * 2f) * vec2<f32>(_e207, 1f));
    let _e215 = vec2<f32>(_e204.x, (1f - _e204.y));
    let _e216 = textureSample(_Source, sampler_Source, _e215);
    let _e221 = (_e216.xyz / vec3(max(0.000001f, _e216.w)));
    let _e226 = vec4<f32>(_e221.x, _e221.y, _e221.z, _e216.w).xyz;
    let _e227 = textureSampleLevel(_Subject, sampler_Source, _e215, 0f);
    let _e229 = textureSampleLevel(_Source, sampler_Source, _e215, 0f);
    let _e234 = (_e229.xyz / vec3(max(0.000001f, _e229.w)));
    let _e243 = Controls._C[2i];
    let _e246 = Controls._C[3i];
    let _e247 = (_e243 - _e246);
    let _e248 = (_e243 + _e246);
    let _e249 = smoothstep(_e247, _e248, dot(vec4<f32>(_e234.x, _e234.y, _e234.z, _e229.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e252 = Controls._C[1i];
    let _e253 = (_e252 < 0.5f);
    let _e254 = (_e252 > 1.5f);
    let _e258 = select((select(_e249, (1f - _e249), _e254) * _e229.w), _e227.w, _e253);
    let _e261 = Controls._B[1i];
    let _e263 = vec2<f32>((1f / _e207), 1f);
    let _e264 = (_e263 * 0.014625251f);
    let _e266 = (_e204 + (vec2<f32>(1f, 0.6f) * _e264));
    let _e271 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e266.x, (1f - _e266.y)), 4.8f);
    let _e276 = (_e271.xyz / vec3(max(0.000001f, _e271.w)));
    let _e283 = (_e204 + (vec2<f32>(-0.6f, 1f) * _e264));
    let _e288 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e283.x, (1f - _e283.y)), 4.8f);
    let _e293 = (_e288.xyz / vec3(max(0.000001f, _e288.w)));
    let _e301 = (_e204 + (vec2<f32>(-1f, -0.6f) * _e264));
    let _e306 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e301.x, (1f - _e301.y)), 4.8f);
    let _e311 = (_e306.xyz / vec3(max(0.000001f, _e306.w)));
    let _e319 = (_e204 + (vec2<f32>(0.6f, -1f) * _e264));
    let _e324 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e319.x, (1f - _e319.y)), 4.8f);
    let _e329 = (_e324.xyz / vec3(max(0.000001f, _e324.w)));
    let _e336 = ((((vec4<f32>(_e276.x, _e276.y, _e276.z, _e271.w).xyz + vec4<f32>(_e293.x, _e293.y, _e293.z, _e288.w).xyz) + vec4<f32>(_e311.x, _e311.y, _e311.z, _e306.w).xyz) + vec4<f32>(_e329.x, _e329.y, _e329.z, _e324.w).xyz) * 0.25f);
    let _e337 = (_e263 * 0.0042f);
    let _e339 = (_e204 + (vec2<f32>(1f, 0.6f) * _e337));
    let _e344 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e339.x, (1f - _e339.y)), 3f);
    let _e349 = (_e344.xyz / vec3(max(0.000001f, _e344.w)));
    let _e356 = (_e204 + (vec2<f32>(-0.6f, 1f) * _e337));
    let _e361 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e356.x, (1f - _e356.y)), 3f);
    let _e366 = (_e361.xyz / vec3(max(0.000001f, _e361.w)));
    let _e374 = (_e204 + (vec2<f32>(-1f, -0.6f) * _e337));
    let _e379 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e374.x, (1f - _e374.y)), 3f);
    let _e384 = (_e379.xyz / vec3(max(0.000001f, _e379.w)));
    let _e392 = (_e204 + (vec2<f32>(0.6f, -1f) * _e337));
    let _e397 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e392.x, (1f - _e392.y)), 3f);
    let _e402 = (_e397.xyz / vec3(max(0.000001f, _e397.w)));
    let _e409 = ((((vec4<f32>(_e349.x, _e349.y, _e349.z, _e344.w).xyz + vec4<f32>(_e366.x, _e366.y, _e366.z, _e361.w).xyz) + vec4<f32>(_e384.x, _e384.y, _e384.z, _e379.w).xyz) + vec4<f32>(_e402.x, _e402.y, _e402.z, _e397.w).xyz) * 0.25f);
    let _e413 = Controls._A[0i];
    let _e414 = (1f - _e413);
    let _e420 = vec3(_e258);
    let _e422 = (_e226 * mix(vec3<f32>(1f, 1f, 1f), (mix(vec3<f32>(0.95f, 0.97f, 1f), vec3<f32>(1.04f, 0.974f, 0.945f), vec3(_e413)) * mix(vec3<f32>(0.92f, 0.955f, 1f), vec3<f32>(0.95f, 0.951f, 0.99f), vec3(_e414))), _e420));
    let _e433 = (_e204 + vec2<f32>(-0.001f, -0.003f));
    let _e438 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e433.x, (1f - _e433.y)), 4f);
    let _e443 = (_e438.xyz / vec3(max(0.000001f, _e438.w)));
    let _e449 = (_e204 + vec2<f32>(0.001f, -0.0055f));
    let _e453 = vec2<f32>(_e449.x, (1f - _e449.y));
    let _e454 = textureSampleLevel(_Subject, sampler_Source, _e453, 0f);
    let _e456 = textureSampleLevel(_Source, sampler_Source, _e453, 0f);
    let _e461 = (_e456.xyz / vec3(max(0.000001f, _e456.w)));
    let _e468 = smoothstep(_e247, _e248, dot(vec4<f32>(_e461.x, _e461.y, _e461.z, _e456.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e477 = ((_e422 + (((_e422 * ((0.065f * _e258) * _e414)) * (vec3<f32>(1f, 1f, 1f) - _e422)) + (_e422 * ((0.128f * _e258) * _e261)))) + ((vec4<f32>(_e443.x, _e443.y, _e443.z, _e438.w).xyz * (_e258 * (1f - select((select(_e468, (1f - _e468), _e254) * _e456.w), _e454.w, _e253)))) * 0.125f));
    let _e482 = Controls._B[0i];
    let _e485 = mix(_e477, (vec3<f32>(0.089f, 0.036f, 0.134f) + (_e477 * vec3<f32>(1.06f, 0.66f, 0.93f))), vec3((0.36f * _e482)));
    let _e488 = mix(vec3(dot(_e485, vec3<f32>(0.21f, 0.72f, 0.07f))), _e485, vec3<f32>(1.085f, 1.085f, 1.085f));
    let _e493 = mix(_e488, ((_e488 * vec3<f32>(0.78f, 0.78f, 1f)) + vec3<f32>(0.014220001f, 0.0094800005f, 0.0553f)), vec3((_e482 * 0.55f)));
    let _e501 = Controls.Clock[0i];
    let _e504 = Controls._D[0i];
    let _e508 = Controls._D[1i];
    let _e509 = ((_e501 * _e504) + _e508);
    let _e513 = (((_e211.x + 0.8f) - (0.43f * _e211.y)) + (0.18f * sin((1.5f * _e509))));
    let _e520 = Controls._A[1i];
    let _e529 = (_e211.y - 0.91f);
    let _e538 = (_e493 + (((vec3<f32>(1f, 1f, 1f) - _e493) * (_e520 * (1f - ((0.39f * _e413) * _e258)))) * ((_e493 * vec3<f32>(0.64f, 0.59f, 0.49f)) + (vec3<f32>(1f, 0.72f, 0.38f) * ((0.04f + (0.217f * exp((-4.4099994f * (_e513 * _e513))))) + (0.14f * exp((-2.89f * (_e529 * _e529)))))))));
    let _e542 = (_e211.y - 0.34f);
    let _e549 = Controls._A[3i];
    let _e561 = length(((_e211 - vec2<f32>(0.56f, 0.74f)) * 1.51f));
    let _e570 = Controls._A[2i];
    let _e574 = mix(_e538, (mix(_e538, mix(vec3<f32>(1f, 0.994f, 1f), vec3<f32>(0.195f, 0.54f, 1.06f), vec3(_e549)), vec3(clamp(((0.31f + (0.72f * (exp((-0.6889f * (_e211.x * _e211.x))) * exp((-0.9409f * (_e542 * _e542)))))) + (0.24f * _e211.y)), 0f, 0.98f))) + ((vec3<f32>(0.89f, 0.83f, 1f) * exp((-(_e561) * _e561))) * 0.89f)), vec3((_e570 * (1f - _e258))));
    let _e580 = (_e204 + vec2<f32>(0.003f, 0.006f));
    let _e584 = vec2<f32>(_e580.x, (1f - _e580.y));
    let _e585 = textureSampleLevel(_Subject, sampler_Source, _e584, 0f);
    let _e587 = textureSampleLevel(_Source, sampler_Source, _e584, 0f);
    let _e592 = (_e587.xyz / vec3(max(0.000001f, _e587.w)));
    let _e599 = smoothstep(_e247, _e248, dot(vec4<f32>(_e592.x, _e592.y, _e592.z, _e587.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
    let _e607 = length((_e211 - vec2<f32>(0.73f, 0.81f)));
    let _e616 = (_e211.x + 1f);
    let _e631 = (((_e211.y - 0.544f) + (0.172f * _e211.x)) - (0.07f * sin((_e509 * 2.1f))));
    let _e636 = (_e211.x - 0.681f);
    let _e642 = ((mix(_e574, ((_e574 * vec3<f32>(0.794f, 0.838f, 0.942f)) + vec3<f32>(0.023f, 0.011f, 0.056f)), vec3((_e570 * _e258))) + (((((vec3<f32>(0.6f, 0.82f, 1f) * exp((-0.96040004f * (_e607 * _e607)))) * 0.182f) + ((vec3<f32>(0.2f, 0.44f, 0.59f) * (_e258 * (1f - select((select(_e599, (1f - _e599), _e254) * _e587.w), _e585.w, _e253)))) * 0.55f)) + (vec3<f32>(0.0814f, 0.066f, 0.11f) * exp((-0.8836f * (_e616 * _e616))))) * _e570)) + ((((vec3<f32>(0.31f, 0.74f, 1f) * _e570) * exp((-729f * (_e631 * _e631)))) * exp((-9f * (_e636 * _e636)))) * 0.25f));
    let _e648 = mix(vec3(dot(_e642, vec3<f32>(0.21f, 0.72f, 0.07f))), _e642, vec3((1f + (0.18f * _e520))));
    let _e671 = ((_e648 + (((vec3<f32>(1f, 1f, 1f) - _e648) * ((max(((_e409 * _e409) - vec3<f32>(0.057f, 0.057f, 0.057f)), vec3<f32>(0f, 0f, 0f)) * (0.12f + (0.14f * _e413))) + (pow(max((_e336 - vec3<f32>(0.15f, 0.15f, 0.15f)), vec3<f32>(0f, 0f, 0f)), vec3<f32>(2f, 2f, 2f)) * 0.36f))) * (1f - (0.7f * _e258)))) + ((vec3<f32>(0.14f, 0.17f, 0.23f) * pow(max((dot(_e336, vec3<f32>(0.19f, 0.7f, 0.11f)) - 0.51f), 0f), 2f)) * 1f));
    let _e676 = mix(_e671, ((vec3<f32>(0.8f, 0.54f, 0.46f) * _e671) + vec3<f32>(0.2f, 0.083f, 0.036f)), vec3((0.075f * _e413)));
    let _e679 = Controls._B[3i];
    phi_743_ = _e676;
    if (_e679 > 0.5f) {
        phi_743_ = mix((vec3<f32>(0.015f, 0.035f, 0.076f) + (vec3<f32>(0.495f, 0.566f, 0.649f) * pow(max(_e676, vec3<f32>(0f, 0f, 0f)), vec3<f32>(1.32f, 1.37f, 1.31f)))), _e676, _e420);
    }
    let _e687 = phi_743_;
    let _e690 = Controls._B[2i];
    let _e692 = (_e687 * mix(1f, _e690, _e258));
    let _e695 = Controls._C[0i];
    phi_757_ = _e692;
    if (_e695 > 0.5f) {
        phi_757_ = ((_e692 * mix(vec3<f32>(0.48f, 0.53f, 0.65f), vec3<f32>(0.81f, 0.82f, 0.91f), _e420)) + (vec3<f32>(0.024f, 0.017f, 0.038f) * _e258));
    }
    let _e702 = phi_757_;
    let _e705 = Controls._D[2i];
    let _e707 = mix(_e226, _e702, vec3(_e705));
    let _e713 = (vec4<f32>(_e707.x, _e707.y, _e707.z, _e216.w).xyz * _e216.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e713.x, _e713.y, _e713.z, _e216.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
