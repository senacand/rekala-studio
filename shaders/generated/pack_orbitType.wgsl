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
    var phi_349_: vec4<f32>;
    var local: f32;
    var local_1: f32;
    var local_2: f32;
    var phi_492_: vec4<f32>;
    var phi_512_: vec4<f32>;

    let _e60 = global;
    let _e64 = Controls._Size[1i];
    switch bitcast<i32>(0u) {
        default: {
            let _e74 = Controls._Size;
            let _e78 = Controls._LayerToCanvas;
            let _e79 = transpose(_e78);
            let _e86 = mat3x3<f32>(_e79[0].xyz, _e79[1].xyz, _e79[2].xyz);
            let _e87 = (vec3<f32>(0f, 0f, 1f) * _e86);
            let _e92 = Controls._Size[2i];
            let _e94 = vec2<f32>((1f / _e92), -1f);
            let _e102 = (2f * _e92);
            let _e104 = (((vec4<f32>(_e60.x, (_e64 - _e60.y), _e60.z, _e60.w).xy / _e74.xy) - (vec2<f32>(0.5f, 0.5f) + (((_e87.xy * 0.5f) * _e94) / vec2(max(0.00001f, _e87.z))))) * vec2<f32>(_e102, -2f));
            let _e107 = Controls.Clock[0i];
            let _e110 = Controls._C[0i];
            let _e114 = Controls._C[1i];
            let _e115 = ((_e107 * _e110) + _e114);
            let _e120 = atan2(_e104.y, (_e104.x + 0.000001f));
            let _e128 = fract((vec2<f32>(floor((_e104.y * 205f)), floor((_e115 * 24f))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e133 = (_e128 + vec3(dot(_e128, (_e128.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e140 = (fract(((_e133.x + _e133.y) * _e133.z)) - 0.5f);
            let _e143 = Controls._B[1i];
            let _e144 = (_e120 * 3f);
            let _e169 = (length(_e104) + (_e143 * (((0.016f * sin(((_e120 * 4f) + (0.65f * _e115)))) + (0.033f * sin((_e144 + (_e115 * 0.31f))))) + (0.003f * _e140))));
            let _e172 = Controls._A[1i];
            let _e180 = (_e172 * (1f + ((_e143 * 0.2f) * cos(((7f * _e120) - (0.75f * _e115))))));
            let _e184 = Controls._A[0i];
            let _e188 = Controls._A[3i];
            switch bitcast<i32>(0u) {
                default: {
                    let _e196 = Controls._A[2i];
                    let _e197 = (((_e120 + (_e143 * ((0.044f * sin((_e144 - (_e115 * 0.37f)))) + (0.014f * sin(((13f * _e120) + (0.4f * _e115))))))) * -0.15915494f) * _e196);
                    let _e201 = fract(((_e197 + ((_e115 * 0.063f) + (_e188 * 0.0027777778f))) + ((_e140 * _e143) * 0.002f)));
                    let _e204 = ((_e169 - _e184) / max(0.0001f, _e180));
                    let _e205 = (_e204 + 0.5f);
                    let _e211 = Controls._B[0i];
                    let _e212 = (1f - _e211);
                    local = _e197;
                    local_1 = _e212;
                    local_2 = _e212;
                    if (((_e205 < 0f) || (_e205 > 1f)) || (_e201 >= _e212)) {
                        phi_349_ = vec4<f32>(0f, 0f, 0f, 0f);
                        break;
                    }
                    let _e218 = Controls._LayerSize[2i];
                    let _e221 = Controls._LayerSize;
                    let _e228 = (vec2<f32>(((_e201 / _e212) - 0.5f), _e204) * select(vec2<f32>(_e102, 2f), _e221.xy, vec2((_e218 > 0f))));
                    let _e232 = (vec3<f32>(_e228.x, _e228.y, 1f) * _e86);
                    let _e240 = (vec2<f32>(0.5f, 0.5f) + (((_e232.xy * 0.5f) * _e94) / vec2(max(0.00001f, _e232.z))));
                    let _e243 = Controls._B[2i];
                    let _e246 = vec2<f32>((_e243 / (1080f * _e92)), 0f);
                    let _e257 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e240.x, (1f - _e240.y)), 0f);
                    let _e265 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), (_e257.xyz / vec3(max(0.000001f, _e257.w))).y, f32(), _e257.w), vec4((all((_e240 >= vec2<f32>(0f, 0f))) && all((_e240 <= vec2<f32>(1f, 1f))))));
                    let _e266 = (_e240 - _e246);
                    let _e277 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e266.x, (1f - _e266.y)), 0f);
                    let _e285 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>((_e277.xyz / vec3(max(0.000001f, _e277.w))).x, f32(), f32(), _e277.w), vec4((all((_e266 >= vec2<f32>(0f, 0f))) && all((_e266 <= vec2<f32>(1f, 1f))))));
                    let _e286 = (_e240 + _e246);
                    let _e297 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e286.x, (1f - _e286.y)), 0f);
                    let _e305 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), (_e297.xyz / vec3(max(0.000001f, _e297.w))).z, _e297.w), vec4((all((_e286 >= vec2<f32>(0f, 0f))) && all((_e286 <= vec2<f32>(1f, 1f))))));
                    let _e311 = max(_e285.w, max(_e265.w, _e305.w));
                    let _e319 = ((vec3<f32>(_e285.x, _e265.y, _e305.z) * vec3<f32>(_e285.w, _e265.w, _e305.w)) / vec3(max(0.00001f, _e311)));
                    phi_349_ = vec4<f32>(_e319.x, _e319.y, _e319.z, _e311);
                    break;
                }
            }
            let _e325 = phi_349_;
            let _e328 = Controls._B[3i];
            if (_e328 <= 0f) {
                phi_512_ = _e325;
                break;
            }
            switch bitcast<i32>(0u) {
                default: {
                    let _e336 = local;
                    let _e340 = fract(((_e336 + (_e115 * -0.039f)) + (_e140 * 0.002f)));
                    let _e343 = ((_e169 - (_e184 + (_e180 * 1.32f))) / max(0.0001f, (_e180 * 0.82f)));
                    let _e344 = (_e343 + 0.5f);
                    let _e349 = local_1;
                    if (((_e344 < 0f) || (_e344 > 1f)) || (_e340 >= _e349)) {
                        phi_492_ = vec4<f32>(0f, 0f, 0f, 0f);
                        break;
                    }
                    let _e355 = Controls._LayerSize[2i];
                    let _e358 = Controls._LayerSize;
                    let _e363 = local_2;
                    let _e367 = (vec2<f32>(((_e340 / _e363) - 0.5f), _e343) * select(vec2<f32>(_e102, 2f), _e358.xy, vec2((_e355 > 0f))));
                    let _e371 = (vec3<f32>(_e367.x, _e367.y, 1f) * _e86);
                    let _e379 = (vec2<f32>(0.5f, 0.5f) + (((_e371.xy * 0.5f) * _e94) / vec2(max(0.00001f, _e371.z))));
                    let _e382 = Controls._B[2i];
                    let _e385 = vec2<f32>((_e382 / (1080f * _e92)), 0f);
                    let _e396 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e379.x, (1f - _e379.y)), 0f);
                    let _e404 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), (_e396.xyz / vec3(max(0.000001f, _e396.w))).y, f32(), _e396.w), vec4((all((_e379 >= vec2<f32>(0f, 0f))) && all((_e379 <= vec2<f32>(1f, 1f))))));
                    let _e405 = (_e379 - _e385);
                    let _e416 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e405.x, (1f - _e405.y)), 0f);
                    let _e424 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>((_e416.xyz / vec3(max(0.000001f, _e416.w))).x, f32(), f32(), _e416.w), vec4((all((_e405 >= vec2<f32>(0f, 0f))) && all((_e405 <= vec2<f32>(1f, 1f))))));
                    let _e425 = (_e379 + _e385);
                    let _e436 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e425.x, (1f - _e425.y)), 0f);
                    let _e444 = select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), (_e436.xyz / vec3(max(0.000001f, _e436.w))).z, _e436.w), vec4((all((_e425 >= vec2<f32>(0f, 0f))) && all((_e425 <= vec2<f32>(1f, 1f))))));
                    let _e450 = max(_e424.w, max(_e404.w, _e444.w));
                    let _e458 = ((vec3<f32>(_e424.x, _e404.y, _e444.z) * vec3<f32>(_e424.w, _e404.w, _e444.w)) / vec3(max(0.00001f, _e450)));
                    phi_492_ = vec4<f32>(_e458.x, _e458.y, _e458.z, _e450);
                    break;
                }
            }
            let _e464 = phi_492_;
            let _e466 = (_e464.w * _e328);
            let _e468 = (1f - _e325.w);
            let _e470 = (_e325.w + (_e466 * _e468));
            let _e479 = (((_e325.xyz * _e325.w) + ((_e464.xyz * _e466) * _e468)) / vec3(max(0.00001f, _e470)));
            phi_512_ = vec4<f32>(_e479.x, _e479.y, _e479.z, _e470);
            break;
        }
    }
    let _e485 = phi_512_;
    let _e488 = (_e485.xyz * _e485.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e488.x, _e488.y, _e488.z, _e485.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
