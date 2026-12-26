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
    var phi_1680_: vec3<f32>;
    var phi_1681_: vec3<f32>;
    var local: vec3<f32>;
    var phi_1692_: vec4<f32>;
    var local_1: vec3<f32>;

    let _e146 = global;
    let _e150 = Controls._Size[1i];
    let _e159 = Controls._Size;
    let _e160 = _e159.xy;
    let _e161 = (vec4<f32>(_e146.x, (_e150 - _e146.y), _e146.z, _e146.w).xy / _e160);
    switch bitcast<i32>(0u) {
        default: {
            let _e166 = Controls._Size[2i];
            let _e167 = vec2<f32>(_e166, 1f);
            let _e168 = ((_e161 * 1080f) * _e167);
            let _e173 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e161.x, (1f - _e161.y)), 0f);
            let _e178 = (_e173.xyz / vec3(max(0.000001f, _e173.w)));
            let _e184 = Controls._A;
            let _e186 = Controls._B;
            let _e187 = vec4<f32>(_e178.x, _e178.y, _e178.z, _e173.w).xyz;
            let _e191 = Controls.Clock[0i];
            let _e194 = ((_e184.w * _e191) + _e186.x);
            let _e197 = Controls.Clock[2i];
            let _e198 = i32(_e197);
            if (_e198 == 32i) {
                let _e207 = vec2<f32>((_e194 * 12f), (_e161.y * 97f));
                let _e209 = vec2<i32>(floor(_e207));
                let _e210 = fract(_e207);
                let _e214 = ((_e210 * _e210) * (vec2<f32>(3f, 3f) - (_e210 * 2f)));
                let _e224 = Controls._C[3i];
                let _e226 = (u32(_e224) * 2246822507u);
                let _e227 = (((bitcast<u32>(_e209.x) * 1367130551u) ^ (bitcast<u32>(_e209.y) * 2654435769u)) ^ _e226);
                let _e231 = ((_e227 ^ (_e227 >> bitcast<u32>(16u))) * 2146121005u);
                let _e235 = ((_e231 ^ (_e231 >> bitcast<u32>(15u))) * 2221713035u);
                let _e243 = (_e209 + vec2<i32>(1i, 0i));
                let _e251 = (((bitcast<u32>(_e243.x) * 1367130551u) ^ (bitcast<u32>(_e243.y) * 2654435769u)) ^ _e226);
                let _e255 = ((_e251 ^ (_e251 >> bitcast<u32>(16u))) * 2146121005u);
                let _e259 = ((_e255 ^ (_e255 >> bitcast<u32>(15u))) * 2221713035u);
                let _e269 = (_e209 + vec2<i32>(0i, 1i));
                let _e277 = (((bitcast<u32>(_e269.x) * 1367130551u) ^ (bitcast<u32>(_e269.y) * 2654435769u)) ^ _e226);
                let _e281 = ((_e277 ^ (_e277 >> bitcast<u32>(16u))) * 2146121005u);
                let _e285 = ((_e281 ^ (_e281 >> bitcast<u32>(15u))) * 2221713035u);
                let _e293 = (_e209 + vec2<i32>(1i, 1i));
                let _e301 = (((bitcast<u32>(_e293.x) * 1367130551u) ^ (bitcast<u32>(_e293.y) * 2654435769u)) ^ _e226);
                let _e305 = ((_e301 ^ (_e301 >> bitcast<u32>(16u))) * 2146121005u);
                let _e309 = ((_e305 ^ (_e305 >> bitcast<u32>(15u))) * 2221713035u);
                let _e334 = (_e150 * 0.0009259259f);
                let _e336 = (_e161 + ((vec2<f32>((((((sin(((_e161.y * 20f) + (_e194 * 4f))) * 0.32f) + mix(mix((f32(((_e235 ^ (_e235 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e259 ^ (_e259 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e214.x), mix((f32(((_e285 ^ (_e285 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e309 ^ (_e309 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e214.x), _e214.y)) - 0.49f) + (1.2f * exp((abs((fract((_e194 * 0.3f)) - _e161.y)) * -39f)))) * _e184.y), 0f) / _e160) * _e334));
                let _e342 = (vec2<f32>(1f, 1f) - abs(((fract((_e336 * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e347 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e342.x, (1f - _e342.y)), 0f);
                let _e357 = ((vec2<f32>(_e184.z, 0f) / _e160) * _e334);
                let _e364 = (vec2<f32>(1f, 1f) - abs(((fract(((_e336 + _e357) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e369 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e364.x, (1f - _e364.y)), 0f);
                let _e382 = (vec2<f32>(1f, 1f) - abs(((fract(((_e336 - _e357) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                let _e387 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e382.x, (1f - _e382.y)), 0f);
                let _e404 = fract(((floor((_e168 * 0.58f)) + vec2(floor((_e194 * 24f)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                let _e409 = (_e404 + vec3(dot(_e404, (_e404.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                let _e422 = (_e187 * _e173.w);
                let _e428 = ((vec3<f32>((_e369.xyz / vec3(max(0.000001f, _e369.w))).x, (_e347.xyz / vec3(max(0.000001f, _e347.w))).y, (_e387.xyz / vec3(max(0.000001f, _e387.w))).z).xyz + vec3((_e186.y * (fract(((_e409.x + _e409.y) * _e409.z)) - 0.5f)))).xyz * _e347.w);
                let _e435 = mix(vec4<f32>(_e422.x, _e422.y, _e422.z, _e173.w), vec4<f32>(_e428.x, _e428.y, _e428.z, _e347.w), vec4(clamp(_e184.x, 0f, 1f)));
                let _e440 = (_e435.xyz / vec3(max(_e435.w, 0.000001f)));
                phi_1692_ = vec4<f32>(_e440.x, _e440.y, _e440.z, _e435.w);
                break;
            } else {
                if (_e198 == 33i) {
                    let _e446 = (_e161 - vec2<f32>(0.5f, 0.5f));
                    let _e447 = _e446.yx;
                    let _e453 = (_e446 * (vec2<f32>(1f, 1f) + (((_e447 * _e184.y) * _e447) * 3f)));
                    let _e454 = (vec2<f32>(0.5f, 0.5f) + _e453);
                    let _e459 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e454.x, (1f - _e454.y)), 0f);
                    let _e464 = (_e459.xyz / vec3(max(0.000001f, _e459.w)));
                    let _e471 = (_e168 / vec2(max(1f, _e184.w)));
                    let _e493 = abs(_e453);
                    let _e502 = (_e187 * _e173.w);
                    let _e508 = (((vec4<f32>(_e464.x, _e464.y, _e464.z, _e459.w).xyz * mix(vec3<f32>(1f, 1f, 1f), (((vec3<f32>(0.45f, 0.45f, 0.45f) + ((vec3<f32>(0.52f, 0.52f, 0.52f) + (cos(((vec3(_e471.x) + vec3<f32>(0f, 0.66667f, 0.33333f)) * 6.2831855f)) * 0.48f)) * 0.55f)) * (0.64f + (0.36f * cos((6.2831855f * _e471.y))))) * 1.53f), vec3(_e184.z))).xyz * (1f - smoothstep(0.484f, 0.503f, max(_e493.x, _e493.y)))).xyz * _e459.w);
                    let _e515 = mix(vec4<f32>(_e502.x, _e502.y, _e502.z, _e173.w), vec4<f32>(_e508.x, _e508.y, _e508.z, _e459.w), vec4(clamp(_e184.x, 0f, 1f)));
                    let _e520 = (_e515.xyz / vec3(max(_e515.w, 0.000001f)));
                    phi_1692_ = vec4<f32>(_e520.x, _e520.y, _e520.z, _e515.w);
                    break;
                } else {
                    if (_e198 == 34i) {
                        let _e527 = floor((_e194 * 11f));
                        let _e528 = vec2(_e527);
                        let _e531 = fract((_e528.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                        let _e536 = (_e531 + vec3(dot(_e531, (_e531.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                        let _e546 = floor(((_e161.y + fract(((_e536.x + _e536.y) * _e536.z))) * _e186.y));
                        let _e550 = fract((vec2<f32>(_e546, _e527).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                        let _e555 = (_e550 + vec3(dot(_e550, (_e550.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                        let _e564 = step((1f - _e184.z), fract(((_e555.x + _e555.y) * _e555.z)));
                        let _e569 = fract((vec2<f32>(_e527, _e546).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                        let _e574 = (_e569 + vec3(dot(_e569, (_e569.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                        let _e584 = (((_e184.y * (fract(((_e574.x + _e574.y) * _e574.z)) - 0.5f)) * 2f) * _e564);
                        let _e587 = (_e150 * 0.0009259259f);
                        let _e589 = (_e161 + ((vec2<f32>(_e584, 0f) / _e160) * _e587));
                        let _e590 = fract(_e589);
                        let _e595 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e590.x, (1f - _e590.y)), 0f);
                        let _e600 = (_e595.xyz / vec3(max(0.000001f, _e595.w)));
                        let _e603 = vec4<f32>(f32(), _e600.y, _e600.z, _e595.w);
                        let _e609 = fract((_e589 + ((vec2<f32>((_e584 * 0.34f), 0f) / _e160) * _e587)));
                        let _e614 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e609.x, (1f - _e609.y)), 0f);
                        let _e631 = fract(((floor((_e589 * vec2<f32>(17f, 4f))) + _e528).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                        let _e636 = (_e631 + vec3(dot(_e631, (_e631.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                        let _e650 = (_e187 * _e173.w);
                        let _e656 = ((vec4<f32>((_e614.xyz / vec3(max(0.000001f, _e614.w))).x, _e603.y, _e603.z, _e603.w).xyz + vec3(((_e564 * (fract(((_e636.x + _e636.y) * _e636.z)) - 0.5f)) * 0.19f))).xyz * _e595.w);
                        let _e663 = mix(vec4<f32>(_e650.x, _e650.y, _e650.z, _e173.w), vec4<f32>(_e656.x, _e656.y, _e656.z, _e595.w), vec4(clamp(_e184.x, 0f, 1f)));
                        let _e668 = (_e663.xyz / vec3(max(_e663.w, 0.000001f)));
                        phi_1692_ = vec4<f32>(_e668.x, _e668.y, _e668.z, _e663.w);
                        break;
                    } else {
                        if (_e198 == 35i) {
                            let _e680 = exp(((fract((_e161.y - (0.26f * _e194))) * -4f) / _e184.y));
                            let _e684 = vec2<f32>(_e168.y, (_e194 * 8f));
                            let _e686 = vec2<i32>(floor(_e684));
                            let _e687 = fract(_e684);
                            let _e691 = ((_e687 * _e687) * (vec2<f32>(3f, 3f) - (_e687 * 2f)));
                            let _e701 = Controls._C[3i];
                            let _e703 = (u32(_e701) * 2246822507u);
                            let _e704 = (((bitcast<u32>(_e686.x) * 1367130551u) ^ (bitcast<u32>(_e686.y) * 2654435769u)) ^ _e703);
                            let _e708 = ((_e704 ^ (_e704 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e712 = ((_e708 ^ (_e708 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e720 = (_e686 + vec2<i32>(1i, 0i));
                            let _e728 = (((bitcast<u32>(_e720.x) * 1367130551u) ^ (bitcast<u32>(_e720.y) * 2654435769u)) ^ _e703);
                            let _e732 = ((_e728 ^ (_e728 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e736 = ((_e732 ^ (_e732 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e746 = (_e686 + vec2<i32>(0i, 1i));
                            let _e754 = (((bitcast<u32>(_e746.x) * 1367130551u) ^ (bitcast<u32>(_e746.y) * 2654435769u)) ^ _e703);
                            let _e758 = ((_e754 ^ (_e754 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e762 = ((_e758 ^ (_e758 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e770 = (_e686 + vec2<i32>(1i, 1i));
                            let _e778 = (((bitcast<u32>(_e770.x) * 1367130551u) ^ (bitcast<u32>(_e770.y) * 2654435769u)) ^ _e703);
                            let _e782 = ((_e778 ^ (_e778 >> bitcast<u32>(16u))) * 2146121005u);
                            let _e786 = ((_e782 ^ (_e782 >> bitcast<u32>(15u))) * 2221713035u);
                            let _e802 = fract((_e161 + vec2<f32>(((0.08f * _e680) * mix(mix((f32(((_e712 ^ (_e712 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e736 ^ (_e736 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e691.x), mix((f32(((_e762 ^ (_e762 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e786 ^ (_e786 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e691.x), _e691.y)), (_e184.z * _e194))));
                            let _e807 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e802.x, (1f - _e802.y)), 0f);
                            let _e812 = (_e807.xyz / vec3(max(0.000001f, _e807.w)));
                            let _e824 = fract(((floor(_e168) + vec2(floor((24f * _e194)))).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                            let _e829 = (_e824 + vec3(dot(_e824, (_e824.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                            let _e842 = (_e187 * _e173.w);
                            let _e848 = ((vec4<f32>(_e812.x, _e812.y, _e812.z, _e807.w).xyz + vec3((_e680 * (fract(((_e829.x + _e829.y) * _e829.z)) - 0.5f)))).xyz * _e807.w);
                            let _e855 = mix(vec4<f32>(_e842.x, _e842.y, _e842.z, _e173.w), vec4<f32>(_e848.x, _e848.y, _e848.z, _e807.w), vec4(clamp(_e184.x, 0f, 1f)));
                            let _e860 = (_e855.xyz / vec3(max(_e855.w, 0.000001f)));
                            phi_1692_ = vec4<f32>(_e860.x, _e860.y, _e860.z, _e855.w);
                            break;
                        } else {
                            if (_e198 == 36i) {
                                let _e867 = radians(_e184.z);
                                let _e876 = (((vec2<f32>(cos(_e867), -(sin(_e867))) * _e184.y) / _e160) * (_e150 * 0.0009259259f));
                                let _e877 = (_e161 + _e876);
                                let _e882 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e877.x, (1f - _e877.y)), 0f);
                                let _e891 = (_e161 + (_e876.yx * vec2<f32>(-1f, 1f)));
                                let _e896 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e891.x, (1f - _e891.y)), 0f);
                                let _e903 = (_e161 - _e876);
                                let _e908 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e903.x, (1f - _e903.y)), 0f);
                                phi_1681_ = (((vec3<f32>((_e882.xyz / vec3(max(0.000001f, _e882.w))).x, (_e896.xyz / vec3(max(0.000001f, _e896.w))).y, (_e908.xyz / vec3(max(0.000001f, _e908.w))).z) - vec3<f32>(0.5f, 0.5f, 0.5f)) * _e184.w) + vec3<f32>(0.5f, 0.5f, 0.5f));
                            } else {
                                if (_e198 == 37i) {
                                    let _e922 = vec2<f32>(floor((_e194 * 17f)), 3f);
                                    let _e925 = fract((_e922.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e930 = (_e925 + vec3(dot(_e925, (_e925.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e939 = fract((_e922.yxy * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e944 = (_e939 + vec3(dot(_e939, (_e939.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e967 = (vec2<f32>(1f, 1f) - abs(((fract((((vec2<f32>(0.5f, 0.5f) + ((_e161 - vec2<f32>(0.5f, 0.5f)) * 0.977f)) + ((((vec2<f32>(fract(((_e930.x + _e930.y) * _e930.z)), fract(((_e944.x + _e944.y) * _e944.z))) - vec2<f32>(0.5f, 0.5f)) * _e184.y) / _e160) * (_e150 * 0.0009259259f))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e972 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e967.x, (1f - _e967.y)), 0f);
                                    let _e977 = (_e972.xyz / vec3(max(0.000001f, _e972.w)));
                                    let _e987 = fract(((floor((_e168 * 0.18f)) + _e922).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e992 = (_e987 + vec3(dot(_e987, (_e987.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e1003 = fract((floor((_e922 * 0.14f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e1008 = (_e1003 + vec3(dot(_e1003, (_e1003.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e1029 = fract(((_e922 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e1034 = (_e1029 + vec3(dot(_e1029, (_e1029.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e1053 = (_e187 * _e173.w);
                                    let _e1059 = (((vec4<f32>(_e977.x, _e977.y, _e977.z, _e972.w).xyz * (1f + (_e186.y * (fract(((_e1034.x + _e1034.y) * _e1034.z)) - 0.5f)))) + vec3((_e184.z * (0.6f * (step(0.998f, fract(((_e992.x + _e992.y) * _e992.z))) + (1f - smoothstep(0f, 0.0019f, abs((_e161.x - fract((fract(((_e1008.x + _e1008.y) * _e1008.z)) + (0.014f * sin((25f * _e194)))))))))))))).xyz * _e972.w);
                                    let _e1066 = mix(vec4<f32>(_e1053.x, _e1053.y, _e1053.z, _e173.w), vec4<f32>(_e1059.x, _e1059.y, _e1059.z, _e972.w), vec4(clamp(_e184.x, 0f, 1f)));
                                    let _e1071 = (_e1066.xyz / vec3(max(_e1066.w, 0.000001f)));
                                    phi_1692_ = vec4<f32>(_e1071.x, _e1071.y, _e1071.z, _e1066.w);
                                    break;
                                } else {
                                    if (_e198 == 38i) {
                                        let _e1080 = vec2<f32>((_e161.x * 13f), _e194);
                                        let _e1082 = vec2<i32>(floor(_e1080));
                                        let _e1083 = fract(_e1080);
                                        let _e1087 = ((_e1083 * _e1083) * (vec2<f32>(3f, 3f) - (_e1083 * 2f)));
                                        let _e1097 = Controls._C[3i];
                                        let _e1099 = (u32(_e1097) * 2246822507u);
                                        let _e1100 = (((bitcast<u32>(_e1082.x) * 1367130551u) ^ (bitcast<u32>(_e1082.y) * 2654435769u)) ^ _e1099);
                                        let _e1104 = ((_e1100 ^ (_e1100 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1108 = ((_e1104 ^ (_e1104 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1116 = (_e1082 + vec2<i32>(1i, 0i));
                                        let _e1124 = (((bitcast<u32>(_e1116.x) * 1367130551u) ^ (bitcast<u32>(_e1116.y) * 2654435769u)) ^ _e1099);
                                        let _e1128 = ((_e1124 ^ (_e1124 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1132 = ((_e1128 ^ (_e1128 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1142 = (_e1082 + vec2<i32>(0i, 1i));
                                        let _e1150 = (((bitcast<u32>(_e1142.x) * 1367130551u) ^ (bitcast<u32>(_e1142.y) * 2654435769u)) ^ _e1099);
                                        let _e1154 = ((_e1150 ^ (_e1150 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1158 = ((_e1154 ^ (_e1154 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1166 = (_e1082 + vec2<i32>(1i, 1i));
                                        let _e1174 = (((bitcast<u32>(_e1166.x) * 1367130551u) ^ (bitcast<u32>(_e1166.y) * 2654435769u)) ^ _e1099);
                                        let _e1178 = ((_e1174 ^ (_e1174 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1182 = ((_e1178 ^ (_e1178 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1195 = vec2<f32>((_e168.x * 0.28f), _e194);
                                        let _e1197 = vec2<i32>(floor(_e1195));
                                        let _e1198 = fract(_e1195);
                                        let _e1202 = ((_e1198 * _e1198) * (vec2<f32>(3f, 3f) - (_e1198 * 2f)));
                                        let _e1210 = (((bitcast<u32>(_e1197.x) * 1367130551u) ^ (bitcast<u32>(_e1197.y) * 2654435769u)) ^ _e1099);
                                        let _e1214 = ((_e1210 ^ (_e1210 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1218 = ((_e1214 ^ (_e1214 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1226 = (_e1197 + vec2<i32>(1i, 0i));
                                        let _e1234 = (((bitcast<u32>(_e1226.x) * 1367130551u) ^ (bitcast<u32>(_e1226.y) * 2654435769u)) ^ _e1099);
                                        let _e1238 = ((_e1234 ^ (_e1234 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1242 = ((_e1238 ^ (_e1238 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1252 = (_e1197 + vec2<i32>(0i, 1i));
                                        let _e1260 = (((bitcast<u32>(_e1252.x) * 1367130551u) ^ (bitcast<u32>(_e1252.y) * 2654435769u)) ^ _e1099);
                                        let _e1264 = ((_e1260 ^ (_e1260 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1268 = ((_e1264 ^ (_e1264 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1276 = (_e1197 + vec2<i32>(1i, 1i));
                                        let _e1284 = (((bitcast<u32>(_e1276.x) * 1367130551u) ^ (bitcast<u32>(_e1276.y) * 2654435769u)) ^ _e1099);
                                        let _e1288 = ((_e1284 ^ (_e1284 >> bitcast<u32>(16u))) * 2146121005u);
                                        let _e1292 = ((_e1288 ^ (_e1288 >> bitcast<u32>(15u))) * 2221713035u);
                                        let _e1308 = (_e161.y - (_e184.y + (_e186.y * ((mix(mix((f32(((_e1108 ^ (_e1108 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1132 ^ (_e1132 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1087.x), mix((f32(((_e1158 ^ (_e1158 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1182 ^ (_e1182 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1087.x), _e1087.y) + (0.18f * mix(mix((f32(((_e1218 ^ (_e1218 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1242 ^ (_e1242 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1202.x), mix((f32(((_e1268 ^ (_e1268 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1292 ^ (_e1292 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1202.x), _e1202.y))) - 0.59f))));
                                        let _e1324 = (vec2<f32>(1f, 1f) - abs(((fract(((_e161 + ((vec2<f32>((f32(i32(sign(_e1308))) * _e184.z), 0f) / _e160) * (_e150 * 0.0009259259f))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                        let _e1329 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1324.x, (1f - _e1324.y)), 0f);
                                        let _e1334 = (_e1329.xyz / vec3(max(0.000001f, _e1329.w)));
                                        let _e1342 = fract((_e168.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                        let _e1347 = (_e1342 + vec3(dot(_e1342, (_e1342.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                        let _e1362 = (_e187 * _e173.w);
                                        let _e1368 = (mix(vec4<f32>(_e1334.x, _e1334.y, _e1334.z, _e1329.w).xyz, vec3<f32>(1f, 0.96f, 0.89f), vec3((1f - smoothstep(0.002f, (0.005f + (fract(((_e1347.x + _e1347.y) * _e1347.z)) * 0.011f)), abs(_e1308))))).xyz * _e1329.w);
                                        let _e1375 = mix(vec4<f32>(_e1362.x, _e1362.y, _e1362.z, _e173.w), vec4<f32>(_e1368.x, _e1368.y, _e1368.z, _e1329.w), vec4(clamp(_e184.x, 0f, 1f)));
                                        let _e1380 = (_e1375.xyz / vec3(max(_e1375.w, 0.000001f)));
                                        phi_1692_ = vec4<f32>(_e1380.x, _e1380.y, _e1380.z, _e1375.w);
                                        break;
                                    } else {
                                        if (_e198 == 39i) {
                                            let _e1389 = floor((_e168 / vec2(_e184.y)));
                                            let _e1390 = (_e1389 * 0.5f);
                                            let _e1392 = (fract(_e1390) * 2f);
                                            let _e1396 = (fract((floor(_e1390) * 0.5f)) * 2f);
                                            let _e1416 = (((_e1389 + vec2<f32>(0.5f, 0.5f)) * _e184.y) / (_e167 * 1080f));
                                            let _e1421 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1416.x, (1f - _e1416.y)), 0f);
                                            let _e1426 = (_e1421.xyz / vec3(max(0.000001f, _e1421.w)));
                                            let _e1431 = vec4<f32>(_e1426.x, _e1426.y, _e1426.z, _e1421.w).xyz;
                                            let _e1437 = (_e184.z - 1f);
                                            phi_1680_ = (floor(((mix(vec3(dot(_e1431, vec3<f32>(0.2126f, 0.7152f, 0.0722f))), _e1431, vec3(_e184.w)) * _e1437) + vec3(((((4f * ((2f * abs((_e1392.x - _e1392.y))) + _e1392.y)) + ((2f * abs((_e1396.x - _e1396.y))) + _e1396.y)) + 0.5f) * 0.0625f)))) / vec3(_e1437));
                                        } else {
                                            if (_e198 == 40i) {
                                            } else {
                                                let _e1469 = radians(_e184.z);
                                                let _e1478 = (((vec2<f32>(cos(_e1469), -(sin(_e1469))) * _e184.y) / _e160) * (_e150 * 0.0009259259f));
                                                let _e1479 = (_e187 * _e173.w);
                                                let _e1483 = vec4<f32>(_e1479.x, _e1479.y, _e1479.z, _e173.w);
                                                let _e1486 = (_e161 - (_e1478 * 1f));
                                                let _e1491 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1486.x, (1f - _e1486.y)), 0f);
                                                let _e1496 = (_e1491.xyz / vec3(max(0.000001f, _e1491.w)));
                                                let _e1502 = (vec4<f32>(_e1496.x, _e1496.y, _e1496.z, _e1491.w).xyz * _e1491.w);
                                                let _e1510 = (_e184.w * _e184.w);
                                                let _e1513 = (_e161 - (_e1478 * 2f));
                                                let _e1518 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1513.x, (1f - _e1513.y)), 0f);
                                                let _e1523 = (_e1518.xyz / vec3(max(0.000001f, _e1518.w)));
                                                let _e1529 = (vec4<f32>(_e1523.x, _e1523.y, _e1523.z, _e1518.w).xyz * _e1518.w);
                                                let _e1537 = (_e1510 * _e184.w);
                                                let _e1540 = (_e161 - (_e1478 * 3f));
                                                let _e1545 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1540.x, (1f - _e1540.y)), 0f);
                                                let _e1550 = (_e1545.xyz / vec3(max(0.000001f, _e1545.w)));
                                                let _e1556 = (vec4<f32>(_e1550.x, _e1550.y, _e1550.z, _e1545.w).xyz * _e1545.w);
                                                let _e1564 = (_e1537 * _e184.w);
                                                let _e1567 = (_e161 - (_e1478 * 4f));
                                                let _e1572 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1567.x, (1f - _e1567.y)), 0f);
                                                let _e1577 = (_e1572.xyz / vec3(max(0.000001f, _e1572.w)));
                                                let _e1583 = (vec4<f32>(_e1577.x, _e1577.y, _e1577.z, _e1572.w).xyz * _e1572.w);
                                                let _e1591 = (_e1564 * _e184.w);
                                                let _e1594 = (_e161 - (_e1478 * 5f));
                                                let _e1599 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1594.x, (1f - _e1594.y)), 0f);
                                                let _e1604 = (_e1599.xyz / vec3(max(0.000001f, _e1599.w)));
                                                let _e1610 = (vec4<f32>(_e1604.x, _e1604.y, _e1604.z, _e1599.w).xyz * _e1599.w);
                                                let _e1619 = ((((((_e1483 + ((vec4<f32>(_e1502.x, _e1502.y, _e1502.z, _e1491.w) * _e184.w) * vec4<f32>(0.4484134f, 0.9602045f, 1.1965666f, 1f))) + ((vec4<f32>(_e1529.x, _e1529.y, _e1529.z, _e1518.w) * _e1510) * vec4<f32>(0.68037575f, 0.6163653f, 1.3084519f, 1f))) + ((vec4<f32>(_e1556.x, _e1556.y, _e1556.z, _e1545.w) * _e1537) * vec4<f32>(1.0309637f, 0.43153593f, 1.142706f, 1f))) + ((vec4<f32>(_e1583.x, _e1583.y, _e1583.z, _e1572.w) * _e1564) * vec4<f32>(1.2789892f, 0.5223266f, 0.8038988f, 1f))) + ((vec4<f32>(_e1610.x, _e1610.y, _e1610.z, _e1599.w) * _e1591) * vec4<f32>(1.2679716f, 0.8314571f, 0.50578564f, 1f))) / vec4((((((1f + _e184.w) + _e1510) + _e1537) + _e1564) + _e1591)));
                                                let _e1624 = (_e1619.xyz / vec3(max(_e1619.w, 0.000001f)));
                                                let _e1631 = (vec4<f32>(_e1624.x, _e1624.y, _e1624.z, _e1619.w).xyz * _e1619.w);
                                                let _e1638 = mix(_e1483, vec4<f32>(_e1631.x, _e1631.y, _e1631.z, _e1619.w), vec4(clamp(_e184.x, 0f, 1f)));
                                                let _e1643 = (_e1638.xyz / vec3(max(_e1638.w, 0.000001f)));
                                                phi_1692_ = vec4<f32>(_e1643.x, _e1643.y, _e1643.z, _e1638.w);
                                                break;
                                            }
                                            let _e1446 = min(_e161.x, (1f - _e161.x));
                                            phi_1680_ = mix(_e187, (vec3<f32>(0.017f, 0.017f, 0.017f) + (vec3<f32>(0.87f, 0.84f, 0.76f) * (1f - smoothstep(0.06f, 0.08f, length(max(vec2<f32>(0f, 0f), (abs((vec2<f32>((_e1446 / max(0.0001f, _e184.y)), fract(((_e161.y * _e184.z) - (3f * _e194)))) - vec2<f32>(0.5f, 0.5f))) - vec2<f32>(0.18f, 0.16f)))))))), vec3(step(_e1446, _e184.y)));
                                        }
                                        let _e1649 = phi_1680_;
                                        local_1 = _e1649;
                                    }
                                }
                                let _e1677 = local_1;
                                phi_1681_ = _e1677;
                            }
                            let _e1651 = phi_1681_;
                            local = _e1651;
                        }
                    }
                }
            }
            let _e1653 = local;
            let _e1657 = Controls._A[0i];
            let _e1660 = mix(_e187, clamp(_e1653, vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e1657, 0f, 1f)));
            phi_1692_ = vec4<f32>(_e1660.x, _e1660.y, _e1660.z, _e173.w);
            break;
        }
    }
    let _e1666 = phi_1692_;
    let _e1669 = (_e1666.xyz * _e1666.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e1669.x, _e1669.y, _e1669.z, _e1666.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
