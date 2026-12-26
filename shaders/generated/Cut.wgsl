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
@group(0) @binding(3) 
var _Other: texture_2d<f32>;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    var local: array<f32, 13>;
    var phi_639_: vec4<f32>;
    var phi_642_: vec4<f32>;
    var phi_644_: i32;
    var local_1: vec4<f32>;
    var local_2: vec4<f32>;
    var phi_1382_: vec4<f32>;
    var phi_1385_: i32;
    var local_3: vec4<f32>;
    var phi_1795_: f32;
    var phi_1809_: f32;
    var phi_1816_: f32;
    var phi_1822_: f32;
    var phi_1830_: f32;
    var phi_1840_: f32;
    var phi_2370_: vec4<f32>;
    var phi_2373_: i32;
    var local_4: vec4<f32>;
    var phi_3951_: vec4<f32>;
    var phi_3952_: vec4<f32>;
    var phi_3953_: vec4<f32>;
    var phi_3954_: vec4<f32>;
    var phi_3955_: vec4<f32>;
    var phi_3956_: vec4<f32>;
    var phi_3957_: f32;
    var phi_3958_: f32;
    var phi_3959_: f32;
    var phi_3960_: vec4<f32>;
    var phi_3961_: vec4<f32>;
    var phi_3962_: f32;
    var phi_3963_: vec4<f32>;
    var phi_3964_: vec4<f32>;
    var phi_3965_: f32;
    var phi_3966_: vec4<f32>;
    var phi_3967_: vec4<f32>;
    var phi_3968_: f32;
    var phi_3969_: vec4<f32>;
    var phi_3970_: vec4<f32>;
    var phi_3971_: f32;
    var phi_3972_: vec4<f32>;
    var phi_3973_: vec4<f32>;
    var phi_3974_: f32;
    var phi_3975_: vec4<f32>;
    var phi_3976_: vec4<f32>;
    var phi_3979_: vec4<f32>;
    var local_5: f32;
    var local_6: f32;
    var local_7: vec4<f32>;
    var local_8: vec4<f32>;

    let _e410 = global;
    let _e414 = Controls._Size[1i];
    let _e422 = vec4<f32>(_e410.x, (_e414 - _e410.y), _e410.z, _e410.w).xy;
    let _e423 = Controls._Size;
    let _e424 = _e423.xy;
    let _e425 = (_e422 / _e424);
    switch bitcast<i32>(0u) {
        default: {
            let _e429 = Controls._A[0i];
            let _e432 = (1f - _e425.y);
            let _e433 = vec2<f32>(_e425.x, _e432);
            let _e434 = textureSampleLevel(_Source, sampler_Source, _e433, 0f);
            let _e435 = textureSampleLevel(_Other, sampler_Source, _e433, 0f);
            let _e438 = Controls._A[2i];
            let _e439 = (_e438 > 0f);
            let _e442 = Controls._A[1i];
            let _e447 = Controls.Clock[2i];
            let _e448 = i32(_e447);
            let _e449 = (_e448 == 1i);
            let _e451 = (_e449 || (_e448 == 2i));
            if ((_e439 && (_e442 > 0f)) && _e451) {
                let _e453 = select(1f, 0f, _e449);
                let _e458 = (vec4<f32>(_e453, _e453, _e453, 1f) * max(_e434.w, _e435.w));
                let _e461 = vec4(_e429);
                phi_3979_ = select(mix(_e458, _e435, _e461), mix(_e434, _e458, _e461), vec4((_e434.w > 0f)));
                break;
            }
            if (_e429 <= 0f) {
                phi_3979_ = _e434;
                break;
            }
            if (_e429 >= 1f) {
                phi_3979_ = _e435;
                break;
            }
            let _e467 = (_e425 - vec2<f32>(0.5f, 0.5f));
            let _e470 = Controls._Size[0i];
            let _e473 = (_e424 / vec2(max(_e470, _e414)));
            let _e475 = (1f - _e429);
            let _e476 = ((4f * _e429) * _e475);
            if _e451 {
                let _e477 = select(1f, 0f, _e449);
                let _e483 = (vec4<f32>(_e477, _e477, _e477, 1f) * select(1f, max(_e434.w, _e435.w), _e439));
                if (_e442 == 0f) {
                    phi_3979_ = select(mix(_e483, _e435, vec4(smoothstep(0.515f, 1f, _e429))), mix(_e434, _e483, vec4(smoothstep(0f, 0.485f, _e429))), vec4((_e429 < 0.5f)));
                    break;
                }
                phi_3974_ = _e429;
                phi_3975_ = _e435;
                phi_3976_ = _e434;
            } else {
                if (_e448 == 3i) {
                    let _e495 = (_e429 * 1.1f);
                    phi_3971_ = (1f - smoothstep((_e495 - 0.1f), _e495, _e425.x));
                    phi_3972_ = _e435;
                    phi_3973_ = _e434;
                } else {
                    if (_e448 == 4i) {
                        let _e503 = (_e425 + vec2<f32>(_e429, 0f));
                        let _e508 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e503.x, (1f - _e503.y)), 0f);
                        let _e510 = (_e425 - vec2<f32>(_e475, 0f));
                        let _e515 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e510.x, (1f - _e510.y)), 0f);
                        phi_3979_ = select(_e515, _e508, vec4((_e425.x < _e475)));
                        break;
                    } else {
                        if (_e448 == 5i) {
                            let _e518 = (_e429 * 1.035f);
                            phi_3968_ = (1f - smoothstep((_e518 - 0.035f), _e518, (length((_e467 * _e473)) / length((_e473 * 0.5f)))));
                            phi_3969_ = _e435;
                            phi_3970_ = _e434;
                        } else {
                            if (_e448 == 6i) {
                                let _e533 = fract((floor(((_e425 * 240f) * _e473)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e538 = (_e533 + vec3(dot(_e533, (_e533.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e545 = (fract(((_e538.x + _e538.y) * _e538.z)) * 0.85f);
                                phi_3965_ = smoothstep(_e545, (_e545 + 0.15f), _e429);
                                phi_3966_ = _e435;
                                phi_3967_ = _e434;
                            } else {
                                if (_e448 == 7i) {
                                    let _e552 = (vec2<f32>(0.5f, 0.5f) + (_e467 * (1f - (0.5f * _e429))));
                                    let _e557 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e552.x, (1f - _e552.y)), 0f);
                                    let _e561 = (vec2<f32>(0.5f, 0.5f) + (_e467 * (1f + (0.4f * _e475))));
                                    let _e566 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e561.x, (1f - _e561.y)), 0f);
                                    phi_3962_ = smoothstep(0.15f, 0.85f, _e429);
                                    phi_3963_ = _e566;
                                    phi_3964_ = _e557;
                                } else {
                                    if (_e448 == 8i) {
                                        phi_639_ = _e435;
                                        phi_642_ = _e434;
                                        phi_644_ = 1i;
                                        loop {
                                            let _e570 = phi_639_;
                                            let _e572 = phi_642_;
                                            let _e574 = phi_644_;
                                            local_1 = _e572;
                                            local_2 = _e570;
                                            if (_e574 <= 36i) {
                                                continue;
                                            } else {
                                                break;
                                            }
                                            continuing {
                                                let _e576 = f32(_e574);
                                                let _e577 = (_e576 * 2.39996f);
                                                let _e587 = (_e425 + ((((vec2<f32>(cos(_e577), sin(_e577)) * sqrt((_e576 * 0.027777778f))) * _e476) * 0.029f) / _e473));
                                                let _e591 = vec2<f32>(_e587.x, (1f - _e587.y));
                                                let _e592 = textureSampleLevel(_Source, sampler_Source, _e591, 0f);
                                                let _e594 = textureSampleLevel(_Other, sampler_Source, _e591, 0f);
                                                phi_639_ = (_e570 + _e594);
                                                phi_642_ = (_e572 + _e592);
                                                phi_644_ = (_e574 + 1i);
                                            }
                                        }
                                        let _e598 = local_1;
                                        let _e601 = local_2;
                                        phi_3959_ = _e429;
                                        phi_3960_ = (_e601 * vec4<f32>(0.027027028f, 0.027027028f, 0.027027028f, 0.027027028f));
                                        phi_3961_ = (_e598 * vec4<f32>(0.027027028f, 0.027027028f, 0.027027028f, 0.027027028f));
                                    } else {
                                        if (_e448 == 9i) {
                                            let _e604 = dot(_e425, vec2<f32>(0.83f, 0.17f));
                                            let _e605 = (_e429 * 1.5f);
                                            let _e612 = mix(_e434, _e435, vec4((1f - smoothstep((_e605 - 0.35f), (_e605 + -0.15f), _e604))));
                                            let _e615 = ((_e605 - 0.25f) - _e604);
                                            let _e622 = (_e612.xyz + (((vec3<f32>(0.78f, 0.91f, 0.99f) * _e612.w) * exp(((-180f * _e615) * _e615))) * _e476));
                                            phi_3979_ = vec4<f32>(_e622.x, _e622.y, _e622.z, _e612.w);
                                            break;
                                        } else {
                                            if (_e448 == 10i) {
                                                let _e629 = (_e429 * 1.035f);
                                                phi_3958_ = (1f - smoothstep((_e629 - 0.035f), _e629, (abs(_e467.x) * 2f)));
                                            } else {
                                                if (_e448 == 11i) {
                                                    let _e637 = (_e429 * 1.06f);
                                                    phi_3957_ = (1f - smoothstep((_e637 - 0.06f), _e637, fract((_e425.y * 8f))));
                                                } else {
                                                    if (_e448 >= 12i) {
                                                        switch bitcast<i32>(0u) {
                                                            default: {
                                                                let _e645 = min(_e470, _e414);
                                                                let _e648 = (_e424 / vec2(max(1f, _e645)));
                                                                let _e649 = (_e467 * _e648);
                                                                let _e650 = length(_e649);
                                                                let _e654 = atan2(_e649.y, (_e649.x + 0.00000001f));
                                                                let _e655 = length(_e648);
                                                                let _e656 = (_e655 * 0.5f);
                                                                let _e657 = smoothstep(0.14f, 0.86f, _e429);
                                                                if (_e448 == 12i) {
                                                                    let _e666 = (_e429 * 1.26f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e666 - 0.26f), _e666, (1f - clamp((dot(_e434.xyz, vec3<f32>(0.2f, 0.65f, 0.15f)) / max(_e434.w, 0.0001f)), 0f, 1f))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 13i) {
                                                                    let _e673 = (_e649 * 4f);
                                                                    let _e674 = floor(_e673);
                                                                    let _e675 = fract(_e673);
                                                                    let _e679 = ((_e675 * _e675) * (vec2<f32>(3f, 3f) - (_e675 * 2f)));
                                                                    let _e682 = fract((_e674.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e687 = (_e682 + vec3(dot(_e682, (_e682.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e697 = fract(((_e674 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e702 = (_e697 + vec3(dot(_e697, (_e697.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e714 = fract(((_e674 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e719 = (_e714 + vec3(dot(_e714, (_e714.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e729 = fract(((_e674 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e734 = (_e729 + vec3(dot(_e729, (_e729.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e745 = (_e673 * 2.4f);
                                                                    let _e746 = floor(_e745);
                                                                    let _e747 = fract(_e745);
                                                                    let _e751 = ((_e747 * _e747) * (vec2<f32>(3f, 3f) - (_e747 * 2f)));
                                                                    let _e754 = fract((_e746.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e759 = (_e754 + vec3(dot(_e754, (_e754.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e769 = fract(((_e746 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e774 = (_e769 + vec3(dot(_e769, (_e769.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e786 = fract(((_e746 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e791 = (_e786 + vec3(dot(_e786, (_e786.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e801 = fract(((_e746 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e806 = (_e801 + vec3(dot(_e801, (_e801.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e818 = (_e673 * 5.8f);
                                                                    let _e819 = floor(_e818);
                                                                    let _e820 = fract(_e818);
                                                                    let _e824 = ((_e820 * _e820) * (vec2<f32>(3f, 3f) - (_e820 * 2f)));
                                                                    let _e827 = fract((_e819.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e832 = (_e827 + vec3(dot(_e827, (_e827.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e842 = fract(((_e819 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e847 = (_e842 + vec3(dot(_e842, (_e842.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e859 = fract(((_e819 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e864 = (_e859 + vec3(dot(_e859, (_e859.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e874 = fract(((_e819 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e879 = (_e874 + vec3(dot(_e874, (_e874.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e891 = (_e673 * 13f);
                                                                    let _e892 = floor(_e891);
                                                                    let _e893 = fract(_e891);
                                                                    let _e897 = ((_e893 * _e893) * (vec2<f32>(3f, 3f) - (_e893 * 2f)));
                                                                    let _e900 = fract((_e892.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e905 = (_e900 + vec3(dot(_e900, (_e900.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e915 = fract(((_e892 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e920 = (_e915 + vec3(dot(_e915, (_e915.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e932 = fract(((_e892 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e937 = (_e932 + vec3(dot(_e932, (_e932.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e947 = fract(((_e892 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e952 = (_e947 + vec3(dot(_e947, (_e947.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e968 = (_e429 * 1.092f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e968 - 0.092f), _e968, ((((((mix(mix(fract(((_e687.x + _e687.y) * _e687.z)), fract(((_e702.x + _e702.y) * _e702.z)), _e679.x), mix(fract(((_e719.x + _e719.y) * _e719.z)), fract(((_e734.x + _e734.y) * _e734.z)), _e679.x), _e679.y) * 0.58f) + (mix(mix(fract(((_e759.x + _e759.y) * _e759.z)), fract(((_e774.x + _e774.y) * _e774.z)), _e751.x), mix(fract(((_e791.x + _e791.y) * _e791.z)), fract(((_e806.x + _e806.y) * _e806.z)), _e751.x), _e751.y) * 0.25f)) + (mix(mix(fract(((_e832.x + _e832.y) * _e832.z)), fract(((_e847.x + _e847.y) * _e847.z)), _e824.x), mix(fract(((_e864.x + _e864.y) * _e864.z)), fract(((_e879.x + _e879.y) * _e879.z)), _e824.x), _e824.y) * 0.12f)) + (mix(mix(fract(((_e905.x + _e905.y) * _e905.z)), fract(((_e920.x + _e920.y) * _e920.z)), _e897.x), mix(fract(((_e937.x + _e937.y) * _e937.z)), fract(((_e952.x + _e952.y) * _e952.z)), _e897.x), _e897.y) * 0.05f)) * 0.76f) + (0.48f * (_e650 / _e655)))))));
                                                                    break;
                                                                }
                                                                if ((_e448 >= 14i) && (_e448 <= 18i)) {
                                                                    let _e978 = mix(_e434, _e435, vec4(_e657));
                                                                    if (_e448 == 14i) {
                                                                        let _e980 = (_e649 * 5f);
                                                                        let _e981 = floor(_e980);
                                                                        let _e982 = fract(_e980);
                                                                        let _e986 = ((_e982 * _e982) * (vec2<f32>(3f, 3f) - (_e982 * 2f)));
                                                                        let _e989 = fract((_e981.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e994 = (_e989 + vec3(dot(_e989, (_e989.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1004 = fract(((_e981 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1009 = (_e1004 + vec3(dot(_e1004, (_e1004.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1021 = fract(((_e981 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1026 = (_e1021 + vec3(dot(_e1021, (_e1021.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1036 = fract(((_e981 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1041 = (_e1036 + vec3(dot(_e1036, (_e1036.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1052 = (_e649 * 25f);
                                                                        let _e1053 = floor(_e1052);
                                                                        let _e1054 = fract(_e1052);
                                                                        let _e1058 = ((_e1054 * _e1054) * (vec2<f32>(3f, 3f) - (_e1054 * 2f)));
                                                                        let _e1061 = fract((_e1053.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1066 = (_e1061 + vec3(dot(_e1061, (_e1061.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1076 = fract(((_e1053 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1081 = (_e1076 + vec3(dot(_e1076, (_e1076.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1093 = fract(((_e1053 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1098 = (_e1093 + vec3(dot(_e1093, (_e1093.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1108 = fract(((_e1053 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1113 = (_e1108 + vec3(dot(_e1108, (_e1108.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1129 = fract((floor((_e422 * 0.38f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                        let _e1134 = (_e1129 + vec3(dot(_e1129, (_e1129.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                        let _e1149 = (((((_e425.x * 0.72f) + (_e425.y * 0.11f)) + (((mix(mix(fract(((_e994.x + _e994.y) * _e994.z)), fract(((_e1009.x + _e1009.y) * _e1009.z)), _e986.x), mix(fract(((_e1026.x + _e1026.y) * _e1026.z)), fract(((_e1041.x + _e1041.y) * _e1041.z)), _e986.x), _e986.y) * 0.11f) + (mix(mix(fract(((_e1066.x + _e1066.y) * _e1066.z)), fract(((_e1081.x + _e1081.y) * _e1081.z)), _e1058.x), mix(fract(((_e1098.x + _e1098.y) * _e1098.z)), fract(((_e1113.x + _e1113.y) * _e1113.z)), _e1058.x), _e1058.y) * 0.04f)) + (fract(((_e1134.x + _e1134.y) * _e1134.z)) * 0.02f))) - (_e429 * 1.3f)) + 0.15f);
                                                                        let _e1153 = mix(_e434, _e435, vec4((1f - smoothstep(-0.02f, 0.02f, _e1149))));
                                                                        let _e1168 = (_e1153.xyz + (((vec3<f32>(1f, 0.36f, 0.11f) + (vec3<f32>(0.08f, 0.37f, 0.65f) * exp(((-2500f * _e1149) * _e1149)))) * ((1.8f * exp(((-330f * _e1149) * _e1149))) * _e476)) * _e1153.w));
                                                                        phi_3956_ = vec4<f32>(_e1168.x, _e1168.y, _e1168.z, _e1153.w);
                                                                        break;
                                                                    }
                                                                    if (_e448 == 15i) {
                                                                        let _e1181 = ((_e425 - vec2<f32>(((_e429 * 1.55f) - 0.275f), (0.2f + (0.54f * _e429)))) * _e648);
                                                                        let _e1212 = (_e978.xyz + ((vec3<f32>(0.66f, 0.88f, 1f) * (_e476 * (((exp((-9f * length(_e1181))) * 2f) + (exp((-105f * abs(_e1181.y))) * exp((-1.7f * abs(_e1181.x))))) + (0.26f * exp((-41f * abs((length((_e649 + vec2<f32>((_e1181.x * 0.42f), (_e1181.y * 0.5f)))) - 0.19f)))))))) * _e978.w));
                                                                        phi_3956_ = vec4<f32>(_e1212.x, _e1212.y, _e1212.z, _e978.w);
                                                                        break;
                                                                    }
                                                                    if (_e448 == 16i) {
                                                                        let _e1226 = (_e978.xyz + ((vec3<f32>(1f, 1f, 1f) * (((_e476 * _e476) * _e476) * 1.35f)) * _e978.w));
                                                                        phi_3956_ = vec4<f32>(_e1226.x, _e1226.y, _e1226.z, _e978.w);
                                                                        break;
                                                                    }
                                                                    if (_e448 == 17i) {
                                                                        let _e1242 = (vec3(((((_e467.x * 0.75f) + (_e467.y * 0.25f)) + 0.86f) - (_e429 * 1.72f))) + vec3<f32>(-0.082f, 0f, 0.082f));
                                                                        let _e1252 = (_e978.xyz + (((vec3<f32>(1f, 0.86f, 1f) * exp(((_e1242 * -78f) * _e1242))) * (_e476 * 1.16f)) * _e978.w));
                                                                        phi_3956_ = vec4<f32>(_e1252.x, _e1252.y, _e1252.z, _e978.w);
                                                                        break;
                                                                    }
                                                                    let _e1281 = (_e978.xyz + ((((vec3<f32>(1f, 0.36f, 0.11f) * exp((-3f * length(((_e425 - vec2<f32>(0.15f, (0.76f - (_e429 * 0.46f)))) * vec2<f32>(1.5f, 0.83f)))))) + (vec3<f32>(1f, 0.64f, 0.19f) * exp((-3.1f * length(((_e425 - vec2<f32>(0.88f, (_e429 * 0.52f))) * vec2<f32>(1.1f, 1.8f))))))) * (_e476 * 1.9f)) * _e978.w));
                                                                    phi_3956_ = vec4<f32>(_e1281.x, _e1281.y, _e1281.z, _e978.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 19i) {
                                                                    let _e1289 = mix(_e434, _e435, vec4(_e429));
                                                                    let _e1301 = mix(_e1289.xyz, ((vec3<f32>(1f, 1f, 1f) - ((vec3<f32>(1f, 1f, 1f) - _e434.xyz) * (vec3<f32>(1f, 1f, 1f) - _e435.xyz))) * _e1289.w), vec3((_e476 * 0.78f)));
                                                                    phi_3956_ = vec4<f32>(_e1301.x, _e1301.y, _e1301.z, _e1289.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 20i) {
                                                                    phi_1382_ = vec4<f32>(0f, 0f, 0f, 0f);
                                                                    phi_1385_ = 0i;
                                                                    loop {
                                                                        let _e1309 = phi_1382_;
                                                                        let _e1311 = phi_1385_;
                                                                        local_3 = _e1309;
                                                                        if (_e1311 < 18i) {
                                                                            continue;
                                                                        } else {
                                                                            break;
                                                                        }
                                                                        continuing {
                                                                            let _e1313 = f32(_e1311);
                                                                            let _e1314 = (_e1313 * 2.39996f);
                                                                            let _e1323 = (((vec2<f32>(cos(_e1314), sin(_e1314)) * sqrt(((_e1313 + 0.5f) * 0.055555556f))) * 0.043f) / _e648);
                                                                            let _e1325 = (_e425 + (_e1323 * _e429));
                                                                            let _e1330 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1325.x, (1f - _e1325.y)), 0f);
                                                                            let _e1332 = (_e425 + (_e1323 * _e475));
                                                                            let _e1337 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1332.x, (1f - _e1332.y)), 0f);
                                                                            phi_1382_ = (_e1309 + mix(_e1330, _e1337, vec4(_e429)));
                                                                            phi_1385_ = (_e1311 + 1i);
                                                                        }
                                                                    }
                                                                    let _e1343 = local_3;
                                                                    phi_3956_ = (_e1343 * vec4<f32>(0.055555556f, 0.055555556f, 0.055555556f, 0.055555556f));
                                                                    break;
                                                                }
                                                                if (_e448 == 21i) {
                                                                    let _e1346 = (_e429 * 1.05f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1346 - 0.05f), _e1346, _e432))));
                                                                    break;
                                                                }
                                                                if (_e448 == 22i) {
                                                                    let _e1356 = (_e429 * 1.012f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1356 - 0.012f), _e1356, ((_e425.x * 0.62f) + (_e425.y * 0.38f))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 23i) {
                                                                    let _e1366 = ((1.07f - (1.2f * _e429)) + (_e425.y * 0.06f));
                                                                    let _e1367 = (_e425.x - _e1366);
                                                                    if (_e1367 < 0f) {
                                                                        phi_3956_ = _e434;
                                                                        break;
                                                                    }
                                                                    let _e1369 = (0.09f * _e476);
                                                                    if (_e1367 < _e1369) {
                                                                        let _e1375 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(clamp((_e1366 - (_e1367 * 0.83f)), 0f, 1f), _e432), 0f);
                                                                        let _e1387 = mix(_e1375.xyz, vec3((0.98f * _e1375.w)), vec3((0.33f + (sin(((_e1367 / max(_e1369, 0.001f)) * 3.14f)) * 0.55f))));
                                                                        phi_3956_ = vec4<f32>(_e1387.x, _e1387.y, _e1387.z, _e1375.w);
                                                                        break;
                                                                    }
                                                                    let _e1400 = (_e435.xyz * (1f - ((0.42f * _e476) * exp((-26f * (_e1367 - _e1369))))));
                                                                    phi_3956_ = vec4<f32>(_e1400.x, _e1400.y, _e1400.z, _e435.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 24i) {
                                                                    let _e1418 = (_e425 - vec2<f32>(((f32(i32(sign(_e467.x))) * 0.5f) * _e429), 0f));
                                                                    let _e1423 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1418.x, (1f - _e1418.y)), 0f);
                                                                    phi_3956_ = select(_e435, _e1423, vec4((abs(_e467.x) > (0.5f * _e429))));
                                                                    break;
                                                                }
                                                                if (_e448 == 25i) {
                                                                    let _e1429 = (_e429 * 1.024f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1429 - 0.024f), _e1429, (2f * abs(_e467.y))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 26i) {
                                                                    let _e1441 = smoothstep(0f, 1f, ((_e429 * 1.33f) - (floor((_e425.x * 9f)) * 0.04f)));
                                                                    let _e1445 = (_e425 - vec2<f32>(0f, _e1441));
                                                                    let _e1450 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1445.x, (1f - _e1445.y)), 0f);
                                                                    let _e1453 = (_e425 + vec2<f32>(0f, (1f - _e1441)));
                                                                    let _e1458 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1453.x, (1f - _e1453.y)), 0f);
                                                                    phi_3956_ = select(_e1458, _e1450, vec4((_e425.y > _e1441)));
                                                                    break;
                                                                }
                                                                if (_e448 == 27i) {
                                                                    let _e1461 = (_e649 * 9f);
                                                                    let _e1464 = fract(dot(floor(_e1461), vec2<f32>(0.5f, 0.5f)));
                                                                    let _e1467 = fract(_e1461.x);
                                                                    let _e1473 = (_e429 * 1.04f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1473 - 0.04f), _e1473, ((_e1464 * 0.98f) + (0.51f * mix(_e1467, (1f - _e1467), (_e1464 * 2f))))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 28i) {
                                                                    let _e1481 = ceil((_e648 * 4f));
                                                                    let _e1482 = (_e425 * _e1481);
                                                                    let _e1483 = floor(_e1482);
                                                                    let _e1485 = (fract(_e1482) - vec2<f32>(0.5f, 0.5f));
                                                                    let _e1492 = cos((3.14159f * clamp(((_e429 * 2.1f) - dot((_e1483 / _e1481), vec2<f32>(0.7f, 0.4f))), 0f, 1f)));
                                                                    let _e1493 = abs(_e1492);
                                                                    if (_e1493 < (abs(_e1485.x) * 2f)) {
                                                                        phi_3956_ = (mix(_e434, _e435, vec4(_e429)) * 0.25f);
                                                                        break;
                                                                    }
                                                                    let _e1506 = (((_e1483 + vec2<f32>(0.5f, 0.5f)) + (_e1485 / vec2<f32>(max(0.002f, _e1493), 1f))) / _e1481);
                                                                    let _e1512 = vec2<f32>(_e1506.x, (1f - _e1506.y));
                                                                    let _e1513 = textureSampleLevel(_Source, sampler_Source, _e1512, 0f);
                                                                    let _e1514 = textureSampleLevel(_Other, sampler_Source, _e1512, 0f);
                                                                    let _e1515 = select(_e1514, _e1513, vec4((_e1492 > 0f)));
                                                                    let _e1519 = (_e1515.xyz * (0.48f + (0.52f * _e1493)));
                                                                    phi_3956_ = vec4<f32>(_e1519.x, _e1519.y, _e1519.z, _e1515.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 29i) {
                                                                    let _e1526 = (_e649 * 6f);
                                                                    let _e1533 = vec2<f32>((_e1526.x + (0.5f * _e1526.y)), _e1526.y);
                                                                    let _e1534 = floor(_e1533);
                                                                    let _e1543 = fract(((_e1534 + vec2((step(1f, dot(fract(_e1533), vec2<f32>(1f, 1f))) * 0.7f))).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e1548 = (_e1543 + vec3(dot(_e1543, (_e1543.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e1554 = fract(((_e1548.x + _e1548.y) * _e1548.z));
                                                                    let _e1555 = (0.45f * _e1554);
                                                                    let _e1557 = smoothstep(_e1555, (_e1555 + 0.55f), _e429);
                                                                    let _e1560 = fract((_e1534.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e1565 = (_e1560 + vec3(dot(_e1560, (_e1560.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e1576 = (((vec2<f32>(_e1554, fract(((_e1565.x + _e1565.y) * _e1565.z))) - vec2<f32>(0.5f, 0.5f)) * _e1557) * (1f - _e1557));
                                                                    let _e1584 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e1576) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1589 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1584.x, (1f - _e1584.y)), 0f);
                                                                    let _e1595 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e1576) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1600 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1595.x, (1f - _e1595.y)), 0f);
                                                                    phi_3956_ = mix(_e1589, _e1600, vec4(_e1557));
                                                                    break;
                                                                }
                                                                if (_e448 == 30i) {
                                                                    let _e1618 = (_e429 * 1.054f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1618 - 0.054f), _e1618, ((length((fract((vec2<f32>(((0.9427547f * _e649.x) - (0.3334871f * _e649.y)), ((0.3334871f * _e649.x) + (0.9427547f * _e649.y))) * 22f)) - vec2<f32>(0.5f, 0.5f))) * 0.98f) + (0.3f * _e425.x))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 31i) {
                                                                    let _e1628 = cos((3.14159f * _e429));
                                                                    let _e1629 = abs(_e1628);
                                                                    let _e1641 = select(select(_e434, _e435, vec4((_e1628 < 0f))), (mix(_e434, _e435, vec4(_e429)) * 0.23f), vec4((_e1629 < abs(((fract((_e425.x * 12f)) * 2f) - 1f)))));
                                                                    let _e1645 = (_e1641.xyz * (0.65f + (0.35f * _e1629)));
                                                                    phi_3956_ = vec4<f32>(_e1645.x, _e1645.y, _e1645.z, _e1641.w);
                                                                    break;
                                                                }
                                                                if ((_e448 >= 32i) && (_e448 <= 38i)) {
                                                                    let _e1655 = abs(_e467.x);
                                                                    let _e1657 = abs(_e467.y);
                                                                    phi_1795_ = (_e1655 + _e1657);
                                                                    if (_e448 == 33i) {
                                                                        local = array<f32, 13>(0.42f, 0.74f, 0.88f, 0.93f, 0.95f, 0.94f, 0.88f, 0.8f, 0.74f, 0.7f, 0.7f, 0.77f, 1.06f);
                                                                        let _e1663 = (atan2(abs(_e649.x), (_e649.y + 0.00001f)) * 3.8197186f);
                                                                        let _e1666 = min(i32(floor(_e1663)), 11i);
                                                                        let _e1668 = local[_e1666];
                                                                        let _e1671 = local[(_e1666 + 1i)];
                                                                        phi_1795_ = (_e650 / max(0.001f, ((_e655 * 0.775f) * mix(_e1668, _e1671, (_e1663 - f32(_e1666))))));
                                                                    }
                                                                    let _e1680 = phi_1795_;
                                                                    phi_1809_ = _e1680;
                                                                    if (_e448 == 34i) {
                                                                        phi_1809_ = ((_e650 * (0.43f + (abs((fract((((_e654 + 1.5707963f) * 0.7957747f) + 0.5f)) - 0.5f)) * 1.14f))) / _e656);
                                                                    }
                                                                    let _e1693 = phi_1809_;
                                                                    phi_1816_ = _e1693;
                                                                    if (_e448 == 35i) {
                                                                        phi_1816_ = fract(((_e654 * 0.15915494f) + 0.25f));
                                                                    }
                                                                    let _e1699 = phi_1816_;
                                                                    phi_1822_ = _e1699;
                                                                    if (_e448 == 36i) {
                                                                        phi_1822_ = (max(_e1655, _e1657) * 2f);
                                                                    }
                                                                    let _e1704 = phi_1822_;
                                                                    phi_1830_ = _e1704;
                                                                    if (_e448 == 37i) {
                                                                        phi_1830_ = fract(((_e654 * 0.95492965f) + (_e650 * 0.6f)));
                                                                    }
                                                                    let _e1711 = phi_1830_;
                                                                    phi_1840_ = _e1711;
                                                                    if (_e448 == 38i) {
                                                                        phi_1840_ = ((_e650 * (0.73f + (0.27f * cos((7f * _e654))))) / _e656);
                                                                    }
                                                                    let _e1720 = phi_1840_;
                                                                    let _e1721 = (_e429 * 1.016f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e1721 - 0.016f), _e1721, _e1720))));
                                                                    break;
                                                                }
                                                                if (_e448 == 39i) {
                                                                    let _e1729 = ((_e650 / _e656) - _e429);
                                                                    let _e1742 = ((((((_e649 / vec2((_e650 + 0.0001f))) / _e648) * sin((_e1729 * 57f))) * exp((-8f * abs(_e1729)))) * 0.048f) * _e476);
                                                                    let _e1752 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e1742) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1757 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1752.x, (1f - _e1752.y)), 0f);
                                                                    let _e1763 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e1742) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1768 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1763.x, (1f - _e1763.y)), 0f);
                                                                    phi_3956_ = mix(_e1757, _e1768, vec4((1f - smoothstep(-0.08f, 0.08f, _e1729))));
                                                                    break;
                                                                }
                                                                if (_e448 == 40i) {
                                                                    let _e1783 = ((vec2<f32>(sin(((_e425.y * 12f) + (_e429 * 6f))), (cos(((_e425.x * 17f) - (_e429 * 9f))) * 0.46f)) * _e476) * 0.094f);
                                                                    let _e1791 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e1783) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1796 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1791.x, (1f - _e1791.y)), 0f);
                                                                    let _e1802 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e1783) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1807 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1802.x, (1f - _e1802.y)), 0f);
                                                                    phi_3956_ = mix(_e1796, _e1807, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 41i) {
                                                                    let _e1814 = ((3.7f * exp((_e650 * -2.1f))) * _e476);
                                                                    let _e1815 = -(_e1814);
                                                                    let _e1816 = cos(_e1815);
                                                                    let _e1817 = sin(_e1815);
                                                                    let _e1827 = cos(_e1814);
                                                                    let _e1828 = sin(_e1814);
                                                                    let _e1843 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (vec2<f32>(((_e1816 * _e649.x) - (_e1817 * _e649.y)), ((_e1817 * _e649.x) + (_e1816 * _e649.y))) / _e648)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1848 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1843.x, (1f - _e1843.y)), 0f);
                                                                    let _e1854 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (vec2<f32>(((_e1827 * _e649.x) - (_e1828 * _e649.y)), ((_e1828 * _e649.x) + (_e1827 * _e649.y))) / _e648)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1859 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1854.x, (1f - _e1854.y)), 0f);
                                                                    phi_3956_ = mix(_e1848, _e1859, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 42i) {
                                                                    let _e1869 = (1f / (1f + ((2.1f * _e476) * exp(((-6f * _e650) * _e650)))));
                                                                    let _e1880 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 * _e1869)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1885 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1880.x, (1f - _e1880.y)), 0f);
                                                                    let _e1891 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 / vec2(_e1869))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1896 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1891.x, (1f - _e1891.y)), 0f);
                                                                    phi_3956_ = mix(_e1885, _e1896, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 43i) {
                                                                    let _e1904 = vec2<f32>((0.92f * _e476), (0.2f * sin((_e429 * 6.283f))));
                                                                    let _e1917 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 * (vec2<f32>(1f, 1f) - _e1904))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1922 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1917.x, (1f - _e1917.y)), 0f);
                                                                    let _e1928 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 * (vec2<f32>(1f, 1f) - _e1904.yx))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1933 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e1928.x, (1f - _e1928.y)), 0f);
                                                                    phi_3956_ = mix(_e1922, _e1933, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 44i) {
                                                                    let _e1941 = textureSampleLevel(_Source, sampler_Source, vec2<f32>((_e425.x / _e475), _e432), 0f);
                                                                    let _e1946 = textureSampleLevel(_Other, sampler_Source, vec2<f32>((((_e425.x - 1f) + _e429) / _e429), _e432), 0f);
                                                                    phi_3956_ = select(_e1946, _e1941, vec4((_e425.x < _e475)));
                                                                    break;
                                                                }
                                                                if (_e448 == 45i) {
                                                                    let _e1954 = (abs((fract(((_e654 * 1.2732395f) + _e429)) - 0.5f)) * 0.785398f);
                                                                    let _e1968 = (vec2<f32>(1f, 1f) - abs(((fract((mix(_e425, (vec2<f32>(0.5f, 0.5f) + ((vec2<f32>(cos(_e1954), sin(_e1954)) * _e650) / _e648)), vec2(_e476)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e1972 = vec2<f32>(_e1968.x, (1f - _e1968.y));
                                                                    let _e1973 = textureSampleLevel(_Source, sampler_Source, _e1972, 0f);
                                                                    let _e1974 = textureSampleLevel(_Other, sampler_Source, _e1972, 0f);
                                                                    phi_3956_ = mix(_e1973, _e1974, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 46i) {
                                                                    let _e1981 = ((_e649 * vec2<f32>(14f, 32f)) + vec2((_e429 * 2f)));
                                                                    let _e1982 = floor(_e1981);
                                                                    let _e1983 = fract(_e1981);
                                                                    let _e1987 = ((_e1983 * _e1983) * (vec2<f32>(3f, 3f) - (_e1983 * 2f)));
                                                                    let _e1990 = fract((_e1982.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e1995 = (_e1990 + vec3(dot(_e1990, (_e1990.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2005 = fract(((_e1982 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2010 = (_e2005 + vec3(dot(_e2005, (_e2005.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2022 = fract(((_e1982 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2027 = (_e2022 + vec3(dot(_e2022, (_e2022.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2037 = fract(((_e1982 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2042 = (_e2037 + vec3(dot(_e2037, (_e2037.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2055 = ((_e649 * 19f) - vec2((_e429 * 7f)));
                                                                    let _e2056 = floor(_e2055);
                                                                    let _e2057 = fract(_e2055);
                                                                    let _e2061 = ((_e2057 * _e2057) * (vec2<f32>(3f, 3f) - (_e2057 * 2f)));
                                                                    let _e2064 = fract((_e2056.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2069 = (_e2064 + vec3(dot(_e2064, (_e2064.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2079 = fract(((_e2056 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2084 = (_e2079 + vec3(dot(_e2079, (_e2079.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2096 = fract(((_e2056 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2101 = (_e2096 + vec3(dot(_e2096, (_e2096.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2111 = fract(((_e2056 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2116 = (_e2111 + vec3(dot(_e2111, (_e2111.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2129 = (((vec2<f32>(mix(mix(fract(((_e1995.x + _e1995.y) * _e1995.z)), fract(((_e2010.x + _e2010.y) * _e2010.z)), _e1987.x), mix(fract(((_e2027.x + _e2027.y) * _e2027.z)), fract(((_e2042.x + _e2042.y) * _e2042.z)), _e1987.x), _e1987.y), mix(mix(fract(((_e2069.x + _e2069.y) * _e2069.z)), fract(((_e2084.x + _e2084.y) * _e2084.z)), _e2061.x), mix(fract(((_e2101.x + _e2101.y) * _e2101.z)), fract(((_e2116.x + _e2116.y) * _e2116.z)), _e2061.x), _e2061.y)) - vec2<f32>(0.5f, 0.5f)) * _e476) * 0.075f);
                                                                    let _e2137 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e2129) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2142 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2137.x, (1f - _e2137.y)), 0f);
                                                                    let _e2148 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e2129) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2153 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2148.x, (1f - _e2148.y)), 0f);
                                                                    phi_3956_ = mix(_e2142, _e2153, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 47i) {
                                                                    let _e2160 = (_e425 - vec2<f32>(0f, _e429));
                                                                    let _e2165 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2160.x, (1f - _e2160.y)), 0f);
                                                                    let _e2167 = (_e425 + vec2<f32>(0f, _e475));
                                                                    let _e2172 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2167.x, (1f - _e2167.y)), 0f);
                                                                    phi_3956_ = select(_e2172, _e2165, vec4((_e425.y > _e429)));
                                                                    break;
                                                                }
                                                                if (_e448 == 48i) {
                                                                    phi_2370_ = vec4<f32>(0f, 0f, 0f, 0f);
                                                                    phi_2373_ = 0i;
                                                                    loop {
                                                                        let _e2176 = phi_2370_;
                                                                        let _e2178 = phi_2373_;
                                                                        local_4 = _e2176;
                                                                        if (_e2178 < 13i) {
                                                                            continue;
                                                                        } else {
                                                                            break;
                                                                        }
                                                                        continuing {
                                                                            let _e2187 = (_e425 + vec2<f32>(((_e429 * 0.66f) + ((_e476 * (f32(_e2178) - 6f)) * 0.031f)), 0f));
                                                                            let _e2194 = (vec2<f32>(1f, 1f) - abs(((fract((_e2187 * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                            let _e2199 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2194.x, (1f - _e2194.y)), 0f);
                                                                            let _e2205 = (vec2<f32>(1f, 1f) - abs(((fract(((_e2187 - vec2<f32>(0.66f, 0f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                            let _e2210 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2205.x, (1f - _e2205.y)), 0f);
                                                                            phi_2370_ = (_e2176 + mix(_e2199, _e2210, vec4(_e657)));
                                                                            phi_2373_ = (_e2178 + 1i);
                                                                        }
                                                                    }
                                                                    let _e2216 = local_4;
                                                                    phi_3956_ = (_e2216 * vec4<f32>(0.07692308f, 0.07692308f, 0.07692308f, 0.07692308f));
                                                                    break;
                                                                }
                                                                if (_e448 == 49i) {
                                                                    let _e2231 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 * (1f + _e429))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2236 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2231.x, (1f - _e2231.y)), 0f);
                                                                    let _e2242 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (_e467 * (0.3f + (0.7f * _e429)))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2247 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2242.x, (1f - _e2242.y)), 0f);
                                                                    phi_3956_ = mix(_e2236, _e2247, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 50i) {
                                                                    let _e2251 = (2.2f * _e429);
                                                                    let _e2252 = cos(_e2251);
                                                                    let _e2253 = sin(_e2251);
                                                                    let _e2264 = (2.2f * (_e429 - 1f));
                                                                    let _e2265 = cos(_e2264);
                                                                    let _e2266 = sin(_e2264);
                                                                    let _e2281 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (vec2<f32>(((_e2252 * _e649.x) - (_e2253 * _e649.y)), ((_e2253 * _e649.x) + (_e2252 * _e649.y))) / _e648)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2286 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2281.x, (1f - _e2281.y)), 0f);
                                                                    let _e2292 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + (vec2<f32>(((_e2265 * _e649.x) - (_e2266 * _e649.y)), ((_e2266 * _e649.x) + (_e2265 * _e649.y))) / _e648)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2297 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2292.x, (1f - _e2292.y)), 0f);
                                                                    phi_3956_ = mix(_e2286, _e2297, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 51i) {
                                                                    let _e2302 = cos((_e429 * 3.14159f));
                                                                    let _e2306 = abs(_e2302);
                                                                    if (abs((2f * _e467.x)) > _e2306) {
                                                                        phi_3956_ = (mix(_e434, _e435, vec4(_e429)) * 0.17f);
                                                                        break;
                                                                    }
                                                                    let _e2317 = (vec2<f32>(0.5f, 0.5f) + (_e467 / vec2<f32>(max(0.001f, _e2306), (1f + ((_e467.x * _e476) * 0.56f)))));
                                                                    let _e2323 = vec2<f32>(_e2317.x, (1f - _e2317.y));
                                                                    let _e2324 = textureSampleLevel(_Source, sampler_Source, _e2323, 0f);
                                                                    let _e2325 = textureSampleLevel(_Other, sampler_Source, _e2323, 0f);
                                                                    let _e2326 = select(_e2325, _e2324, vec4((_e2302 > 0f)));
                                                                    let _e2330 = (_e2326.xyz * (0.49f + (0.51f * _e2306)));
                                                                    phi_3956_ = vec4<f32>(_e2330.x, _e2330.y, _e2330.z, _e2326.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 52i) {
                                                                    let _e2337 = (_e425.x < _e475);
                                                                    let _e2342 = select((((_e425.x - 1f) + _e429) / _e429), (_e425.x / _e475), _e2337);
                                                                    let _e2349 = (_e467.y * (1f + ((select(_e2342, (1f - _e2342), _e2337) * _e476) * 0.42f)));
                                                                    let _e2352 = vec2<f32>(_e2342, (0.5f - _e2349));
                                                                    let _e2353 = textureSampleLevel(_Source, sampler_Source, _e2352, 0f);
                                                                    let _e2354 = textureSampleLevel(_Other, sampler_Source, _e2352, 0f);
                                                                    let _e2355 = select(_e2354, _e2353, vec4(_e2337));
                                                                    let _e2356 = (_e429 * 0.45f);
                                                                    let _e2361 = (_e2355.xyz * select((0.55f + _e2356), (1f - _e2356), _e2337));
                                                                    phi_3956_ = select(vec4<f32>(_e2361.x, _e2361.y, _e2361.z, _e2355.w), (mix(_e434, _e435, vec4(_e429)) * 0.18f), vec4((abs(_e2349) > 0.5f)));
                                                                    break;
                                                                }
                                                                if (_e448 == 53i) {
                                                                    let _e2377 = (_e467 / vec2(max(0.012f, _e429)));
                                                                    let _e2378 = (vec2<f32>(0.5f, 0.5f) + _e2377);
                                                                    let _e2387 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2378.x, (1f - _e2378.y)), 0f);
                                                                    phi_3956_ = select((_e434 * (1f - (0.25f * _e476))), _e2387, vec4(all((abs(_e2377) <= vec2<f32>(0.5f, 0.5f)))));
                                                                    break;
                                                                }
                                                                if (_e448 == 54i) {
                                                                    let _e2400 = fract((vec2<f32>(floor((_e425.y * 142f)), floor((_e429 * 27f))).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2405 = (_e2400 + vec3(dot(_e2400, (_e2400.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2412 = (_e425.y - _e429);
                                                                    let _e2430 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + vec2<f32>((_e476 * (((fract(((_e2405.x + _e2405.y) * _e2405.z)) - 0.5f) * 0.03f) + (exp((-45f * abs(_e2412))) * 0.37f))), 0f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2434 = vec2<f32>(_e2430.x, (1f - _e2430.y));
                                                                    let _e2435 = textureSampleLevel(_Source, sampler_Source, _e2434, 0f);
                                                                    let _e2436 = textureSampleLevel(_Other, sampler_Source, _e2434, 0f);
                                                                    phi_3956_ = mix(_e2435, _e2436, vec4((1f - smoothstep(-0.035f, 0.035f, _e2412))));
                                                                    break;
                                                                }
                                                                if (_e448 == 55i) {
                                                                    let _e2448 = fract((floor(((_e425 * vec2<f32>(6f, 18f)) + vec2(floor((_e429 * 13f))))).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2453 = (_e2448 + vec3(dot(_e2448, (_e2448.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2459 = fract(((_e2453.x + _e2453.y) * _e2453.z));
                                                                    let _e2463 = vec2<f32>((((_e2459 - 0.5f) * _e476) * 0.37f), 0f);
                                                                    let _e2466 = (_e429 * 1.02f);
                                                                    let _e2475 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e2463) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2480 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2475.x, (1f - _e2475.y)), 0f);
                                                                    let _e2486 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e2463) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2491 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2486.x, (1f - _e2486.y)), 0f);
                                                                    phi_3956_ = mix(_e2480, _e2491, vec4((1f - smoothstep((_e2466 - 0.02f), _e2466, _e2459))));
                                                                    break;
                                                                }
                                                                if (_e448 == 56i) {
                                                                    let _e2500 = (_e424 / vec2((1f + floor(((62f * _e476) * _e476)))));
                                                                    let _e2510 = (vec2<f32>(1f, 1f) - abs(((fract((((floor((_e425 * _e2500)) + vec2<f32>(0.5f, 0.5f)) / _e2500) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2514 = vec2<f32>(_e2510.x, (1f - _e2510.y));
                                                                    let _e2515 = textureSampleLevel(_Source, sampler_Source, _e2514, 0f);
                                                                    let _e2516 = textureSampleLevel(_Other, sampler_Source, _e2514, 0f);
                                                                    phi_3956_ = mix(_e2515, _e2516, vec4(_e657));
                                                                    break;
                                                                }
                                                                if (_e448 == 57i) {
                                                                    let _e2522 = abs(((_e429 * 2f) - 1f));
                                                                    let _e2528 = (_e467 / vec2<f32>(clamp((0.06f + (_e2522 * 4f)), 0f, 1f), max(_e2522, 0.005f)));
                                                                    let _e2529 = (vec2<f32>(0.5f, 0.5f) + _e2528);
                                                                    let _e2539 = vec2<f32>(_e2529.x, (1f - _e2529.y));
                                                                    let _e2540 = textureSampleLevel(_Source, sampler_Source, _e2539, 0f);
                                                                    let _e2541 = textureSampleLevel(_Other, sampler_Source, _e2539, 0f);
                                                                    let _e2543 = select(vec4<f32>(0f, 0f, 0f, 0f), select(_e2541, _e2540, vec4((_e429 < 0.5f))), vec4(all((abs(_e2528) < vec2<f32>(0.5f, 0.5f)))));
                                                                    let _e2551 = (_e2543.xyz + ((vec3<f32>(1f, 1f, 1f) * (exp((-22f * _e2522)) * 2f)) * _e2543.w));
                                                                    phi_3956_ = vec4<f32>(_e2551.x, _e2551.y, _e2551.z, _e2543.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 58i) {
                                                                    let _e2559 = vec2<f32>((0.063f * _e476), 0f);
                                                                    let _e2560 = vec4(_e657);
                                                                    let _e2561 = mix(_e434, _e435, _e2560);
                                                                    let _e2569 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e2559) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2573 = vec2<f32>(_e2569.x, (1f - _e2569.y));
                                                                    let _e2574 = textureSampleLevel(_Source, sampler_Source, _e2573, 0f);
                                                                    let _e2580 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e2559) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2584 = vec2<f32>(_e2580.x, (1f - _e2580.y));
                                                                    let _e2585 = textureSampleLevel(_Other, sampler_Source, _e2584, 0f);
                                                                    let _e2592 = vec4<f32>(mix(_e2574, _e2585, _e2560).x, _e2561.y, _e2561.z, _e2561.w);
                                                                    let _e2593 = textureSampleLevel(_Source, sampler_Source, _e2584, 0f);
                                                                    let _e2594 = textureSampleLevel(_Other, sampler_Source, _e2573, 0f);
                                                                    phi_3956_ = vec4<f32>(_e2592.x, _e2592.y, mix(_e2593, _e2594, _e2560).z, _e2592.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 59i) {
                                                                    let _e2607 = select(_e435, _e434, vec4((_e425.y > _e429)));
                                                                    let _e2615 = (_e2607.xyz + ((vec3<f32>(0.5f, 0.91f, 1f) * (exp((-95f * abs((_e425.y - _e429)))) * _e476)) * _e2607.w));
                                                                    phi_3956_ = vec4<f32>(_e2615.x, _e2615.y, _e2615.z, _e2607.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 60i) {
                                                                    let _e2623 = mix(_e434, _e435, vec4(_e657));
                                                                    let _e2624 = _e2623.xyz;
                                                                    let _e2629 = mix(_e2624, (_e2623.www - _e2624), vec3(smoothstep(0.52f, 1f, _e476)));
                                                                    phi_3956_ = vec4<f32>(_e2629.x, _e2629.y, _e2629.z, _e2623.w);
                                                                    break;
                                                                }
                                                                if (_e448 == 61i) {
                                                                    let _e2637 = floor((_e429 * 7f));
                                                                    let _e2643 = vec2<f32>(0f, ((0.2f * _e476) * sin((_e2637 * 3.5f))));
                                                                    let _e2651 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + _e2643) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2656 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2651.x, (1f - _e2651.y)), 0f);
                                                                    let _e2662 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 - _e2643) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                    let _e2667 = textureSampleLevel(_Other, sampler_Source, vec2<f32>(_e2662.x, (1f - _e2662.y)), 0f);
                                                                    phi_3956_ = mix(_e2656, _e2667, vec4((_e2637 * 0.16666667f)));
                                                                    break;
                                                                }
                                                                if (_e448 == 62i) {
                                                                    let _e2678 = (_e429 * 1.014f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e2678 - 0.014f), _e2678, ((_e425.x * 0.82f) + (abs((fract((_e425.y * 8f)) - 0.5f)) * 0.36f))))));
                                                                    break;
                                                                }
                                                                if (_e448 == 63i) {
                                                                    let _e2690 = fract((vec2<f32>(floor((_e425.y * 151f)), 1f).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2695 = (_e2690 + vec3(dot(_e2690, (_e2690.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2703 = (_e425 * vec2<f32>(2f, 37f));
                                                                    let _e2704 = floor(_e2703);
                                                                    let _e2705 = fract(_e2703);
                                                                    let _e2709 = ((_e2705 * _e2705) * (vec2<f32>(3f, 3f) - (_e2705 * 2f)));
                                                                    let _e2712 = fract((_e2704.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2717 = (_e2712 + vec3(dot(_e2712, (_e2712.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2727 = fract(((_e2704 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2732 = (_e2727 + vec3(dot(_e2727, (_e2727.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2744 = fract(((_e2704 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2749 = (_e2744 + vec3(dot(_e2744, (_e2744.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2759 = fract(((_e2704 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2764 = (_e2759 + vec3(dot(_e2759, (_e2759.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2778 = (_e429 * 1.028f);
                                                                    phi_3956_ = mix(_e434, _e435, vec4((1f - smoothstep((_e2778 - 0.028f), _e2778, (((0.7f * _e425.x) + (0.19f * mix(mix(fract(((_e2717.x + _e2717.y) * _e2717.z)), fract(((_e2732.x + _e2732.y) * _e2732.z)), _e2709.x), mix(fract(((_e2749.x + _e2749.y) * _e2749.z)), fract(((_e2764.x + _e2764.y) * _e2764.z)), _e2709.x), _e2709.y))) + (0.11f * fract(((_e2695.x + _e2695.y) * _e2695.z))))))));
                                                                    break;
                                                                }
                                                                let _e2785 = (_e424 / vec2(_e645));
                                                                let _e2786 = (_e467 * _e2785);
                                                                let _e2789 = smoothstep(0.485f, 0.515f, _e429);
                                                                let _e2790 = (1f / _e645);
                                                                if (_e448 == 64i) {
                                                                    let _e2792 = (_e2786 * vec2<f32>(4f, 16f));
                                                                    let _e2793 = floor(_e2792);
                                                                    let _e2794 = fract(_e2792);
                                                                    let _e2798 = ((_e2794 * _e2794) * (vec2<f32>(3f, 3f) - (_e2794 * 2f)));
                                                                    let _e2801 = fract((_e2793.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2806 = (_e2801 + vec3(dot(_e2801, (_e2801.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2816 = fract(((_e2793 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2821 = (_e2816 + vec3(dot(_e2816, (_e2816.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2833 = fract(((_e2793 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2838 = (_e2833 + vec3(dot(_e2833, (_e2833.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2848 = fract(((_e2793 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2853 = (_e2848 + vec3(dot(_e2848, (_e2848.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2864 = (_e2786 * vec2<f32>(20f, 98f));
                                                                    let _e2865 = floor(_e2864);
                                                                    let _e2866 = fract(_e2864);
                                                                    let _e2870 = ((_e2866 * _e2866) * (vec2<f32>(3f, 3f) - (_e2866 * 2f)));
                                                                    let _e2873 = fract((_e2865.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2878 = (_e2873 + vec3(dot(_e2873, (_e2873.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2888 = fract(((_e2865 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2893 = (_e2888 + vec3(dot(_e2888, (_e2888.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2905 = fract(((_e2865 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2910 = (_e2905 + vec3(dot(_e2905, (_e2905.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2920 = fract(((_e2865 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2925 = (_e2920 + vec3(dot(_e2920, (_e2920.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2941 = fract((floor((_e422 * 0.5f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2946 = (_e2941 + vec3(dot(_e2941, (_e2941.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2954 = (((mix(mix(fract(((_e2806.x + _e2806.y) * _e2806.z)), fract(((_e2821.x + _e2821.y) * _e2821.z)), _e2798.x), mix(fract(((_e2838.x + _e2838.y) * _e2838.z)), fract(((_e2853.x + _e2853.y) * _e2853.z)), _e2798.x), _e2798.y) * 0.056f) + (mix(mix(fract(((_e2878.x + _e2878.y) * _e2878.z)), fract(((_e2893.x + _e2893.y) * _e2893.z)), _e2870.x), mix(fract(((_e2910.x + _e2910.y) * _e2910.z)), fract(((_e2925.x + _e2925.y) * _e2925.z)), _e2870.x), _e2870.y) * 0.026f)) + (fract(((_e2946.x + _e2946.y) * _e2946.z)) * 0.009f));
                                                                    let _e2961 = ((((_e425.x * 0.84f) + (_e432 * 0.16f)) + _e2954) - ((1.24f * _e429) - 0.075f));
                                                                    let _e2962 = (_e2786 * vec2<f32>(5f, 39f));
                                                                    let _e2963 = floor(_e2962);
                                                                    let _e2964 = fract(_e2962);
                                                                    let _e2968 = ((_e2964 * _e2964) * (vec2<f32>(3f, 3f) - (_e2964 * 2f)));
                                                                    let _e2971 = fract((_e2963.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2976 = (_e2971 + vec3(dot(_e2971, (_e2971.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e2986 = fract(((_e2963 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e2991 = (_e2986 + vec3(dot(_e2986, (_e2986.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e3003 = fract(((_e2963 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e3008 = (_e3003 + vec3(dot(_e3003, (_e3003.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e3018 = fract(((_e2963 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                    let _e3023 = (_e3018 + vec3(dot(_e3018, (_e3018.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                    let _e3034 = (0.023f + (0.016f * mix(mix(fract(((_e2976.x + _e2976.y) * _e2976.z)), fract(((_e2991.x + _e2991.y) * _e2991.z)), _e2968.x), mix(fract(((_e3008.x + _e3008.y) * _e3008.z)), fract(((_e3023.x + _e3023.y) * _e3023.z)), _e2968.x), _e2968.y)));
                                                                    let _e3036 = smoothstep((-1f / _e645), _e2790, _e2961);
                                                                    let _e3038 = mix(_e435, _e434, vec4(_e3036));
                                                                    let _e3059 = mix((_e3038.xyz * (1f - ((0.59f * exp((abs(_e2961) * -24f))) * _e476))).xyz, ((vec3<f32>(0.99f, 0.964f, 0.84f) - vec3(_e2954)) * _e3038.w), vec3(clamp((_e3036 * (1f - smoothstep((_e3034 - _e2790), (_e3034 + _e2790), _e2961))), 0f, 1f)));
                                                                    phi_3955_ = vec4<f32>(_e3059.x, _e3059.y, _e3059.z, _e3038.w);
                                                                } else {
                                                                    if (_e448 == 65i) {
                                                                        let _e3065 = length(_e2786);
                                                                        let _e3071 = (((length(_e2785) * 0.5f) + 0.09f) * smoothstep(0.035f, 1f, abs((1f - (2f * _e429)))));
                                                                        let _e3073 = (_e3065 - _e3071);
                                                                        let _e3093 = (vec2<f32>(1f, 1f) - abs(((fract(((vec2<f32>(0.5f, 0.5f) + ((_e2786 * (0.88f + (0.12f * clamp(((_e3065 * _e3065) / max(0.0001f, (_e3071 * _e3071))), 0f, 1f)))) / _e2785)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                        let _e3097 = vec2<f32>(_e3093.x, (1f - _e3093.y));
                                                                        let _e3098 = textureSampleLevel(_Source, sampler_Source, _e3097, 0f);
                                                                        let _e3099 = textureSampleLevel(_Other, sampler_Source, _e3097, 0f);
                                                                        let _e3100 = vec4(_e2789);
                                                                        let _e3106 = mix(mix(_e3098, _e3099, _e3100), mix(_e434, _e435, _e3100), vec4(smoothstep(0f, 0.18f, abs(_e3073))));
                                                                        let _e3124 = mix(_e3106.xyz, ((vec3<f32>(0.011f, 0.021f, 0.057f) + (vec3<f32>(0.21f, 0.72f, 1f) * (((1f - smoothstep(0f, (0.012f + _e2790), abs((_e3073 - 0.02f)))) * 0.6f) + (exp((-30f * abs((_e3073 - 0.013f)))) * 0.34f)))) * _e3106.w), vec3(clamp(smoothstep((_e3071 - 0.032f), (_e3071 + 0.003f), _e3065), 0f, 1f)));
                                                                        phi_3954_ = vec4<f32>(_e3124.x, _e3124.y, _e3124.z, _e3106.w);
                                                                    } else {
                                                                        if (_e448 == 66i) {
                                                                            let _e3137 = fract((vec2<f32>(floor((_e425.y * 108f)), floor((_e429 * 15f))).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                            let _e3142 = (_e3137 + vec3(dot(_e3137, (_e3137.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                            let _e3149 = (fract(((_e3142.x + _e3142.y) * _e3142.z)) - 0.5f);
                                                                            let _e3157 = (((0.11f * sin(((28f * _e425.y) + (_e429 * 21f)))) + (0.13f * _e3149)) * _e476);
                                                                            let _e3162 = ((_e425.y - ((1.43f * _e429) - 0.215f)) + (0.44f * _e3157));
                                                                            let _e3175 = (vec2<f32>(1f, 1f) - abs(((fract(((_e425 + vec2<f32>(_e3157, (0.21f * sin((_e429 * 3.141593f))))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                                            let _e3179 = vec2<f32>(_e3175.x, (1f - _e3175.y));
                                                                            let _e3180 = textureSampleLevel(_Source, sampler_Source, _e3179, 0f);
                                                                            let _e3181 = textureSampleLevel(_Other, sampler_Source, _e3179, 0f);
                                                                            let _e3183 = mix(_e3180, _e3181, vec4((1f - smoothstep(-0.05f, 0.05f, _e3162))));
                                                                            let _e3209 = mix((_e3183.xyz * (0.96f + (0.04f * cos(((_e425.y * _e414) * 2.1f))))).xyz, (mix(vec3<f32>(0.19f, 0.81f, 1f), vec3<f32>(1f, 0.106f, 0.28f), vec3(step(0f, _e3149))) * _e3183.w), vec3(clamp(((exp((-32f * abs(_e3162))) * _e476) + ((_e476 * max(0f, (abs(_e3149) - 0.406f))) * 3f)), 0f, 1f)));
                                                                            phi_3953_ = vec4<f32>(_e3209.x, _e3209.y, _e3209.z, _e3183.w);
                                                                        } else {
                                                                            if (_e448 == 67i) {
                                                                                let _e3222 = (vec2<f32>(((((0.78f * _e425.x) + (0.22f * _e425.y)) - (_e429 * 1.82f)) + 0.42f), _e425.y) * vec2<f32>(5f, 3.5f));
                                                                                let _e3223 = floor(_e3222);
                                                                                let _e3224 = fract(_e3222);
                                                                                let _e3228 = ((_e3224 * _e3224) * (vec2<f32>(3f, 3f) - (_e3224 * 2f)));
                                                                                let _e3231 = fract((_e3223.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3236 = (_e3231 + vec3(dot(_e3231, (_e3231.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3246 = fract(((_e3223 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3251 = (_e3246 + vec3(dot(_e3246, (_e3246.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3263 = fract(((_e3223 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3268 = (_e3263 + vec3(dot(_e3263, (_e3263.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3278 = fract(((_e3223 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3283 = (_e3278 + vec3(dot(_e3278, (_e3278.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3294 = (_e3222 * 2.9f);
                                                                                let _e3295 = floor(_e3294);
                                                                                let _e3296 = fract(_e3294);
                                                                                let _e3300 = ((_e3296 * _e3296) * (vec2<f32>(3f, 3f) - (_e3296 * 2f)));
                                                                                let _e3303 = fract((_e3295.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3308 = (_e3303 + vec3(dot(_e3303, (_e3303.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3318 = fract(((_e3295 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3323 = (_e3318 + vec3(dot(_e3318, (_e3318.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3335 = fract(((_e3295 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3340 = (_e3335 + vec3(dot(_e3335, (_e3335.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3350 = fract(((_e3295 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3355 = (_e3350 + vec3(dot(_e3350, (_e3350.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3367 = (_e3222 * 7.4f);
                                                                                let _e3368 = floor(_e3367);
                                                                                let _e3369 = fract(_e3367);
                                                                                let _e3373 = ((_e3369 * _e3369) * (vec2<f32>(3f, 3f) - (_e3369 * 2f)));
                                                                                let _e3376 = fract((_e3368.xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3381 = (_e3376 + vec3(dot(_e3376, (_e3376.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3391 = fract(((_e3368 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3396 = (_e3391 + vec3(dot(_e3391, (_e3391.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3408 = fract(((_e3368 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3413 = (_e3408 + vec3(dot(_e3408, (_e3408.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3423 = fract(((_e3368 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                let _e3428 = (_e3423 + vec3(dot(_e3423, (_e3423.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                let _e3439 = (((mix(mix(fract(((_e3236.x + _e3236.y) * _e3236.z)), fract(((_e3251.x + _e3251.y) * _e3251.z)), _e3228.x), mix(fract(((_e3268.x + _e3268.y) * _e3268.z)), fract(((_e3283.x + _e3283.y) * _e3283.z)), _e3228.x), _e3228.y) * 0.6f) + (mix(mix(fract(((_e3308.x + _e3308.y) * _e3308.z)), fract(((_e3323.x + _e3323.y) * _e3323.z)), _e3300.x), mix(fract(((_e3340.x + _e3340.y) * _e3340.z)), fract(((_e3355.x + _e3355.y) * _e3355.z)), _e3300.x), _e3300.y) * 0.26f)) + (mix(mix(fract(((_e3381.x + _e3381.y) * _e3381.z)), fract(((_e3396.x + _e3396.y) * _e3396.z)), _e3373.x), mix(fract(((_e3413.x + _e3413.y) * _e3413.z)), fract(((_e3428.x + _e3428.y) * _e3428.z)), _e3373.x), _e3373.y) * 0.14f));
                                                                                let _e3444 = ((_e3222.x * 0.2f) + ((_e3439 - 0.5f) * 0.36f));
                                                                                let _e3460 = mix(_e435, _e434, vec4(smoothstep(-0.05f, 0.05f, _e3444)));
                                                                                let _e3466 = mix(_e3460.xyz, ((mix(vec3<f32>(0.51f, 0.623f, 0.75f), vec3<f32>(1f, 0.96f, 0.893f), vec3(smoothstep(0.14f, 0.81f, (_e3439 + (0.16f * _e3444))))) + (vec3<f32>(0.174f, 0.105f, 0.042f) * exp((-0.5f * dot(_e2786, _e2786))))) * _e3460.w), vec3(clamp((1f - smoothstep(0.08f, 0.232f, abs(_e3444))), 0f, 1f)));
                                                                                phi_3952_ = vec4<f32>(_e3466.x, _e3466.y, _e3466.z, _e3460.w);
                                                                            } else {
                                                                                if (_e448 == 68i) {
                                                                                    let _e3472 = (_e2786 * 7.3f);
                                                                                    let _e3475 = (fract(_e3472) - vec2<f32>(0.5f, 0.5f));
                                                                                    let _e3478 = fract((floor(_e3472).xyx * vec3<f32>(0.1231f, 0.107f, 0.091f)));
                                                                                    let _e3483 = (_e3478 + vec3(dot(_e3478, (_e3478.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                                                                    let _e3489 = fract(((_e3483.x + _e3483.y) * _e3483.z));
                                                                                    let _e3498 = (((((1.69f * _e429) - 0.34f) - (0.76f * _e425.x)) - (0.24f * _e432)) + (0.32f * (_e3489 - 0.5f)));
                                                                                    let _e3520 = mix(_e434, _e435, vec4(smoothstep(-0.17f, 0.165f, _e3498)));
                                                                                    let _e3528 = (_e3520.xyz + ((mix(vec3<f32>(0.24f, 0.89f, 1f), vec3<f32>(1f, 0.335f, 0.637f), vec3(_e3489)) * (((exp((((abs((_e3475.x * _e3475.y)) * 18f) + (0.065f * length(_e3475))) * -4f)) + (1.4f * exp((-32f * dot(_e3475, _e3475))))) * exp(((-96f * _e3498) * _e3498))) * _e476)) * _e3520.w));
                                                                                    phi_3951_ = vec4<f32>(_e3528.x, _e3528.y, _e3528.z, _e3520.w);
                                                                                } else {
                                                                                    let _e3537 = smoothstep(0.048f, 1f, abs(((_e429 * 2f) - 1f)));
                                                                                    let _e3538 = (_e429 * 6f);
                                                                                    let _e3540 = min(_e425.x, (1f - _e425.x));
                                                                                    let _e3544 = (1f - _e3537);
                                                                                    let _e3550 = ((_e3544 * 0.512f) + (((_e3537 * _e3544) * 0.37f) * (0.76f - sin(((_e425.y * 2.86f) + 0.37f)))));
                                                                                    let _e3551 = (_e3550 - _e3540);
                                                                                    let _e3556 = (_e3540 / max(0.001f, (_e3550 + 0.04f)));
                                                                                    let _e3566 = ((_e3556 + (((_e3537 * _e425.y) * _e425.y) * 0.078f)) + (0.007f * sin(((5.7f * _e425.y) + (8f * _e3556)))));
                                                                                    let _e3567 = (_e3566 * 50.265484f);
                                                                                    let _e3631 = mix(((((vec3<f32>(0.78f, 0.066f, 0.224f) * mix(1f, (0.24f + (pow(clamp(((sin((_e3567 + (0.32f * sin((_e3566 * 27.44f))))) * 0.47f) + 0.51f), 0f, 1f), 0.72f) * 0.74f)), 0.94f)) + (((vec3<f32>(1f, 0.62f, 0.42f) * pow(max(0f, sin((_e3567 - 0.75f))), 8f)) * 0.19f) * 0.94f)) * ((0.73f + (0.37f * (exp((-3.3f * pow((abs((_e425.x - 0.5f)) * 2f), 2f))) * (0.85f + (0.15f * cos(((_e425.y * 7f) + _e3538))))))) + (0.14f * sin(((_e3566 * 23.2f) + _e425.y))))) * (0.52f + (0.48f * smoothstep(-0.02f, 0.28f, _e425.y)))), mix(vec3<f32>(0.54f, 0.21f, 0.075f), vec3<f32>(1f, 0.89f, 0.56f), vec3((0.56f + (0.4f * sin((((48f * _e425.y) + select(1f, -1f, (_e425.x < 0.5f))) + _e3538)))))), vec3(max((1f - smoothstep(0.001f, 0.004f, abs((_e3551 - 0.011f)))), (1f - smoothstep(0.0007f, 0.0018f, abs((_e3551 - 0.018f)))))));
                                                                                    let _e3633 = max(0.0006f, (1.25f / _e470));
                                                                                    let _e3638 = ((1f - smoothstep(0.996f, 1f, _e3537)) * smoothstep(-(_e3633), _e3633, _e3551));
                                                                                    let _e3644 = mix(_e434, _e435, vec4(_e2789));
                                                                                    let _e3651 = mix(_e3644.xyz, (vec4<f32>(_e3631.x, _e3631.y, _e3631.z, _e3638).xyz * _e3644.w), vec3(clamp(_e3638, 0f, 1f)));
                                                                                    phi_3951_ = vec4<f32>(_e3651.x, _e3651.y, _e3651.z, _e3644.w);
                                                                                }
                                                                                let _e3657 = phi_3951_;
                                                                                phi_3952_ = _e3657;
                                                                            }
                                                                            let _e3659 = phi_3952_;
                                                                            phi_3953_ = _e3659;
                                                                        }
                                                                        let _e3661 = phi_3953_;
                                                                        phi_3954_ = _e3661;
                                                                    }
                                                                    let _e3663 = phi_3954_;
                                                                    phi_3955_ = _e3663;
                                                                }
                                                                let _e3665 = phi_3955_;
                                                                phi_3956_ = _e3665;
                                                                break;
                                                            }
                                                        }
                                                        let _e3667 = phi_3956_;
                                                        phi_3979_ = _e3667;
                                                        break;
                                                    }
                                                    phi_3957_ = _e429;
                                                }
                                                let _e3669 = phi_3957_;
                                                phi_3958_ = _e3669;
                                            }
                                            let _e3671 = phi_3958_;
                                            local_5 = _e3671;
                                        }
                                        let _e3739 = local_5;
                                        phi_3959_ = _e3739;
                                        phi_3960_ = _e435;
                                        phi_3961_ = _e434;
                                    }
                                    let _e3673 = phi_3959_;
                                    let _e3675 = phi_3960_;
                                    let _e3677 = phi_3961_;
                                    phi_3962_ = _e3673;
                                    phi_3963_ = _e3675;
                                    phi_3964_ = _e3677;
                                }
                                let _e3679 = phi_3962_;
                                let _e3681 = phi_3963_;
                                let _e3683 = phi_3964_;
                                phi_3965_ = _e3679;
                                phi_3966_ = _e3681;
                                phi_3967_ = _e3683;
                            }
                            let _e3685 = phi_3965_;
                            let _e3687 = phi_3966_;
                            let _e3689 = phi_3967_;
                            phi_3968_ = _e3685;
                            phi_3969_ = _e3687;
                            phi_3970_ = _e3689;
                        }
                        let _e3691 = phi_3968_;
                        let _e3693 = phi_3969_;
                        let _e3695 = phi_3970_;
                        local_6 = _e3691;
                        local_7 = _e3693;
                        local_8 = _e3695;
                    }
                    let _e3753 = local_6;
                    phi_3971_ = _e3753;
                    let _e3756 = local_7;
                    phi_3972_ = _e3756;
                    let _e3759 = local_8;
                    phi_3973_ = _e3759;
                }
                let _e3697 = phi_3971_;
                let _e3699 = phi_3972_;
                let _e3701 = phi_3973_;
                phi_3974_ = _e3697;
                phi_3975_ = _e3699;
                phi_3976_ = _e3701;
            }
            let _e3703 = phi_3974_;
            let _e3705 = phi_3975_;
            let _e3707 = phi_3976_;
            phi_3979_ = mix(_e3707, _e3705, vec4(_e3703));
            break;
        }
    }
    let _e3711 = phi_3979_;
    out_u002e_var_u002e_SV_Target = _e3711;
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
