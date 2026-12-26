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
@group(0) @binding(7) 
var _StudioMoments: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var phi_252_: vec2<f32>;
    var phi_296_: vec2<f32>;
    var phi_371_: vec2<f32>;
    var phi_374_: vec2<f32>;
    var phi_376_: i32;
    var phi_375_: vec2<f32>;
    var phi_372_: vec2<f32>;
    var phi_390_: i32;
    var local: vec2<f32>;
    var phi_518_: vec4<f32>;
    var local_1: vec2<f32>;
    var local_2: vec2<f32>;

    let _e118 = global;
    let _e122 = Controls._Size[1i];
    switch bitcast<i32>(0u) {
        default: {
            let _e132 = Controls._Size;
            let _e134 = (vec4<f32>(_e118.x, (_e122 - _e118.y), _e118.z, _e118.w).xy / _e132.xy);
            let _e137 = Controls._Size[2i];
            let _e139 = (_e134 - vec2<f32>(0.5f, 0.5f));
            let _e145 = vec2<f32>(_e134.x, (1f - _e134.y));
            let _e146 = textureSample(_Source, sampler_Source, _e145);
            let _e151 = (_e146.xyz / vec3(max(0.000001f, _e146.w)));
            let _e156 = textureSampleLevel(_Subject, sampler_Source, _e145, 0f);
            let _e158 = textureSampleLevel(_Source, sampler_Source, _e145, 0f);
            let _e163 = (_e158.xyz / vec3(max(0.000001f, _e158.w)));
            let _e172 = Controls._D[1i];
            let _e175 = Controls._D[2i];
            let _e178 = smoothstep((_e172 - _e175), (_e172 + _e175), dot(vec4<f32>(_e163.x, _e163.y, _e163.z, _e158.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f)));
            let _e181 = Controls._D[0i];
            let _e190 = Controls._A[2i];
            let _e193 = Controls._A[3i];
            let _e194 = vec2<f32>(_e190, _e193);
            switch bitcast<i32>(0u) {
                default: {
                    let _e198 = Controls._D[3i];
                    if (_e198 <= 0f) {
                        phi_252_ = _e194;
                        break;
                    }
                    let _e200 = textureLoad(_StudioMoments, vec2<i32>(0i, 0i), 0i);
                    let _e203 = Controls._Grade4_[0i];
                    let _e206 = Controls._Grade4_[1i];
                    let _e211 = Controls._Grade4_[2i];
                    phi_252_ = mix(_e194, (vec2<f32>(_e203, _e206) + (_e200.xy * (_e211 / max(0.000001f, _e200.z)))), vec2(((smoothstep(0.00048f, 0.003f, _e200.z) * (1f - smoothstep(0.44f, 0.59f, _e200.z))) * _e198)));
                    break;
                }
            }
            let _e225 = phi_252_;
            let _e226 = (((_e139 * 2f) * vec2<f32>(_e137, 1f)) - _e225);
            let _e229 = Controls.Clock[0i];
            let _e232 = Controls._C[2i];
            let _e236 = Controls._C[3i];
            let _e238 = (((_e229 * _e232) + _e236) + 0.23f);
            let _e241 = Controls._C[1i];
            let _e245 = (_e238 - (_e241 * floor((_e238 / _e241))));
            let _e246 = (_e245 - 0.23f);
            if (_e246 > 0.23f) {
                phi_518_ = vec4<f32>(_e151.x, _e151.y, _e151.z, _e146.w);
                break;
            }
            phi_296_ = _e134;
            if (_e246 < 1f) {
                let _e249 = (_e245 + -0.216f);
                let _e255 = Controls._C[0i];
                let _e256 = (exp((-576f * (_e249 * _e249))) * _e255);
                phi_296_ = ((vec2<f32>(0.5f, 0.5f) + (_e139 * (1f - (0.076f * _e256)))) + (vec2<f32>((0.012f * sin((95f * _e246))), (-0.018f * cos((74f * _e246)))) * _e256));
            }
            let _e271 = phi_296_;
            let _e274 = Controls._C[0i];
            let _e275 = (_e245 + -0.042999998f);
            let _e280 = (_e245 + -0.204f);
            let _e291 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e271.x, (1f - _e271.y)), (_e274 * ((3.48f * exp((-256f * (_e275 * _e275)))) + (0.86f * exp((-1849f * (_e280 * _e280)))))));
            let _e296 = (_e291.xyz / vec3(max(0.000001f, _e291.w)));
            let _e301 = vec4<f32>(_e296.x, _e296.y, _e296.z, _e291.w).xyz;
            let _e305 = (smoothstep(-0.139f, -0.043f, _e246) * (1f - smoothstep(0.09f, 0.224f, _e246)));
            let _e306 = (_e245 + -0.061000004f);
            let _e310 = (_e245 + -0.22500001f);
            let _e316 = Controls._B[3i];
            let _e320 = Controls._A[1i];
            let _e321 = radians(_e320);
            let _e322 = cos(_e321);
            let _e323 = sin(_e321);
            let _e338 = Controls._A[0i];
            let _e341 = ((_e226 * mat2x2<f32>(vec2<f32>(_e322, -(_e323)), vec2<f32>(_e323, _e322))) / vec2((((0.532f + (0.309f * smoothstep(-0.151f, 0.015f, _e246))) + (1.08f * smoothstep(0.042f, 0.219f, _e246))) * _e338)));
            let _e346 = vec2<f32>(abs(_e341.x), _e341.y);
            phi_371_ = vec2<f32>(0f, 0.421f);
            phi_374_ = vec2<f32>(16f, 16f);
            phi_376_ = 0i;
            loop {
                let _e349 = phi_371_;
                let _e351 = phi_374_;
                let _e353 = phi_376_;
                local = _e351;
                if (_e353 < 2i) {
                    let _e356 = vec2((_e353 == 0i));
                    phi_375_ = _e351;
                    phi_372_ = _e349;
                    phi_390_ = 1i;
                    loop {
                        let _e361 = phi_375_;
                        let _e363 = phi_372_;
                        let _e365 = phi_390_;
                        local_1 = _e363;
                        local_2 = _e361;
                        if (_e365 <= 24i) {
                            continue;
                        } else {
                            break;
                        }
                        continuing {
                            let _e367 = f32(_e365);
                            let _e368 = (_e367 * 0.041666668f);
                            let _e369 = (1f - _e368);
                            let _e384 = (((_e349 * ((_e369 * _e369) * _e369)) + (((select(vec2<f32>(1f, -0.135f), vec2<f32>(0.299f, 1.057f), _e356) * _e369) + (select(vec2<f32>(0.412f, -0.531f), vec2<f32>(1f, 0.945f), _e356) * _e368)) * (0.125f * (_e369 * _e367)))) + (select(vec2<f32>(0f, -0.96f), vec2<f32>(1f, 0.325f), _e356) * (0.00007233797f * ((_e367 * _e367) * _e367))));
                            let _e385 = (_e384 - _e363);
                            let _e386 = (_e346 - _e363);
                            let _e387 = ((_e346 * vec2<f32>(1.091703f, 1.091703f)) - _e363);
                            let _e394 = clamp((vec2<f32>(dot(_e386, _e385), dot(_e387, _e385)) / vec2(dot(_e385, _e385))), vec2<f32>(0f, 0f), vec2<f32>(1f, 1f));
                            let _e397 = (_e386 - (_e385 * _e394.x));
                            let _e400 = (_e387 - (_e385 * _e394.y));
                            phi_375_ = min(_e361, vec2<f32>(dot(_e397, _e397), dot(_e400, _e400)));
                            phi_372_ = _e384;
                            phi_390_ = (_e365 + 1i);
                        }
                    }
                    continue;
                } else {
                    break;
                }
                continuing {
                    let _e513 = local_1;
                    phi_371_ = _e513;
                    let _e516 = local_2;
                    phi_374_ = _e516;
                    phi_376_ = (_e353 + 1i);
                }
            }
            let _e408 = local;
            let _e409 = sqrt(_e408);
            let _e411 = (_e409.x * _e409.x);
            let _e419 = (exp((-5329f * _e411)) + (0.39f * exp((-23716f * (_e409.y * _e409.y)))));
            let _e422 = atan2(_e226.y, _e226.x);
            let _e439 = Controls._B[0i];
            let _e442 = Controls._B[1i];
            let _e445 = Controls._B[2i];
            let _e458 = mix(((_e301 * (1f - (exp((-289f * (_e306 * _e306))) * 0.364f))) + ((vec3<f32>(0.79f, 0.9f, 1f) * _e305) * (pow(max(0f, cos(((48f * _e422) + (sin((33f * _e422)) * 4.2f)))), 12f) * smoothstep(0.78f, 1.93f, (length(_e226) + (0.19f * cos((18f * _e422)))))))), vec3<f32>(0.895f, 0.965f, 1f), vec3(((exp((-441f * (_e310 * _e310))) * _e316) * (0.13f + (0.51f * (1f - select((select(_e178, (1f - _e178), (_e181 > 1.5f)) * _e158.w), _e156.w, (_e181 < 0.5f))))))));
            let _e476 = (mix(_e458, min((_e458 * 0.886f), vec3<f32>(0.395f, 0.589f, 0.807f)), vec3((_e305 * exp((-144f * _e411))))) + (((vec3<f32>(_e439, _e442, _e445) * ((0.84f * _e419) + (0.47f * exp((-256f * _e411))))) + vec3((0.78f * _e419))) * _e305));
            let _e486 = max(_e146.w, clamp((max(_e476.x, max(_e476.y, _e476.z)) - max(_e296.x, max(_e296.y, _e296.z))), 0f, 1f));
            let _e495 = (((_e476 * _e146.w) + (max(vec3<f32>(0f, 0f, 0f), (_e476 - _e301)) * (1f - _e146.w))) / vec3(max(0.0001f, _e486)));
            phi_518_ = vec4<f32>(_e495.x, _e495.y, _e495.z, _e486);
            break;
        }
    }
    let _e501 = phi_518_;
    let _e504 = (_e501.xyz * _e501.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e504.x, _e504.y, _e504.z, _e501.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
