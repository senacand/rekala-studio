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
    var phi_274_: vec3<f32>;
    var phi_394_: vec3<f32>;
    var phi_622_: vec3<f32>;
    var phi_623_: vec3<f32>;
    var phi_624_: vec3<f32>;
    var phi_625_: vec3<f32>;
    var phi_626_: vec3<f32>;
    var phi_627_: vec3<f32>;
    var phi_628_: vec3<f32>;
    var phi_666_: vec3<f32>;
    var phi_667_: vec3<f32>;
    var phi_800_: f32;
    var phi_801_: f32;
    var phi_805_: f32;
    var phi_806_: f32;
    var phi_807_: f32;
    var phi_808_: f32;
    var phi_809_: f32;
    var phi_810_: f32;
    var phi_811_: f32;
    var phi_812_: f32;
    var phi_813_: f32;
    var phi_814_: f32;
    var phi_847_: f32;
    var phi_848_: f32;
    var phi_852_: f32;
    var phi_853_: f32;
    var phi_854_: f32;
    var phi_855_: f32;
    var phi_856_: f32;
    var phi_857_: f32;
    var phi_858_: f32;
    var phi_859_: f32;
    var phi_860_: f32;
    var phi_861_: f32;
    var phi_894_: f32;
    var phi_895_: f32;
    var phi_899_: f32;
    var phi_900_: f32;
    var phi_901_: f32;
    var phi_902_: f32;
    var phi_903_: f32;
    var phi_904_: f32;
    var phi_905_: f32;
    var phi_906_: f32;
    var phi_907_: f32;
    var phi_908_: f32;
    var phi_976_: f32;
    var phi_981_: f32;
    var phi_982_: f32;
    var phi_983_: f32;
    var phi_984_: f32;
    var phi_985_: f32;
    var phi_986_: f32;
    var phi_987_: f32;
    var phi_988_: f32;
    var phi_989_: f32;
    var phi_990_: f32;
    var phi_1058_: f32;
    var phi_1063_: f32;
    var phi_1064_: f32;
    var phi_1065_: f32;
    var phi_1066_: f32;
    var phi_1067_: f32;
    var phi_1068_: f32;
    var phi_1069_: f32;
    var phi_1070_: f32;
    var phi_1071_: f32;
    var phi_1072_: f32;
    var phi_1140_: f32;
    var phi_1145_: f32;
    var phi_1146_: f32;
    var phi_1147_: f32;
    var phi_1148_: f32;
    var phi_1149_: f32;
    var phi_1150_: f32;
    var phi_1151_: f32;
    var phi_1152_: f32;
    var phi_1153_: f32;
    var phi_1154_: f32;

    let _e97 = global;
    let _e101 = Controls._Size[1i];
    let _e110 = Controls._Size;
    let _e111 = _e110.xy;
    let _e112 = (vec4<f32>(_e97.x, (_e101 - _e97.y), _e97.z, _e97.w).xy / _e111);
    let _e117 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e112.x, (1f - _e112.y)), 0f);
    let _e122 = (_e117.xyz / vec3(max(0.000001f, _e117.w)));
    let _e127 = vec4<f32>(_e122.x, _e122.y, _e122.z, _e117.w).xyz;
    let _e130 = Controls._D[2i];
    phi_274_ = _e127;
    if (abs(_e130) > 0.0001f) {
        let _e135 = ((vec2<f32>(6f, 0f) / _e111) * (_e101 * 0.0009259259f));
        let _e136 = (_e112 + _e135);
        let _e141 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e136.x, (1f - _e136.y)), 0f);
        let _e146 = (_e141.xyz / vec3(max(0.000001f, _e141.w)));
        let _e152 = (vec4<f32>(_e146.x, _e146.y, _e146.z, _e141.w).xyz * _e141.w);
        let _e157 = (_e112 - _e135);
        let _e162 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e157.x, (1f - _e157.y)), 0f);
        let _e167 = (_e162.xyz / vec3(max(0.000001f, _e162.w)));
        let _e173 = (vec4<f32>(_e167.x, _e167.y, _e167.z, _e162.w).xyz * _e162.w);
        let _e179 = _e135.yx;
        let _e180 = (_e112 + _e179);
        let _e185 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e180.x, (1f - _e180.y)), 0f);
        let _e190 = (_e185.xyz / vec3(max(0.000001f, _e185.w)));
        let _e196 = (vec4<f32>(_e190.x, _e190.y, _e190.z, _e185.w).xyz * _e185.w);
        let _e202 = (_e112 - _e179);
        let _e207 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e202.x, (1f - _e202.y)), 0f);
        let _e212 = (_e207.xyz / vec3(max(0.000001f, _e207.w)));
        let _e218 = (vec4<f32>(_e212.x, _e212.y, _e212.z, _e207.w).xyz * _e207.w);
        let _e223 = (((vec4<f32>(_e152.x, _e152.y, _e152.z, _e141.w) + vec4<f32>(_e173.x, _e173.y, _e173.z, _e162.w)) + vec4<f32>(_e196.x, _e196.y, _e196.z, _e185.w)) + vec4<f32>(_e218.x, _e218.y, _e218.z, _e207.w));
        phi_274_ = (_e127 + ((_e127 - select(_e127, (_e223.xyz / vec3(_e223.w)), vec3((_e223.w > 0.00001f)))) * (0.8f * _e130)));
    }
    let _e236 = phi_274_;
    let _e239 = Controls._D[3i];
    phi_394_ = _e236;
    if (_e239 > 0.0001f) {
        let _e243 = ((vec2<f32>(1.2f, 0f) / _e111) * (_e101 * 0.0009259259f));
        let _e244 = (_e112 + _e243);
        let _e249 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e244.x, (1f - _e244.y)), 0f);
        let _e254 = (_e249.xyz / vec3(max(0.000001f, _e249.w)));
        let _e260 = (vec4<f32>(_e254.x, _e254.y, _e254.z, _e249.w).xyz * _e249.w);
        let _e265 = (_e112 - _e243);
        let _e270 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e265.x, (1f - _e265.y)), 0f);
        let _e275 = (_e270.xyz / vec3(max(0.000001f, _e270.w)));
        let _e281 = (vec4<f32>(_e275.x, _e275.y, _e275.z, _e270.w).xyz * _e270.w);
        let _e287 = _e243.yx;
        let _e288 = (_e112 + _e287);
        let _e293 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e288.x, (1f - _e288.y)), 0f);
        let _e298 = (_e293.xyz / vec3(max(0.000001f, _e293.w)));
        let _e304 = (vec4<f32>(_e298.x, _e298.y, _e298.z, _e293.w).xyz * _e293.w);
        let _e310 = (_e112 - _e287);
        let _e315 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e310.x, (1f - _e310.y)), 0f);
        let _e320 = (_e315.xyz / vec3(max(0.000001f, _e315.w)));
        let _e326 = (vec4<f32>(_e320.x, _e320.y, _e320.z, _e315.w).xyz * _e315.w);
        let _e331 = (((vec4<f32>(_e260.x, _e260.y, _e260.z, _e249.w) + vec4<f32>(_e281.x, _e281.y, _e281.z, _e270.w)) + vec4<f32>(_e304.x, _e304.y, _e304.z, _e293.w)) + vec4<f32>(_e326.x, _e326.y, _e326.z, _e315.w));
        phi_394_ = (_e236 + ((_e127 - select(_e127, (_e331.xyz / vec3(_e331.w)), vec3((_e331.w > 0.00001f)))) * (1.45f * _e239)));
    }
    let _e344 = phi_394_;
    let _e347 = Controls._A[1i];
    let _e353 = Controls._B[0i];
    let _e357 = Controls._B[1i];
    let _e358 = (0.16f * _e357);
    let _e369 = Controls._A[2i];
    let _e375 = Controls._A[3i];
    let _e378 = ((((((_e344 * exp2((_e347 * 0.45454544f))) * exp2(vec3<f32>(((0.56f * _e353) + _e358), (-0.31f * _e357), ((-0.56f * _e353) + _e358)))) - vec3<f32>(0.45f, 0.45f, 0.45f)) * (1f + _e369)) + vec3<f32>(0.45f, 0.45f, 0.45f)) + vec3((0.35f * _e375)));
    let _e380 = clamp(dot(_e378, vec3<f32>(0.2126f, 0.7152f, 0.0722f)), 0f, 1f);
    let _e383 = Controls._C[0i];
    let _e388 = Controls._C[1i];
    let _e396 = Controls._C[2i];
    let _e401 = Controls._C[3i];
    let _e413 = Controls._D[1i];
    let _e417 = pow(max((_e378 + vec3(((0.34f * ((_e383 * smoothstep(0.4f, 0.96f, _e380)) + (_e388 * (1f - smoothstep(0.04f, 0.6f, _e380))))) + (0.27f * ((_e396 * smoothstep(0.68f, 1f, _e380)) + (_e401 * (1f - smoothstep(0f, 0.32f, _e380)))))))), vec3<f32>(0f, 0f, 0f)), vec3(exp2((-0.85f * _e413))));
    let _e430 = Controls._B[2i];
    let _e434 = Controls._B[3i];
    let _e442 = clamp(mix(vec3(dot(_e417, vec3<f32>(0.2126f, 0.7152f, 0.0722f))), _e417, vec3(((1f + _e430) * (1f + (_e434 * (1f - clamp((max(_e417.x, max(_e417.y, _e417.z)) - min(_e417.x, min(_e417.y, _e417.z))), 0f, 1f))))))), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f));
    let _e447 = Controls._D[0i];
    let _e449 = mix(_e442, (vec3<f32>(0.24f, 0.24f, 0.24f) + (_e442 * 0.67f)), vec3(_e447));
    let _e451 = Controls._Grade4_;
    let _e455 = Controls._Grade5_;
    let _e460 = Controls._Grade6_;
    let _e465 = Controls._Grade7_;
    let _e470 = Controls._Grade8_;
    let _e475 = Controls._Grade9_;
    phi_667_ = _e449;
    if (((((any((_e451 != vec4<f32>(0f, 0f, 0f, 0f))) || any((_e455 != vec4<f32>(0f, 0f, 0f, 0f)))) || any((_e460 != vec4<f32>(0f, 0f, 0f, 0f)))) || any((_e465 != vec4<f32>(0f, 0f, 0f, 0f)))) || any((_e470 != vec4<f32>(0f, 0f, 0f, 0f)))) || any((_e475 != vec4<f32>(0f, 0f, 0f, 0f)))) {
        switch bitcast<i32>(0u) {
            default: {
                let _e484 = max(max(_e449.x, _e449.y), _e449.z);
                let _e486 = min(min(_e449.x, _e449.y), _e449.z);
                let _e487 = (_e484 - _e486);
                if (_e487 < 0.00001f) {
                    phi_666_ = _e449;
                    break;
                }
                let _e503 = (fract((select(select((4f + ((_e449.x - _e449.y) / _e487)), (2f + ((_e449.z - _e449.x) / _e487)), (_e484 == _e449.y)), ((_e449.y - _e449.z) / _e487), (_e484 == _e449.x)) * 0.16666667f)) * 360f);
                let _e504 = _e451.xyz;
                let _e507 = Controls._Grade4_[3i];
                let _e510 = vec3<f32>(_e507, _e455.x, _e455.y);
                let _e513 = Controls._Grade6_[0i];
                let _e516 = vec3<f32>(_e455.z, _e455.w, _e513);
                let _e517 = _e460.yzw;
                let _e518 = _e465.xyz;
                let _e521 = Controls._Grade7_[3i];
                let _e524 = vec3<f32>(_e521, _e470.x, _e470.y);
                let _e527 = Controls._Grade9_[0i];
                let _e530 = vec3<f32>(_e470.z, _e470.w, _e527);
                let _e531 = _e475.yzw;
                if (_e503 < 30f) {
                    phi_628_ = mix(_e504, _e510, vec3(smoothstep(0f, 30f, _e503)));
                } else {
                    if (_e503 < 60f) {
                        phi_627_ = mix(_e510, _e516, vec3(smoothstep(30f, 60f, _e503)));
                    } else {
                        if (_e503 < 120f) {
                            phi_626_ = mix(_e516, _e517, vec3(smoothstep(60f, 120f, _e503)));
                        } else {
                            if (_e503 < 180f) {
                                phi_625_ = mix(_e517, _e518, vec3(smoothstep(120f, 180f, _e503)));
                            } else {
                                if (_e503 < 235f) {
                                    phi_624_ = mix(_e518, _e524, vec3(smoothstep(180f, 235f, _e503)));
                                } else {
                                    if (_e503 < 275f) {
                                        phi_623_ = mix(_e524, _e530, vec3(smoothstep(235f, 275f, _e503)));
                                    } else {
                                        if (_e503 < 325f) {
                                            phi_622_ = mix(_e530, _e531, vec3(smoothstep(275f, 325f, _e503)));
                                        } else {
                                            phi_622_ = mix(_e531, _e504, vec3(smoothstep(325f, 360f, _e503)));
                                        }
                                        let _e564 = phi_622_;
                                        phi_623_ = _e564;
                                    }
                                    let _e566 = phi_623_;
                                    phi_624_ = _e566;
                                }
                                let _e568 = phi_624_;
                                phi_625_ = _e568;
                            }
                            let _e570 = phi_625_;
                            phi_626_ = _e570;
                        }
                        let _e572 = phi_626_;
                        phi_627_ = _e572;
                    }
                    let _e574 = phi_627_;
                    phi_628_ = _e574;
                }
                let _e576 = phi_628_;
                let _e577 = (_e484 + _e486);
                let _e589 = clamp(((0.5f * _e577) + ((0.38f * _e576.z) * smoothstep(0.005f, 0.18f, _e487))), 0f, 1f);
                phi_666_ = (vec3(_e589) + ((clamp((abs(((fract((vec3(((_e503 + _e576.x) * 0.0027777778f)) + vec3<f32>(0f, 0.6666667f, 0.3333333f))) * 6f) - vec3<f32>(3f, 3f, 3f))) - vec3<f32>(1f, 1f, 1f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)) - vec3<f32>(0.5f, 0.5f, 0.5f)) * ((1f - abs(((2f * _e589) - 1f))) * clamp(((_e487 / max(0.000001f, (1f - abs((_e577 - 1f))))) * (1f + _e576.y)), 0f, 1f))));
                break;
            }
        }
        let _e615 = phi_666_;
        phi_667_ = _e615;
    }
    let _e617 = phi_667_;
    let _e622 = Controls._Grade10_[3i];
    let _e624 = (dot(_e617, vec3<f32>(0.2126f, 0.7152f, 0.0722f)) - (0.21f * _e622));
    let _e628 = Controls._Grade11_[3i];
    let _e629 = (0.26f * _e628);
    let _e632 = smoothstep((0.23500001f - _e629), (_e629 + 0.365f), _e624);
    let _e636 = smoothstep((0.635f - _e629), (_e629 + 0.765f), _e624);
    let _e637 = Controls._Grade10_;
    let _e639 = (-0.5f * _e637.x);
    let _e641 = (0.8660254f * _e637.y);
    let _e644 = vec3<f32>(_e637.x, (_e639 + _e641), (_e639 - _e641));
    let _e649 = Controls._Grade12_[3i];
    let _e659 = Controls._Grade11_;
    let _e661 = (-0.5f * _e659.x);
    let _e663 = (0.8660254f * _e659.y);
    let _e666 = vec3<f32>(_e659.x, (_e661 + _e663), (_e661 - _e663));
    let _e679 = Controls._Grade12_;
    let _e681 = (-0.5f * _e679.x);
    let _e683 = (0.8660254f * _e679.y);
    let _e686 = vec3<f32>(_e679.x, (_e681 + _e683), (_e681 - _e683));
    let _e698 = (_e617 + ((((((_e644 - vec3((dot(_e644, vec3<f32>(0.2126f, 0.7152f, 0.0722f)) * _e649))) * 0.23f) + vec3((0.38f * _e637.z))) * (1f - _e632)) + ((((_e666 - vec3((dot(_e666, vec3<f32>(0.2126f, 0.7152f, 0.0722f)) * _e649))) * 0.23f) + vec3((0.38f * _e659.z))) * (_e632 - _e636))) + ((((_e686 - vec3((dot(_e686, vec3<f32>(0.2126f, 0.7152f, 0.0722f)) * _e649))) * 0.23f) + vec3((0.38f * _e679.z))) * _e636)));
    let _e701 = Controls._Grade13_;
    let _e705 = Controls._Grade14_[0i];
    let _e707 = (clamp(_e698.x, 0f, 1f) * 4f);
    let _e712 = (vec4<f32>(_e701.y, _e701.z, _e701.w, _e705) - _e701);
    let _e721 = select((((2f * _e712.x) * _e712.y) / (_e712.x + _e712.y)), 0f, ((_e712.x * _e712.y) <= 0f));
    let _e729 = select((((2f * _e712.y) * _e712.z) / (_e712.y + _e712.z)), 0f, ((_e712.y * _e712.z) <= 0f));
    let _e737 = select((((2f * _e712.z) * _e712.w) / (_e712.z + _e712.w)), 0f, ((_e712.z * _e712.w) <= 0f));
    if (_e707 < 1f) {
        phi_810_ = _e721;
        phi_811_ = _e712.x;
        phi_812_ = _e712.x;
        phi_813_ = _e707;
        phi_814_ = _e701.x;
    } else {
        if (_e707 < 2f) {
            phi_805_ = _e729;
            phi_806_ = _e712.y;
            phi_807_ = _e721;
            phi_808_ = (_e707 - 1f);
            phi_809_ = _e701.y;
        } else {
            let _e742 = (_e707 < 3f);
            if _e742 {
                phi_800_ = (_e707 - 2f);
                phi_801_ = _e701.z;
            } else {
                phi_800_ = (_e707 - 3f);
                phi_801_ = _e701.w;
            }
            let _e746 = phi_800_;
            let _e748 = phi_801_;
            phi_805_ = select(_e712.w, _e737, _e742);
            phi_806_ = select(_e712.w, _e712.z, _e742);
            phi_807_ = select(_e737, _e729, _e742);
            phi_808_ = _e746;
            phi_809_ = _e748;
        }
        let _e753 = phi_805_;
        let _e755 = phi_806_;
        let _e757 = phi_807_;
        let _e759 = phi_808_;
        let _e761 = phi_809_;
        phi_810_ = _e753;
        phi_811_ = _e755;
        phi_812_ = _e757;
        phi_813_ = _e759;
        phi_814_ = _e761;
    }
    let _e763 = phi_810_;
    let _e765 = phi_811_;
    let _e767 = phi_812_;
    let _e769 = phi_813_;
    let _e771 = phi_814_;
    let _e787 = (clamp(_e698.y, 0f, 1f) * 4f);
    if (_e787 < 1f) {
        phi_857_ = _e721;
        phi_858_ = _e712.x;
        phi_859_ = _e712.x;
        phi_860_ = _e787;
        phi_861_ = _e701.x;
    } else {
        if (_e787 < 2f) {
            phi_852_ = _e729;
            phi_853_ = _e712.y;
            phi_854_ = _e721;
            phi_855_ = (_e787 - 1f);
            phi_856_ = _e701.y;
        } else {
            let _e792 = (_e787 < 3f);
            if _e792 {
                phi_847_ = (_e787 - 2f);
                phi_848_ = _e701.z;
            } else {
                phi_847_ = (_e787 - 3f);
                phi_848_ = _e701.w;
            }
            let _e796 = phi_847_;
            let _e798 = phi_848_;
            phi_852_ = select(_e712.w, _e737, _e792);
            phi_853_ = select(_e712.w, _e712.z, _e792);
            phi_854_ = select(_e737, _e729, _e792);
            phi_855_ = _e796;
            phi_856_ = _e798;
        }
        let _e803 = phi_852_;
        let _e805 = phi_853_;
        let _e807 = phi_854_;
        let _e809 = phi_855_;
        let _e811 = phi_856_;
        phi_857_ = _e803;
        phi_858_ = _e805;
        phi_859_ = _e807;
        phi_860_ = _e809;
        phi_861_ = _e811;
    }
    let _e813 = phi_857_;
    let _e815 = phi_858_;
    let _e817 = phi_859_;
    let _e819 = phi_860_;
    let _e821 = phi_861_;
    let _e837 = (clamp(_e698.z, 0f, 1f) * 4f);
    if (_e837 < 1f) {
        phi_904_ = _e721;
        phi_905_ = _e712.x;
        phi_906_ = _e712.x;
        phi_907_ = _e837;
        phi_908_ = _e701.x;
    } else {
        if (_e837 < 2f) {
            phi_899_ = _e729;
            phi_900_ = _e712.y;
            phi_901_ = _e721;
            phi_902_ = (_e837 - 1f);
            phi_903_ = _e701.y;
        } else {
            let _e842 = (_e837 < 3f);
            if _e842 {
                phi_894_ = (_e837 - 2f);
                phi_895_ = _e701.z;
            } else {
                phi_894_ = (_e837 - 3f);
                phi_895_ = _e701.w;
            }
            let _e846 = phi_894_;
            let _e848 = phi_895_;
            phi_899_ = select(_e712.w, _e737, _e842);
            phi_900_ = select(_e712.w, _e712.z, _e842);
            phi_901_ = select(_e737, _e729, _e842);
            phi_902_ = _e846;
            phi_903_ = _e848;
        }
        let _e853 = phi_899_;
        let _e855 = phi_900_;
        let _e857 = phi_901_;
        let _e859 = phi_902_;
        let _e861 = phi_903_;
        phi_904_ = _e853;
        phi_905_ = _e855;
        phi_906_ = _e857;
        phi_907_ = _e859;
        phi_908_ = _e861;
    }
    let _e863 = phi_904_;
    let _e865 = phi_905_;
    let _e867 = phi_906_;
    let _e869 = phi_907_;
    let _e871 = phi_908_;
    let _e885 = Controls._Grade14_;
    let _e889 = Controls._Grade15_[0i];
    let _e896 = Controls._Grade15_[1i];
    let _e898 = (clamp((_e771 + (_e769 * (_e767 + (_e769 * ((((3f * _e765) - (2f * _e767)) - _e763) + (_e769 * ((_e767 + _e763) - (2f * _e765)))))))), 0f, 1f) * 4f);
    let _e900 = (vec4<f32>(_e885.z, _e885.w, _e889, _e896) - vec4<f32>(_e885.y, _e885.z, _e885.w, _e889));
    let _e909 = select((((2f * _e900.x) * _e900.y) / (_e900.x + _e900.y)), 0f, ((_e900.x * _e900.y) <= 0f));
    let _e917 = select((((2f * _e900.y) * _e900.z) / (_e900.y + _e900.z)), 0f, ((_e900.y * _e900.z) <= 0f));
    let _e925 = select((((2f * _e900.z) * _e900.w) / (_e900.z + _e900.w)), 0f, ((_e900.z * _e900.w) <= 0f));
    if (_e898 < 1f) {
        phi_986_ = _e909;
        phi_987_ = _e900.x;
        phi_988_ = _e900.x;
        phi_989_ = _e898;
        phi_990_ = _e885.y;
    } else {
        if (_e898 < 2f) {
            phi_981_ = _e917;
            phi_982_ = _e900.y;
            phi_983_ = _e909;
            phi_984_ = (_e898 - 1f);
            phi_985_ = _e885.z;
        } else {
            let _e929 = (_e898 < 3f);
            if _e929 {
                phi_976_ = (_e898 - 2f);
            } else {
                phi_976_ = (_e898 - 3f);
            }
            let _e933 = phi_976_;
            phi_981_ = select(_e900.w, _e925, _e929);
            phi_982_ = select(_e900.w, _e900.z, _e929);
            phi_983_ = select(_e925, _e917, _e929);
            phi_984_ = _e933;
            phi_985_ = select(_e889, _e885.w, _e929);
        }
        let _e939 = phi_981_;
        let _e941 = phi_982_;
        let _e943 = phi_983_;
        let _e945 = phi_984_;
        let _e947 = phi_985_;
        phi_986_ = _e939;
        phi_987_ = _e941;
        phi_988_ = _e943;
        phi_989_ = _e945;
        phi_990_ = _e947;
    }
    let _e949 = phi_986_;
    let _e951 = phi_987_;
    let _e953 = phi_988_;
    let _e955 = phi_989_;
    let _e957 = phi_990_;
    let _e971 = Controls._Grade15_;
    let _e973 = Controls._Grade16_;
    let _e981 = Controls._Grade16_[2i];
    let _e983 = (clamp((_e821 + (_e819 * (_e817 + (_e819 * ((((3f * _e815) - (2f * _e817)) - _e813) + (_e819 * ((_e817 + _e813) - (2f * _e815)))))))), 0f, 1f) * 4f);
    let _e985 = (vec4<f32>(_e971.w, _e973.x, _e973.y, _e981) - vec4<f32>(_e971.z, _e971.w, _e973.x, _e973.y));
    let _e994 = select((((2f * _e985.x) * _e985.y) / (_e985.x + _e985.y)), 0f, ((_e985.x * _e985.y) <= 0f));
    let _e1002 = select((((2f * _e985.y) * _e985.z) / (_e985.y + _e985.z)), 0f, ((_e985.y * _e985.z) <= 0f));
    let _e1010 = select((((2f * _e985.z) * _e985.w) / (_e985.z + _e985.w)), 0f, ((_e985.z * _e985.w) <= 0f));
    if (_e983 < 1f) {
        phi_1068_ = _e994;
        phi_1069_ = _e985.x;
        phi_1070_ = _e985.x;
        phi_1071_ = _e983;
        phi_1072_ = _e971.z;
    } else {
        if (_e983 < 2f) {
            phi_1063_ = _e1002;
            phi_1064_ = _e985.y;
            phi_1065_ = _e994;
            phi_1066_ = (_e983 - 1f);
            phi_1067_ = _e971.w;
        } else {
            let _e1014 = (_e983 < 3f);
            if _e1014 {
                phi_1058_ = (_e983 - 2f);
            } else {
                phi_1058_ = (_e983 - 3f);
            }
            let _e1018 = phi_1058_;
            phi_1063_ = select(_e985.w, _e1010, _e1014);
            phi_1064_ = select(_e985.w, _e985.z, _e1014);
            phi_1065_ = select(_e1010, _e1002, _e1014);
            phi_1066_ = _e1018;
            phi_1067_ = select(_e973.y, _e973.x, _e1014);
        }
        let _e1024 = phi_1063_;
        let _e1026 = phi_1064_;
        let _e1028 = phi_1065_;
        let _e1030 = phi_1066_;
        let _e1032 = phi_1067_;
        phi_1068_ = _e1024;
        phi_1069_ = _e1026;
        phi_1070_ = _e1028;
        phi_1071_ = _e1030;
        phi_1072_ = _e1032;
    }
    let _e1034 = phi_1068_;
    let _e1036 = phi_1069_;
    let _e1038 = phi_1070_;
    let _e1040 = phi_1071_;
    let _e1042 = phi_1072_;
    let _e1058 = Controls._Grade16_[3i];
    let _e1060 = Controls._Grade17_;
    let _e1067 = Controls._Grade17_[3i];
    let _e1069 = (clamp((_e871 + (_e869 * (_e867 + (_e869 * ((((3f * _e865) - (2f * _e867)) - _e863) + (_e869 * ((_e867 + _e863) - (2f * _e865)))))))), 0f, 1f) * 4f);
    let _e1071 = (vec4<f32>(_e1060.x, _e1060.y, _e1060.z, _e1067) - vec4<f32>(_e1058, _e1060.x, _e1060.y, _e1060.z));
    let _e1080 = select((((2f * _e1071.x) * _e1071.y) / (_e1071.x + _e1071.y)), 0f, ((_e1071.x * _e1071.y) <= 0f));
    let _e1088 = select((((2f * _e1071.y) * _e1071.z) / (_e1071.y + _e1071.z)), 0f, ((_e1071.y * _e1071.z) <= 0f));
    let _e1096 = select((((2f * _e1071.z) * _e1071.w) / (_e1071.z + _e1071.w)), 0f, ((_e1071.z * _e1071.w) <= 0f));
    if (_e1069 < 1f) {
        phi_1150_ = _e1080;
        phi_1151_ = _e1071.x;
        phi_1152_ = _e1071.x;
        phi_1153_ = _e1069;
        phi_1154_ = _e1058;
    } else {
        if (_e1069 < 2f) {
            phi_1145_ = _e1088;
            phi_1146_ = _e1071.y;
            phi_1147_ = _e1080;
            phi_1148_ = (_e1069 - 1f);
            phi_1149_ = _e1060.x;
        } else {
            let _e1100 = (_e1069 < 3f);
            if _e1100 {
                phi_1140_ = (_e1069 - 2f);
            } else {
                phi_1140_ = (_e1069 - 3f);
            }
            let _e1104 = phi_1140_;
            phi_1145_ = select(_e1071.w, _e1096, _e1100);
            phi_1146_ = select(_e1071.w, _e1071.z, _e1100);
            phi_1147_ = select(_e1096, _e1088, _e1100);
            phi_1148_ = _e1104;
            phi_1149_ = select(_e1060.z, _e1060.y, _e1100);
        }
        let _e1110 = phi_1145_;
        let _e1112 = phi_1146_;
        let _e1114 = phi_1147_;
        let _e1116 = phi_1148_;
        let _e1118 = phi_1149_;
        phi_1150_ = _e1110;
        phi_1151_ = _e1112;
        phi_1152_ = _e1114;
        phi_1153_ = _e1116;
        phi_1154_ = _e1118;
    }
    let _e1120 = phi_1150_;
    let _e1122 = phi_1151_;
    let _e1124 = phi_1152_;
    let _e1126 = phi_1153_;
    let _e1128 = phi_1154_;
    let _e1146 = Controls._A[0i];
    let _e1149 = mix(_e127, clamp(vec3<f32>((_e957 + (_e955 * (_e953 + (_e955 * ((((3f * _e951) - (2f * _e953)) - _e949) + (_e955 * ((_e953 + _e949) - (2f * _e951)))))))), (_e1042 + (_e1040 * (_e1038 + (_e1040 * ((((3f * _e1036) - (2f * _e1038)) - _e1034) + (_e1040 * ((_e1038 + _e1034) - (2f * _e1036)))))))), (_e1128 + (_e1126 * (_e1124 + (_e1126 * ((((3f * _e1122) - (2f * _e1124)) - _e1120) + (_e1126 * ((_e1124 + _e1120) - (2f * _e1122))))))))), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e1146, 0f, 1f)));
    let _e1155 = (vec4<f32>(_e1149.x, _e1149.y, _e1149.z, _e117.w).xyz * _e117.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e1155.x, _e1155.y, _e1155.z, _e117.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
