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
    var phi_279_: f32;
    var phi_280_: f32;
    var phi_281_: f32;
    var phi_2129_: vec4<f32>;

    let _e155 = global;
    let _e159 = Controls._Size[1i];
    let _e168 = Controls._Size;
    let _e170 = (vec4<f32>(_e155.x, (_e159 - _e155.y), _e155.z, _e155.w).xy / _e168.xy);
    switch bitcast<i32>(0u) {
        default: {
            let _e174 = (1f - _e170.y);
            let _e176 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e170.x, _e174), 0f);
            let _e181 = (_e176.xyz / vec3(max(0.000001f, _e176.w)));
            let _e185 = vec4<f32>(_e181.x, _e181.y, _e181.z, _e176.w);
            let _e188 = Controls._B[1i];
            let _e191 = Controls._B[2i];
            let _e192 = (1f - _e191);
            let _e193 = vec2<f32>(_e188, _e192);
            let _e196 = Controls._Size[2i];
            let _e197 = vec2<f32>(_e196, 1f);
            let _e198 = (_e170 - _e193);
            let _e199 = (_e198 * _e197);
            let _e200 = length(_e199);
            let _e203 = (_e199 / vec2(max(_e200, 0.00001f)));
            let _e206 = Controls._B[0i];
            let _e209 = Controls._B[3i];
            let _e212 = Controls.Clock[0i];
            let _e216 = Controls._A[2i];
            let _e220 = Controls._A[1i];
            let _e225 = Controls._C[1i];
            let _e228 = ((((_e212 * 60f) - _e216) * (_e220 * 0.00027777778f)) * exp2((1f - _e225)));
            let _e230 = floor((_e228 + 0.0001f));
            let _e234 = Controls._A[3i];
            let _e237 = clamp(((_e228 - _e230) / max(0.05f, _e234)), 0f, 1f);
            let _e242 = (1f - _e237);
            let _e246 = Controls._C[0i];
            if (_e246 > 1.5f) {
                let _e250 = Controls._C[2i];
                let _e251 = abs(_e250);
                phi_279_ = select(1f, -1f, (_e250 < 0f));
                phi_280_ = (1f - sqrt(_e251));
                phi_281_ = _e251;
            } else {
                if ((_e228 < -0.0001f) || ((_e246 > 0.5f) && (_e230 > 0.5f))) {
                    phi_2129_ = _e185;
                    break;
                }
                phi_279_ = select(-1f, 1f, (fract((_e230 * 0.5f)) < 0.25f));
                phi_280_ = _e237;
                phi_281_ = (_e242 * _e242);
            }
            let _e262 = phi_279_;
            let _e264 = phi_280_;
            let _e266 = phi_281_;
            let _e267 = (_e206 * _e266);
            let _e271 = Controls._A[0i];
            if ((_e267 < 0.000001f) || (_e271 <= 0f)) {
                phi_2129_ = _e185;
                break;
            }
            let _e276 = Controls.Clock[2i];
            let _e277 = i32(_e276);
            if (_e277 == 103i) {
                let _e282 = (_e199 / vec2((1f + (0.54f * _e267))));
                let _e290 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (_e282 / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e295 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e290.x, (1f - _e290.y)), 0f);
                let _e300 = (_e295.xyz / vec3(max(0.000001f, _e295.w)));
                let _e306 = (vec4<f32>(_e300.x, _e300.y, _e300.z, _e295.w).xyz * _e295.w);
                let _e322 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e282 * (1f + ((0.034f * _e209) * _e267))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e327 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e322.x, (1f - _e322.y)), 0f);
                let _e332 = (_e327.xyz / vec3(max(0.000001f, _e327.w)));
                let _e338 = (vec4<f32>(_e332.x, _e332.y, _e332.z, _e327.w).xyz * _e327.w);
                let _e355 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e282 * (1f + ((0.068f * _e209) * _e267))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e360 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e355.x, (1f - _e355.y)), 0f);
                let _e365 = (_e360.xyz / vec3(max(0.000001f, _e360.w)));
                let _e371 = (vec4<f32>(_e365.x, _e365.y, _e365.z, _e360.w).xyz * _e360.w);
                let _e388 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e282 * (1f + ((0.102000006f * _e209) * _e267))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e393 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e388.x, (1f - _e388.y)), 0f);
                let _e398 = (_e393.xyz / vec3(max(0.000001f, _e393.w)));
                let _e404 = (vec4<f32>(_e398.x, _e398.y, _e398.z, _e393.w).xyz * _e393.w);
                let _e421 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e282 * (1f + ((0.136f * _e209) * _e267))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e426 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e421.x, (1f - _e421.y)), 0f);
                let _e431 = (_e426.xyz / vec3(max(0.000001f, _e426.w)));
                let _e437 = (vec4<f32>(_e431.x, _e431.y, _e431.z, _e426.w).xyz * _e426.w);
                let _e454 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e282 * (1f + ((0.17000002f * _e209) * _e267))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e459 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e454.x, (1f - _e454.y)), 0f);
                let _e464 = (_e459.xyz / vec3(max(0.000001f, _e459.w)));
                let _e470 = (vec4<f32>(_e464.x, _e464.y, _e464.z, _e459.w).xyz * _e459.w);
                let _e476 = ((((((vec4<f32>(_e306.x, _e306.y, _e306.z, _e295.w) + vec4<f32>(_e338.x, _e338.y, _e338.z, _e327.w)) + vec4<f32>(_e371.x, _e371.y, _e371.z, _e360.w)) + vec4<f32>(_e404.x, _e404.y, _e404.z, _e393.w)) + vec4<f32>(_e437.x, _e437.y, _e437.z, _e426.w)) + vec4<f32>(_e470.x, _e470.y, _e470.z, _e459.w)) * 0.16666667f);
                let _e481 = (_e476.xyz / vec3(max(_e476.w, 0.000001f)));
                let _e487 = (_e185.xyz * _e176.w);
                let _e493 = (vec4<f32>(_e481.x, _e481.y, _e481.z, _e476.w).xyz * _e476.w);
                let _e500 = mix(vec4<f32>(_e487.x, _e487.y, _e487.z, _e176.w), vec4<f32>(_e493.x, _e493.y, _e493.z, _e476.w), vec4(clamp(_e271, 0f, 1f)));
                let _e505 = (_e500.xyz / vec3(max(_e500.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e505.x, _e505.y, _e505.z, _e500.w);
                break;
            }
            if (_e277 == 104i) {
                let _e513 = (_e264 * (1.6f + (3f * _e209)));
                let _e514 = (_e513 * 6.2831855f);
                let _e526 = (((0.09f * _e267) * cos(_e514)) * _e262);
                let _e527 = sin(_e526);
                let _e528 = cos(_e526);
                let _e550 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (((vec2<f32>(((_e199.x * _e528) - (_e199.y * _e527)), ((_e199.y * _e528) + (_e199.x * _e527))) / vec2((1f + (0.24f * _e267)))) + ((vec2<f32>((_e262 * cos((_e513 * 4.2097344f))), sin((_e514 + 0.85f))) * 0.086f) * _e267)) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e555 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e550.x, (1f - _e550.y)), 0f);
                let _e560 = (_e555.xyz / vec3(max(0.000001f, _e555.w)));
                let _e566 = (_e185.xyz * _e176.w);
                let _e572 = (vec4<f32>(_e560.x, _e560.y, _e560.z, _e555.w).xyz * _e555.w);
                let _e579 = mix(vec4<f32>(_e566.x, _e566.y, _e566.z, _e176.w), vec4<f32>(_e572.x, _e572.y, _e572.z, _e555.w), vec4(clamp(_e271, 0f, 1f)));
                let _e584 = (_e579.xyz / vec3(max(_e579.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e584.x, _e584.y, _e584.z, _e579.w);
                break;
            }
            if (_e277 == 105i) {
                let _e596 = (1.26f * ((_e262 * _e267) * cos(((_e264 * (0.5f + _e209)) * 6.2831855f))));
                let _e597 = sin(_e596);
                let _e598 = cos(_e596);
                let _e618 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e598) - (_e199.y * _e597)), ((_e199.y * _e598) + (_e199.x * _e597))) / (_e197 * (1f + (0.36f * _e267))))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e623 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e618.x, (1f - _e618.y)), 0f);
                let _e628 = (_e623.xyz / vec3(max(0.000001f, _e623.w)));
                let _e634 = (_e185.xyz * _e176.w);
                let _e640 = (vec4<f32>(_e628.x, _e628.y, _e628.z, _e623.w).xyz * _e623.w);
                let _e647 = mix(vec4<f32>(_e634.x, _e634.y, _e634.z, _e176.w), vec4<f32>(_e640.x, _e640.y, _e640.z, _e623.w), vec4(clamp(_e271, 0f, 1f)));
                let _e652 = (_e647.xyz / vec3(max(_e647.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e652.x, _e652.y, _e652.z, _e647.w);
                break;
            }
            if (_e277 == 106i) {
                let _e665 = ((_e200 - (0.09f + ((_e264 * length(_e197)) * 0.77f))) / (0.035f + (0.18f * _e209)));
                let _e684 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 + (((((_e203 * _e206) * (1f - _e264)) * (sin((_e665 * 4f)) * exp((-(_e665) * _e665)))) * 0.061f) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e689 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e684.x, (1f - _e684.y)), 0f);
                let _e694 = (_e689.xyz / vec3(max(0.000001f, _e689.w)));
                let _e700 = (_e185.xyz * _e176.w);
                let _e706 = (vec4<f32>(_e694.x, _e694.y, _e694.z, _e689.w).xyz * _e689.w);
                let _e713 = mix(vec4<f32>(_e700.x, _e700.y, _e700.z, _e176.w), vec4<f32>(_e706.x, _e706.y, _e706.z, _e689.w), vec4(clamp(_e271, 0f, 1f)));
                let _e718 = (_e713.xyz / vec3(max(_e713.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e718.x, _e718.y, _e718.z, _e713.w);
                break;
            }
            if (_e277 == 107i) {
                let _e728 = ((0.13f + (0.34f * _e209)) * (0.8f + (_e264 * 0.65f)));
                let _e738 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (_e198 / vec2((1f + _e728)))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e743 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e738.x, (1f - _e738.y)), 0f);
                let _e748 = (_e743.xyz / vec3(max(0.000001f, _e743.w)));
                let _e763 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (_e198 / vec2((1f + (_e728 * 1.83f))))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e768 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e763.x, (1f - _e763.y)), 0f);
                let _e773 = (_e768.xyz / vec3(max(0.000001f, _e768.w)));
                let _e779 = (vec4<f32>(_e748.x, _e748.y, _e748.z, _e743.w).xyz * _e743.w);
                let _e785 = (vec4<f32>(_e773.x, _e773.y, _e773.z, _e768.w).xyz * _e768.w);
                let _e790 = mix(vec4<f32>(_e779.x, _e779.y, _e779.z, _e743.w), vec4<f32>(_e785.x, _e785.y, _e785.z, _e768.w), vec4<f32>(0.37f, 0.37f, 0.37f, 0.37f));
                let _e795 = (_e790.xyz / vec3(max(_e790.w, 0.000001f)));
                let _e802 = (_e185.xyz * _e176.w);
                let _e808 = (vec4<f32>(_e795.x, _e795.y, _e795.z, _e790.w).xyz * _e790.w);
                let _e815 = mix(vec4<f32>(_e802.x, _e802.y, _e802.z, _e176.w), vec4<f32>(_e808.x, _e808.y, _e808.z, _e790.w), vec4(clamp((_e267 * _e271), 0f, 1f)));
                let _e820 = (_e815.xyz / vec3(max(_e815.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e820.x, _e820.y, _e820.z, _e815.w);
                break;
            }
            if (_e277 == 108i) {
                let _e835 = fract((vec2<f32>(floor((_e199.y * (7f + (_e209 * 60f)))), (_e230 + 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e840 = (_e835 + vec3(dot(_e835, (_e835.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e848 = ((2f * fract(((_e840.x + _e840.y) * _e840.z))) - 1f);
                let _e862 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 + vec2<f32>((((((_e848 * abs(_e848)) * _e262) * 0.184f) * _e267) / _e196), 0f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e867 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e862.x, (1f - _e862.y)), 0f);
                let _e872 = (_e867.xyz / vec3(max(0.000001f, _e867.w)));
                let _e878 = (_e185.xyz * _e176.w);
                let _e884 = (vec4<f32>(_e872.x, _e872.y, _e872.z, _e867.w).xyz * _e867.w);
                let _e891 = mix(vec4<f32>(_e878.x, _e878.y, _e878.z, _e176.w), vec4<f32>(_e884.x, _e884.y, _e884.z, _e867.w), vec4(clamp(_e271, 0f, 1f)));
                let _e896 = (_e891.xyz / vec3(max(_e891.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e896.x, _e896.y, _e896.z, _e891.w);
                break;
            }
            if (_e277 == 109i) {
                let _e903 = ((_e209 - 0.5f) * 3.1415927f);
                let _e904 = sin(_e903);
                let _e905 = cos(_e903);
                let _e920 = ((((vec2<f32>(((_e203.x * _e905) - (_e203.y * _e904)), ((_e203.y * _e905) + (_e203.x * _e904))) * min(0.056f, (_e200 * 0.56f))) * _e262) * _e267) / _e197);
                let _e927 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 + _e920) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e932 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e927.x, (1f - _e927.y)), 0f);
                let _e945 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 - _e920) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e950 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e945.x, (1f - _e945.y)), 0f);
                let _e964 = mix(_e185.xyz, clamp(vec3<f32>(mix(_e181.x, (_e932.xyz / vec3(max(0.000001f, _e932.w))).x, _e932.w), _e181.y, mix(_e181.z, (_e950.xyz / vec3(max(0.000001f, _e950.w))).z, _e950.w)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e271, 0f, 1f)));
                phi_2129_ = vec4<f32>(_e964.x, _e964.y, _e964.z, _e176.w);
                break;
            }
            if (_e277 == 110i) {
                let _e972 = (2f * (0.16f + (0.33f * _e209)));
                let _e989 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((vec2<f32>(0.5f, 0.5f) - abs(((fract((((_e198 / vec2(_e972)) + vec2<f32>(0.5f, 0.5f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f)))) * _e972)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e994 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e989.x, (1f - _e989.y)), 0f);
                let _e999 = (_e994.xyz / vec3(max(0.000001f, _e994.w)));
                let _e1008 = (_e185.xyz * _e176.w);
                let _e1014 = (vec4<f32>(_e999.x, _e999.y, _e999.z, _e994.w).xyz * _e994.w);
                let _e1021 = mix(vec4<f32>(_e1008.x, _e1008.y, _e1008.z, _e176.w), vec4<f32>(_e1014.x, _e1014.y, _e1014.z, _e994.w), vec4(clamp((_e271 * clamp((_e267 * 1.8f), 0f, 1f)), 0f, 1f)));
                let _e1026 = (_e1021.xyz / vec3(max(_e1021.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1026.x, _e1026.y, _e1026.z, _e1021.w);
                break;
            }
            if (_e277 == 111i) {
                let _e1034 = (vec2<f32>(1.6f, 1.6f) / vec2<f32>((1080f * _e196), 1080f));
                let _e1036 = vec2<f32>(_e1034.x, 0f);
                let _e1043 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 + _e1036) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1048 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1043.x, (1f - _e1043.y)), 0f);
                let _e1053 = (_e1048.xyz / vec3(max(0.000001f, _e1048.w)));
                let _e1065 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 - _e1036) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1070 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1065.x, (1f - _e1065.y)), 0f);
                let _e1075 = (_e1070.xyz / vec3(max(0.000001f, _e1070.w)));
                let _e1083 = vec2<f32>(0f, _e1034.y);
                let _e1090 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 + _e1083) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1095 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1090.x, (1f - _e1090.y)), 0f);
                let _e1100 = (_e1095.xyz / vec3(max(0.000001f, _e1095.w)));
                let _e1112 = (vec2<f32>(1f, 1f) - abs(((fract(((_e170 - _e1083) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1117 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1112.x, (1f - _e1112.y)), 0f);
                let _e1122 = (_e1117.xyz / vec3(max(0.000001f, _e1117.w)));
                let _e1145 = _e185.xyz;
                let _e1155 = mix(_e1145, clamp(((_e1145 * (1f - (_e267 * 0.35f))) + ((((vec3<f32>(0.52f, 0.52f, 0.52f) + (cos(((vec3(((_e209 + (_e200 * 0.6f)) + (_e264 * 0.15f))) + vec3<f32>(0f, 0.66667f, 0.33333f)) * 6.2831855f)) * 0.48f)) * clamp(((length((vec4<f32>(_e1053.x, _e1053.y, _e1053.z, _e1048.w).xyz - vec4<f32>(_e1075.x, _e1075.y, _e1075.z, _e1070.w).xyz)) + length((vec4<f32>(_e1100.x, _e1100.y, _e1100.z, _e1095.w).xyz - vec4<f32>(_e1122.x, _e1122.y, _e1122.z, _e1117.w).xyz))) * 1.85f), 0f, 1f)) * _e267) * 1.45f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e271, 0f, 1f)));
                phi_2129_ = vec4<f32>(_e1155.x, _e1155.y, _e1155.z, _e176.w);
                break;
            }
            if (_e277 == 112i) {
                let _e1163 = (_e200 / (0.1f + (_e209 * 0.84f)));
                let _e1179 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (_e198 / vec2((1f + ((exp(((-(_e1163) * _e1163) * 2f)) * _e267) * 1.86f))))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1184 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1179.x, (1f - _e1179.y)), 0f);
                let _e1189 = (_e1184.xyz / vec3(max(0.000001f, _e1184.w)));
                let _e1195 = (_e185.xyz * _e176.w);
                let _e1201 = (vec4<f32>(_e1189.x, _e1189.y, _e1189.z, _e1184.w).xyz * _e1184.w);
                let _e1208 = mix(vec4<f32>(_e1195.x, _e1195.y, _e1195.z, _e176.w), vec4<f32>(_e1201.x, _e1201.y, _e1201.z, _e1184.w), vec4(clamp(_e271, 0f, 1f)));
                let _e1213 = (_e1208.xyz / vec3(max(_e1208.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1213.x, _e1213.y, _e1213.z, _e1208.w);
                break;
            }
            if (_e277 == 113i) {
                let _e1220 = (_e185.xyz * _e176.w);
                let _e1224 = vec4<f32>(_e1220.x, _e1220.y, _e1220.z, _e176.w);
                let _e1228 = (((0.13f + (0.8f * _e209)) * _e262) * _e267);
                let _e1229 = (_e1228 * 0.14285715f);
                let _e1230 = sin(_e1229);
                let _e1231 = cos(_e1229);
                let _e1248 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1231) - (_e199.y * _e1230)), ((_e199.y * _e1231) + (_e199.x * _e1230))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1253 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1248.x, (1f - _e1248.y)), 0f);
                let _e1258 = (_e1253.xyz / vec3(max(0.000001f, _e1253.w)));
                let _e1264 = (vec4<f32>(_e1258.x, _e1258.y, _e1258.z, _e1253.w).xyz * _e1253.w);
                let _e1270 = (_e1228 * 0.2857143f);
                let _e1271 = sin(_e1270);
                let _e1272 = cos(_e1270);
                let _e1287 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1272) - (_e199.y * _e1271)), ((_e199.y * _e1272) + (_e199.x * _e1271))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1292 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1287.x, (1f - _e1287.y)), 0f);
                let _e1297 = (_e1292.xyz / vec3(max(0.000001f, _e1292.w)));
                let _e1303 = (vec4<f32>(_e1297.x, _e1297.y, _e1297.z, _e1292.w).xyz * _e1292.w);
                let _e1309 = (_e1228 * 0.42857143f);
                let _e1310 = sin(_e1309);
                let _e1311 = cos(_e1309);
                let _e1326 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1311) - (_e199.y * _e1310)), ((_e199.y * _e1311) + (_e199.x * _e1310))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1331 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1326.x, (1f - _e1326.y)), 0f);
                let _e1336 = (_e1331.xyz / vec3(max(0.000001f, _e1331.w)));
                let _e1342 = (vec4<f32>(_e1336.x, _e1336.y, _e1336.z, _e1331.w).xyz * _e1331.w);
                let _e1348 = (_e1228 * 0.5714286f);
                let _e1349 = sin(_e1348);
                let _e1350 = cos(_e1348);
                let _e1365 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1350) - (_e199.y * _e1349)), ((_e199.y * _e1350) + (_e199.x * _e1349))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1370 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1365.x, (1f - _e1365.y)), 0f);
                let _e1375 = (_e1370.xyz / vec3(max(0.000001f, _e1370.w)));
                let _e1381 = (vec4<f32>(_e1375.x, _e1375.y, _e1375.z, _e1370.w).xyz * _e1370.w);
                let _e1387 = (_e1228 * 0.71428573f);
                let _e1388 = sin(_e1387);
                let _e1389 = cos(_e1387);
                let _e1404 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1389) - (_e199.y * _e1388)), ((_e199.y * _e1389) + (_e199.x * _e1388))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1409 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1404.x, (1f - _e1404.y)), 0f);
                let _e1414 = (_e1409.xyz / vec3(max(0.000001f, _e1409.w)));
                let _e1420 = (vec4<f32>(_e1414.x, _e1414.y, _e1414.z, _e1409.w).xyz * _e1409.w);
                let _e1426 = (_e1228 * 0.85714287f);
                let _e1427 = sin(_e1426);
                let _e1428 = cos(_e1426);
                let _e1443 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1428) - (_e199.y * _e1427)), ((_e199.y * _e1428) + (_e199.x * _e1427))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1448 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1443.x, (1f - _e1443.y)), 0f);
                let _e1453 = (_e1448.xyz / vec3(max(0.000001f, _e1448.w)));
                let _e1459 = (vec4<f32>(_e1453.x, _e1453.y, _e1453.z, _e1448.w).xyz * _e1448.w);
                let _e1465 = sin(_e1228);
                let _e1466 = cos(_e1228);
                let _e1481 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>(((_e199.x * _e1466) - (_e199.y * _e1465)), ((_e199.y * _e1466) + (_e199.x * _e1465))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1486 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1481.x, (1f - _e1481.y)), 0f);
                let _e1491 = (_e1486.xyz / vec3(max(0.000001f, _e1486.w)));
                let _e1497 = (vec4<f32>(_e1491.x, _e1491.y, _e1491.z, _e1486.w).xyz * _e1486.w);
                let _e1503 = ((((((((_e1224 + vec4<f32>(_e1264.x, _e1264.y, _e1264.z, _e1253.w)) + vec4<f32>(_e1303.x, _e1303.y, _e1303.z, _e1292.w)) + vec4<f32>(_e1342.x, _e1342.y, _e1342.z, _e1331.w)) + vec4<f32>(_e1381.x, _e1381.y, _e1381.z, _e1370.w)) + vec4<f32>(_e1420.x, _e1420.y, _e1420.z, _e1409.w)) + vec4<f32>(_e1459.x, _e1459.y, _e1459.z, _e1448.w)) + vec4<f32>(_e1497.x, _e1497.y, _e1497.z, _e1486.w)) * 0.125f);
                let _e1508 = (_e1503.xyz / vec3(max(_e1503.w, 0.000001f)));
                let _e1514 = (vec4<f32>(_e1508.x, _e1508.y, _e1508.z, _e1503.w).xyz * _e1503.w);
                let _e1521 = mix(_e1224, vec4<f32>(_e1514.x, _e1514.y, _e1514.z, _e1503.w), vec4(clamp(_e271, 0f, 1f)));
                let _e1526 = (_e1521.xyz / vec3(max(_e1521.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1526.x, _e1526.y, _e1526.z, _e1521.w);
                break;
            }
            if (_e277 == 114i) {
                let _e1549 = _e185.xyz;
                let _e1551 = (dot(vec3<f32>(0.2126f, 0.7152f, 0.0722f), _e1549) * 0.52f);
                let _e1560 = fract((vec2<f32>(floor((((atan2(_e199.y, (_e199.x + 0.00001f)) * 0.15915494f) + 0.5f) * 286f)), _e230).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e1565 = (_e1560 + vec3(dot(_e1560, (_e1560.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e1571 = fract(((_e1565.x + _e1565.y) * _e1565.z));
                let _e1591 = mix(_e1549, clamp(mix(_e1549, mix(mix(_e1549, ((_e1549 * 0.49f) + vec3((0.56f * (1f - smoothstep(_e1551, (_e1551 + 0.05f), length((fract((vec2<f32>(((_e199.x * 0.7960838f) - (_e199.y * 0.6051864f)), ((_e199.y * 0.7960838f) + (_e199.x * 0.6051864f))) * mix(56f, 142f, _e209))) - vec2<f32>(0.5f, 0.5f)))))))), vec3<f32>(0.7f, 0.7f, 0.7f)), (_e1549 * 0.095f), vec3(smoothstep((0.1f + (_e1571 * 0.46f)), (0.25f + (_e1571 * 0.6f)), _e200))), vec3(_e267)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e271, 0f, 1f)));
                phi_2129_ = vec4<f32>(_e1591.x, _e1591.y, _e1591.z, _e176.w);
                break;
            }
            if (_e277 == 115i) {
                let _e1603 = max(0f, (1f - abs(((_e264 - (0.2f + (0.42f * _e209))) * 6.25f))));
                let _e1607 = (_e206 * (_e266 + ((0.57f * _e1603) * _e1603)));
                let _e1623 = (vec2<f32>(1f, 1f) - abs(((fract((((_e193 + (_e198 * vec2<f32>((1f + (0.42f * _e1607)), (1f - (0.19f * _e1607))))) + vec2<f32>(0f, (0.05f * _e1607))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1628 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1623.x, (1f - _e1623.y)), 0f);
                let _e1633 = (_e1628.xyz / vec3(max(0.000001f, _e1628.w)));
                let _e1639 = (_e185.xyz * _e176.w);
                let _e1645 = (vec4<f32>(_e1633.x, _e1633.y, _e1633.z, _e1628.w).xyz * _e1628.w);
                let _e1652 = mix(vec4<f32>(_e1639.x, _e1639.y, _e1639.z, _e176.w), vec4<f32>(_e1645.x, _e1645.y, _e1645.z, _e1628.w), vec4(clamp(_e271, 0f, 1f)));
                let _e1657 = (_e1652.xyz / vec3(max(_e1652.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1657.x, _e1657.y, _e1657.z, _e1652.w);
                break;
            }
            if (_e277 == 116i) {
                let _e1667 = floor((_e199 * (3f + round((13f * _e209)))));
                let _e1678 = fract((_e1667.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e1683 = (_e1678 + vec3(dot(_e1678, (_e1678.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e1701 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + ((_e199 + ((((((fract((_e1667.yx * 0.5f)) * 4f) - vec2<f32>(1f, 1f)) * vec2<f32>(1f, 0.66f)) * _e262) * _e267) * (0.05f + (0.28f * fract(((_e1683.x + _e1683.y) * _e1683.z)))))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1706 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1701.x, (1f - _e1701.y)), 0f);
                let _e1711 = (_e1706.xyz / vec3(max(0.000001f, _e1706.w)));
                let _e1717 = (_e185.xyz * _e176.w);
                let _e1723 = (vec4<f32>(_e1711.x, _e1711.y, _e1711.z, _e1706.w).xyz * _e1706.w);
                let _e1730 = mix(vec4<f32>(_e1717.x, _e1717.y, _e1717.z, _e176.w), vec4<f32>(_e1723.x, _e1723.y, _e1723.z, _e1706.w), vec4(clamp(_e271, 0f, 1f)));
                let _e1735 = (_e1730.xyz / vec3(max(_e1730.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1735.x, _e1735.y, _e1735.z, _e1730.w);
                break;
            }
            if (_e277 == 117i) {
                let _e1751 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (_e198 / vec2((1f + (0.2f * _e267))))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1756 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1751.x, (1f - _e1751.y)), 0f);
                let _e1761 = (_e1756.xyz / vec3(max(0.000001f, _e1756.w)));
                let _e1776 = (_e185.xyz * _e176.w);
                let _e1782 = ((vec4<f32>(_e1761.x, _e1761.y, _e1761.z, _e1756.w).xyz * mix(0.065f, 1f, smoothstep(0f, 0.004f, (min(_e170.y, _e174) - ((0.065f + (0.26f * _e209)) * _e267))))).xyz * _e1756.w);
                let _e1789 = mix(vec4<f32>(_e1776.x, _e1776.y, _e1776.z, _e176.w), vec4<f32>(_e1782.x, _e1782.y, _e1782.z, _e1756.w), vec4(clamp(_e271, 0f, 1f)));
                let _e1794 = (_e1789.xyz / vec3(max(_e1789.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1794.x, _e1794.y, _e1794.z, _e1789.w);
                break;
            }
            if (_e277 == 118i) {
                let _e1800 = (_e170.x * 3f);
                let _e1802 = (floor(_e1800) - 1f);
                let _e1808 = (_e193 + (vec2<f32>((fract(_e1800) - 0.5f), (_e170.y - _e192)) * vec2<f32>(0.46f, 0.92f)));
                let _e1823 = (vec2<f32>(1f, 1f) - abs(((fract((vec2<f32>(_e1808.x, (_e1808.y + ((((_e1802 * _e267) * 0.38f) * _e262) * _e209))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1828 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1823.x, (1f - _e1823.y)), 0f);
                let _e1833 = (_e1828.xyz / vec3(max(0.000001f, _e1828.w)));
                let _e1847 = (_e185.xyz * _e176.w);
                let _e1853 = ((vec4<f32>(_e1833.x, _e1833.y, _e1833.z, _e1828.w).xyz * (1f - (0.2f * abs(_e1802)))).xyz * _e1828.w);
                let _e1860 = mix(vec4<f32>(_e1847.x, _e1847.y, _e1847.z, _e176.w), vec4<f32>(_e1853.x, _e1853.y, _e1853.z, _e1828.w), vec4(clamp((clamp((_e267 * 1.66f), 0f, 1f) * _e271), 0f, 1f)));
                let _e1865 = (_e1860.xyz / vec3(max(_e1860.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1865.x, _e1865.y, _e1865.z, _e1860.w);
                break;
            }
            if (_e277 == 119i) {
                let _e1874 = (6.2831855f / (3f + round((9f * _e209))));
                let _e1887 = ((abs((fract(((atan2(_e199.y, (_e199.x + 0.000001f)) / _e1874) + 0.5f)) - 0.5f)) * _e1874) + ((_e267 * _e262) * 0.8f));
                let _e1900 = (vec2<f32>(1f, 1f) - abs(((fract(((_e193 + (vec2<f32>((_e200 * cos(_e1887)), (_e200 * sin(_e1887))) / _e197)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e1905 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1900.x, (1f - _e1900.y)), 0f);
                let _e1910 = (_e1905.xyz / vec3(max(0.000001f, _e1905.w)));
                let _e1919 = (_e185.xyz * _e176.w);
                let _e1925 = (vec4<f32>(_e1910.x, _e1910.y, _e1910.z, _e1905.w).xyz * _e1905.w);
                let _e1932 = mix(vec4<f32>(_e1919.x, _e1919.y, _e1919.z, _e176.w), vec4<f32>(_e1925.x, _e1925.y, _e1925.z, _e1905.w), vec4(clamp((_e271 * clamp((_e267 * 1.5f), 0f, 1f)), 0f, 1f)));
                let _e1937 = (_e1932.xyz / vec3(max(_e1932.w, 0.000001f)));
                phi_2129_ = vec4<f32>(_e1937.x, _e1937.y, _e1937.z, _e1932.w);
                break;
            }
            let _e1955 = fract((vec2<f32>(floor((((atan2(_e199.y, (_e199.x + 0.00001f)) * 0.15915494f) + 0.5f) * (145f + (_e209 * 460f)))), _e230).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
            let _e1960 = (_e1955 + vec3(dot(_e1955, (_e1955.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
            let _e1970 = ((0.13f + (fract(((_e1960.x + _e1960.y) * _e1960.z)) * 0.72f)) + (_e264 * 0.3f));
            let _e1973 = _e185.xyz;
            let _e1981 = mix(_e1973, clamp((_e1973 + (((vec3<f32>(0.58f, 0.9f, 1f) * smoothstep(_e1970, (_e1970 + 0.23f), _e200)) * _e267) * 0.78f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e271, 0f, 1f)));
            phi_2129_ = vec4<f32>(_e1981.x, _e1981.y, _e1981.z, _e176.w);
            break;
        }
    }
    let _e1987 = phi_2129_;
    let _e1990 = (_e1987.xyz * _e1987.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e1990.x, _e1990.y, _e1990.z, _e1987.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
