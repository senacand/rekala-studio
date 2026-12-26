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
    var phi_916_: vec3<f32>;
    var phi_917_: vec3<f32>;
    var phi_918_: vec3<f32>;
    var phi_919_: vec3<f32>;
    var phi_920_: vec3<f32>;
    var phi_921_: vec3<f32>;
    var phi_922_: vec3<f32>;
    var phi_923_: vec3<f32>;
    var phi_924_: vec3<f32>;

    let _e119 = global;
    let _e123 = Controls._Size[1i];
    let _e132 = Controls._Size;
    let _e133 = _e132.xy;
    let _e134 = (vec4<f32>(_e119.x, (_e123 - _e119.y), _e119.z, _e119.w).xy / _e133);
    let _e139 = Controls._Size[2i];
    let _e140 = vec2<f32>(_e139, 1f);
    let _e141 = (((_e134 - vec2<f32>(0.5f, 0.5f)) * 1080f) * _e140);
    let _e146 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e134.x, (1f - _e134.y)), 0f);
    let _e151 = (_e146.xyz / vec3(max(0.000001f, _e146.w)));
    let _e157 = Controls._A;
    let _e159 = Controls._B;
    let _e160 = vec4<f32>(_e151.x, _e151.y, _e151.z, _e146.w).xyz;
    let _e161 = dot(_e160, vec3<f32>(0.2126f, 0.7152f, 0.0722f));
    let _e164 = Controls.Clock[2i];
    let _e165 = i32(_e164);
    if (_e165 == 72i) {
        let _e171 = ((vec2(_e157.y) / _e133) * (_e123 * 0.0009259259f));
        let _e172 = (_e134 - _e171);
        let _e177 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e172.x, (1f - _e172.y)), 0f);
        let _e182 = (_e177.xyz / vec3(max(0.000001f, _e177.w)));
        let _e188 = (vec4<f32>(_e182.x, _e182.y, _e182.z, _e177.w).xyz * _e177.w);
        let _e193 = (_e134 + _e171);
        let _e198 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e193.x, (1f - _e193.y)), 0f);
        let _e203 = (_e198.xyz / vec3(max(0.000001f, _e198.w)));
        let _e209 = (vec4<f32>(_e203.x, _e203.y, _e203.z, _e198.w).xyz * _e198.w);
        let _e218 = (_e134 + vec2<f32>(_e171.x, -(_e171.y)));
        let _e223 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e218.x, (1f - _e218.y)), 0f);
        let _e228 = (_e223.xyz / vec3(max(0.000001f, _e223.w)));
        let _e234 = (vec4<f32>(_e228.x, _e228.y, _e228.z, _e223.w).xyz * _e223.w);
        let _e241 = (_e134 + vec2<f32>(-(_e171.x), _e171.y));
        let _e246 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e241.x, (1f - _e241.y)), 0f);
        let _e251 = (_e246.xyz / vec3(max(0.000001f, _e246.w)));
        let _e257 = (vec4<f32>(_e251.x, _e251.y, _e251.z, _e246.w).xyz * _e246.w);
        let _e275 = fract((floor(_e141).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
        let _e280 = (_e275 + vec3(dot(_e275, (_e275.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
        phi_924_ = ((mix(vec3<f32>(0.98f, 0.95f, 0.89f), _e160, vec3(_e157.z)) * (1f - ((dot((abs((vec4<f32>(_e188.x, _e188.y, _e188.z, _e177.w) - vec4<f32>(_e209.x, _e209.y, _e209.z, _e198.w)).xyz) + abs((vec4<f32>(_e257.x, _e257.y, _e257.z, _e246.w) - vec4<f32>(_e234.x, _e234.y, _e234.z, _e223.w)).xyz)), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) * _e157.w) + (0.11f * fract(((_e280.x + _e280.y) * _e280.z)))))) * (0.72f + (0.28f * _e161)));
    } else {
        if (_e165 == 73i) {
            let _e299 = radians(_e157.z);
            let _e300 = sin(_e299);
            let _e301 = cos(_e299);
            let _e313 = (vec2<f32>(((_e141.x * _e301) - (_e141.y * _e300)), ((_e141.y * _e301) + (_e141.x * _e300))) / vec2(_e157.y));
            let _e334 = clamp(((1f - _e161) * (0.4f + _e157.w)), 0f, 1f);
            phi_923_ = mix(vec3<f32>(1f, 0.89f, 0.66f), vec3<f32>(0.08f, 0.04f, 0.12f), vec3((1f - smoothstep(-0.05f, 0.05f, min((abs((fract((_e313.x + (0.18f * sin((_e313.y * 0.8f))))) - 0.5f)) - (0.47f * _e334)), ((abs((fract((_e313.y + (0.18f * cos((_e313.x * 0.82f))))) - 0.5f)) - (0.74f * _e334)) + 0.31f))))));
        } else {
            if (_e165 == 74i) {
                let _e350 = ((vec2(_e157.z) / _e133) * (_e123 * 0.0009259259f));
                let _e351 = (_e134 - _e350);
                let _e356 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e351.x, (1f - _e351.y)), 0f);
                let _e361 = (_e356.xyz / vec3(max(0.000001f, _e356.w)));
                let _e367 = (vec4<f32>(_e361.x, _e361.y, _e361.z, _e356.w).xyz * _e356.w);
                let _e372 = (_e134 + _e350);
                let _e377 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e372.x, (1f - _e372.y)), 0f);
                let _e382 = (_e377.xyz / vec3(max(0.000001f, _e377.w)));
                let _e388 = (vec4<f32>(_e382.x, _e382.y, _e382.z, _e377.w).xyz * _e377.w);
                let _e397 = (_e134 + vec2<f32>(_e350.x, -(_e350.y)));
                let _e402 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e397.x, (1f - _e397.y)), 0f);
                let _e407 = (_e402.xyz / vec3(max(0.000001f, _e402.w)));
                let _e413 = (vec4<f32>(_e407.x, _e407.y, _e407.z, _e402.w).xyz * _e402.w);
                let _e420 = (_e134 + vec2<f32>(-(_e350.x), _e350.y));
                let _e425 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e420.x, (1f - _e420.y)), 0f);
                let _e430 = (_e425.xyz / vec3(max(0.000001f, _e425.w)));
                let _e436 = (vec4<f32>(_e430.x, _e430.y, _e430.z, _e425.w).xyz * _e425.w);
                let _e451 = (_e157.y - 1f);
                phi_922_ = mix((floor(((_e160 * _e451) + vec3<f32>(0.5f, 0.5f, 0.5f))) / vec3(_e451)), vec3<f32>(0.032f, 0.026f, 0.07f), vec3((_e157.w * smoothstep(0.08f, 0.51f, dot((abs((vec4<f32>(_e367.x, _e367.y, _e367.z, _e356.w) - vec4<f32>(_e388.x, _e388.y, _e388.z, _e377.w)).xyz) + abs((vec4<f32>(_e436.x, _e436.y, _e436.z, _e425.w) - vec4<f32>(_e413.x, _e413.y, _e413.z, _e402.w)).xyz)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))))));
            } else {
                if (_e165 == 75i) {
                    let _e465 = ((vec3<f32>(1f, 1f, 1f) - _e160) * (0.52f + _e157.w));
                    let _e471 = (min(_e465.x, min(_e465.y, _e465.z)) * 0.77f);
                    let _e473 = radians(_e157.z);
                    let _e476 = sin(_e473);
                    let _e477 = cos(_e473);
                    let _e487 = vec2(_e157.y);
                    let _e498 = (_e473 + 0.5236f);
                    let _e500 = sin(_e498);
                    let _e501 = cos(_e498);
                    let _e519 = (_e473 + 1.0472f);
                    let _e521 = sin(_e519);
                    let _e522 = cos(_e519);
                    let _e544 = (_e473 + 0.7854f);
                    let _e545 = sin(_e544);
                    let _e546 = cos(_e544);
                    phi_921_ = ((vec3<f32>(1f, 0.972f, 0.91f) * (vec3<f32>(1f, 1f, 1f) - (vec3<f32>((1f - smoothstep(-0.042f, 0.042f, (length((fract((vec2<f32>(((_e141.x * _e477) - (_e141.y * _e476)), ((_e141.y * _e477) + (_e141.x * _e476))) / _e487)) - vec2<f32>(0.5f, 0.5f))) - (0.61f * sqrt(clamp((_e465.x - _e471), 0f, 1f)))))), (1f - smoothstep(-0.042f, 0.042f, (length((fract((vec2<f32>(((_e141.x * _e501) - (_e141.y * _e500)), ((_e141.y * _e501) + (_e141.x * _e500))) / _e487)) - vec2<f32>(0.5f, 0.5f))) - (0.61f * sqrt(clamp((_e465.y - _e471), 0f, 1f)))))), (1f - smoothstep(-0.042f, 0.042f, (length((fract((vec2<f32>(((_e141.x * _e522) - (_e141.y * _e521)), ((_e141.y * _e522) + (_e141.x * _e521))) / _e487)) - vec2<f32>(0.5f, 0.5f))) - (0.61f * sqrt(clamp((_e465.z - _e471), 0f, 1f))))))) * 0.87f))) * (1f - (0.96f * (1f - smoothstep(-0.042f, 0.042f, (length((fract((vec2<f32>(((_e141.x * _e546) - (_e141.y * _e545)), ((_e141.y * _e546) + (_e141.x * _e545))) / _e487)) - vec2<f32>(0.5f, 0.5f))) - (0.61f * sqrt(clamp(_e471, 0f, 1f)))))))));
                } else {
                    if (_e165 == 76i) {
                        let _e571 = ((_e141 / vec2(_e157.y)) * vec2<f32>(1f, 0.57735056f));
                        let _e574 = ((fract(_e571) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(1f, 1.73205f));
                        let _e578 = ((fract((_e571 + vec2<f32>(0.5f, 0.5f))) - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(1f, 1.73205f));
                        let _e583 = select(_e578, _e574, vec2((dot(_e574, _e574) < dot(_e578, _e578))));
                        let _e584 = abs(_e583);
                        let _e587 = max(_e584.x, dot(_e584, vec2<f32>(0.5f, 0.8660254f)));
                        let _e592 = (_e134 - (((_e583 * _e157.y) / _e133) * (_e123 * 0.0009259259f)));
                        let _e597 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e592.x, (1f - _e592.y)), 0f);
                        let _e602 = (_e597.xyz / vec3(max(0.000001f, _e597.w)));
                        let _e620 = (_e157.z * 0.46f);
                        phi_920_ = ((vec4<f32>(_e602.x, _e602.y, _e602.z, _e597.w).xyz * (1f + (_e157.w * ((0.35f - _e587) + (0.32f * f32(i32(sign(_e583.y)))))))) * (1f - smoothstep((0.48f - _e620), (0.51f - _e620), _e587)));
                    } else {
                        if (_e165 == 77i) {
                            let _e628 = radians(_e157.z);
                            let _e629 = sin(_e628);
                            let _e630 = cos(_e628);
                            let _e643 = fract((vec2<f32>(((_e141.x * _e630) - (_e141.y * _e629)), ((_e141.y * _e630) + (_e141.x * _e629))) / vec2(_e157.y)));
                            let _e646 = step(_e643.x, _e643.y);
                            let _e649 = (mix(vec2<f32>(0.67f, 0.33f), vec2<f32>(0.33f, 0.67f), vec2(_e646)) - _e643);
                            let _e650 = -(_e628);
                            let _e651 = sin(_e650);
                            let _e652 = cos(_e650);
                            let _e666 = (_e134 + (((vec2<f32>(((_e649.x * _e652) - (_e649.y * _e651)), ((_e649.y * _e652) + (_e649.x * _e651))) * _e157.y) / _e133) * (_e123 * 0.0009259259f)));
                            let _e671 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e666.x, (1f - _e666.y)), 0f);
                            let _e676 = (_e671.xyz / vec3(max(0.000001f, _e671.w)));
                            phi_919_ = (vec4<f32>(_e676.x, _e676.y, _e676.z, _e671.w).xyz * (1f + ((_e646 - 0.5f) * _e157.w)));
                        } else {
                            if (_e165 == 78i) {
                                let _e689 = radians(_e157.z);
                                let _e698 = (((vec2<f32>(cos(_e689), -(sin(_e689))) * _e157.y) / _e133) * (_e123 * 0.0009259259f));
                                let _e699 = (_e134 + _e698);
                                let _e704 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e699.x, (1f - _e699.y)), 0f);
                                let _e709 = (_e704.xyz / vec3(max(0.000001f, _e704.w)));
                                let _e715 = (_e134 - _e698);
                                let _e720 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e715.x, (1f - _e715.y)), 0f);
                                let _e725 = (_e720.xyz / vec3(max(0.000001f, _e720.w)));
                                phi_918_ = (mix(vec3<f32>(0.55f, 0.55f, 0.55f), _e160, vec3(_e157.w)) + vec3((dot((vec4<f32>(_e709.x, _e709.y, _e709.z, _e704.w).xyz - vec4<f32>(_e725.x, _e725.y, _e725.z, _e720.w).xyz), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) * 2f)));
                            } else {
                                if (_e165 == 79i) {
                                    let _e745 = ((_e134 - vec2<f32>(_e157.z, (1f - _e157.w))) * _e140);
                                    let _e756 = smoothstep(-0.031f, 0.031f, sin(((atan2(_e745.y, (_e745.x + 0.00000001f)) * _e157.y) + radians(_e159.x))));
                                    phi_917_ = (mix(mix(vec3<f32>(0.9f, 0.23f, 0.1f), vec3<f32>(1f, 0.83f, 0.36f), vec3(_e756)), _e160, vec3(_e159.y)) * (0.64f + (0.61f * _e756)));
                                } else {
                                    if (_e165 == 80i) {
                                        let _e768 = (_e141 / vec2(_e157.y));
                                        let _e770 = (fract(_e768) - vec2<f32>(0.5f, 0.5f));
                                        let _e775 = (_e134 - (((_e770 * _e157.y) / _e133) * (_e123 * 0.0009259259f)));
                                        let _e780 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e775.x, (1f - _e775.y)), 0f);
                                        let _e785 = (_e780.xyz / vec3(max(0.000001f, _e780.w)));
                                        let _e809 = (_e157.z * 0.4f);
                                        phi_916_ = (vec4<f32>(_e785.x, _e785.y, _e785.z, _e780.w).xyz * (((vec3<f32>(0.49f, 0.49f, 0.49f) + (clamp((abs(((fract((vec3((floor((fract(_e768.x) * 3f)) * 0.33333334f)) + vec3<f32>(0f, 0.6666667f, 0.3333333f))) * 6f) - vec3<f32>(3f, 3f, 3f))) - vec3<f32>(1f, 1f, 1f)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)) * 0.88f)) * _e157.w) * (1f - smoothstep((0.44f - _e809), (0.49f - _e809), length(_e770)))));
                                    } else {
                                        phi_916_ = mix(vec3(smoothstep((_e157.y - _e157.z), ((_e157.y + 0.0001f) + _e157.z), _e161)), _e160, vec3(_e157.w));
                                    }
                                    let _e828 = phi_916_;
                                    phi_917_ = _e828;
                                }
                                let _e830 = phi_917_;
                                phi_918_ = _e830;
                            }
                            let _e832 = phi_918_;
                            phi_919_ = _e832;
                        }
                        let _e834 = phi_919_;
                        phi_920_ = _e834;
                    }
                    let _e836 = phi_920_;
                    phi_921_ = _e836;
                }
                let _e838 = phi_921_;
                phi_922_ = _e838;
            }
            let _e840 = phi_922_;
            phi_923_ = _e840;
        }
        let _e842 = phi_923_;
        phi_924_ = _e842;
    }
    let _e844 = phi_924_;
    let _e848 = Controls._A[0i];
    let _e851 = mix(_e160, clamp(_e844, vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e848, 0f, 1f)));
    let _e857 = (vec4<f32>(_e851.x, _e851.y, _e851.z, _e146.w).xyz * _e146.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e857.x, _e857.y, _e857.z, _e146.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
