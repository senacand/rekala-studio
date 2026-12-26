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
    var phi_239_: f32;
    var phi_242_: i32;
    var local: f32;
    var phi_580_: i32;
    var phi_583_: vec3<f32>;
    var phi_584_: vec3<f32>;
    var phi_606_: i32;
    var phi_1415_: vec3<f32>;
    var phi_1416_: vec3<f32>;
    var phi_1417_: vec3<f32>;
    var phi_1418_: vec3<f32>;
    var phi_1419_: vec3<f32>;
    var phi_1420_: vec3<f32>;
    var phi_1421_: vec3<f32>;
    var phi_1422_: vec3<f32>;
    var phi_1423_: vec3<f32>;
    var phi_1424_: vec3<f32>;
    var phi_1425_: vec3<f32>;
    var phi_1426_: vec3<f32>;
    var phi_1427_: vec3<f32>;
    var phi_1428_: vec3<f32>;
    var phi_1429_: vec3<f32>;
    var phi_1430_: vec3<f32>;
    var phi_1445_: vec4<f32>;
    var local_1: vec3<f32>;
    var local_2: vec3<f32>;

    let _e158 = global;
    let _e162 = Controls._Size[1i];
    let _e171 = Controls._Size;
    let _e172 = _e171.xy;
    let _e173 = (vec4<f32>(_e158.x, (_e162 - _e158.y), _e158.z, _e158.w).xy / _e172);
    switch bitcast<i32>(0u) {
        default: {
            let _e179 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e173.x, (1f - _e173.y)), 0f);
            let _e184 = (_e179.xyz / vec3(max(0.000001f, _e179.w)));
            let _e190 = Controls._A;
            let _e192 = Controls._B;
            let _e193 = vec4<f32>(_e184.x, _e184.y, _e184.z, _e179.w).xyz;
            let _e197 = Controls._Size[2i];
            let _e198 = vec2<f32>(_e197, 1f);
            let _e199 = ((_e173 - vec2<f32>(0.5f, 0.5f)) * _e198);
            let _e202 = Controls.Clock[0i];
            let _e206 = ((_e202 * _e190.w) + _e192.x);
            let _e209 = Controls.Clock[2i];
            let _e210 = i32(_e209);
            if (_e210 == 52i) {
                phi_239_ = 0f;
                phi_242_ = 1i;
                loop {
                    let _e213 = phi_239_;
                    let _e215 = phi_242_;
                    local = _e213;
                    if (_e215 <= 32i) {
                        continue;
                    } else {
                        break;
                    }
                    continuing {
                        let _e217 = f32(_e215);
                        let _e218 = (_e217 * 2.399963f);
                        let _e230 = (_e173 + ((((vec2<f32>(cos(_e218), sin(_e218)) * sqrt((_e217 * 0.03125f))) * _e190.y) / _e172) * (_e162 * 0.0009259259f)));
                        let _e235 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e230.x, (1f - _e230.y)), 0f);
                        let _e240 = (_e235.xyz / vec3(max(0.000001f, _e235.w)));
                        phi_239_ = (_e213 + (smoothstep((_e190.z - 0.08f), (_e190.z + 0.08f), dot(vec4<f32>(_e240.x, _e240.y, _e240.z, _e235.w).xyz, vec3<f32>(0.2126f, 0.7152f, 0.0722f))) * _e235.w));
                        phi_242_ = (_e215 + 1i);
                    }
                }
                let _e257 = local;
                phi_1429_ = ((mix(vec3<f32>(1f, 1f, 1f), vec3<f32>(1f, 0.17f, 0.04f), vec3(_e190.w)) * _e257) * vec3<f32>(0.045454547f, 0.045454547f, 0.045454547f));
                phi_1430_ = _e193;
            } else {
                if (_e210 == 53i) {
                    let _e265 = ((vec2<f32>(_e190.z, (1f - _e190.w)) - vec2<f32>(0.5f, 0.5f)) * _e198);
                    let _e269 = ((_e199 - _e265) / vec2(_e190.y));
                    let _e289 = (length((_e199 - (_e265 * 0.39f))) / (_e190.y * 0.035070002f));
                    let _e305 = (length((_e199 - (_e265 * -0.22000003f))) / (_e190.y * 0.049140003f));
                    let _e321 = (length((_e199 - (_e265 * -0.83000004f))) / (_e190.y * 0.063209996f));
                    let _e337 = (length((_e199 - (_e265 * -1.44f))) / (_e190.y * 0.07728f));
                    let _e353 = (length((_e199 - (_e265 * -2.0500002f))) / (_e190.y * 0.091350004f));
                    phi_1427_ = ((((((_e192.xyz * ((0.006f / max(0.004f, length(_e269))) + (0.85f * exp(((abs(_e269.y) * -94f) - (abs(_e269.x) * 3f)))))) + (vec3<f32>(0.8259635f, 0.687324f, 0.046723574f) * ((0.05f * (1f - smoothstep(0.84f, 1f, _e289))) + (0.15f * exp((-18f * abs((_e289 - 0.93f)))))))) + (vec3<f32>(0.43005696f, 0.97330403f, 0.15663588f) * ((0.05f * (1f - smoothstep(0.84f, 1f, _e305))) + (0.15f * exp((-18f * abs((_e305 - 0.93f)))))))) + (vec3<f32>(0.099372774f, 0.9305695f, 0.53004235f) * ((0.05f * (1f - smoothstep(0.84f, 1f, _e321))) + (0.15f * exp((-18f * abs((_e321 - 0.93f)))))))) + (vec3<f32>(0.07370728f, 0.5901098f, 0.89616656f) * ((0.05f * (1f - smoothstep(0.84f, 1f, _e337))) + (0.15f * exp((-18f * abs((_e337 - 0.93f)))))))) + (vec3<f32>(0.3716718f, 0.19880983f, 0.9895129f) * ((0.05f * (1f - smoothstep(0.84f, 1f, _e353))) + (0.15f * exp((-18f * abs((_e353 - 0.93f))))))));
                    phi_1428_ = _e193;
                } else {
                    if (_e210 == 54i) {
                        let _e367 = radians(_e190.y);
                        let _e371 = vec2<f32>(cos(_e367), -(sin(_e367)));
                        let _e376 = (dot(_e199, _e371) + dot((_e198 * 0.5f), abs(_e371)));
                        let _e378 = (_e199.y * 4f);
                        let _e387 = vec2<f32>((_e199.x * 7f), (_e378 + _e206));
                        let _e389 = vec2<i32>(floor(_e387));
                        let _e390 = fract(_e387);
                        let _e394 = ((_e390 * _e390) * (vec2<f32>(3f, 3f) - (_e390 * 2f)));
                        let _e404 = Controls._C[3i];
                        let _e406 = (u32(_e404) * 2246822507u);
                        let _e407 = (((bitcast<u32>(_e389.x) * 1367130551u) ^ (bitcast<u32>(_e389.y) * 2654435769u)) ^ _e406);
                        let _e411 = ((_e407 ^ (_e407 >> bitcast<u32>(16u))) * 2146121005u);
                        let _e415 = ((_e411 ^ (_e411 >> bitcast<u32>(15u))) * 2221713035u);
                        let _e423 = (_e389 + vec2<i32>(1i, 0i));
                        let _e431 = (((bitcast<u32>(_e423.x) * 1367130551u) ^ (bitcast<u32>(_e423.y) * 2654435769u)) ^ _e406);
                        let _e435 = ((_e431 ^ (_e431 >> bitcast<u32>(16u))) * 2146121005u);
                        let _e439 = ((_e435 ^ (_e435 >> bitcast<u32>(15u))) * 2221713035u);
                        let _e449 = (_e389 + vec2<i32>(0i, 1i));
                        let _e457 = (((bitcast<u32>(_e449.x) * 1367130551u) ^ (bitcast<u32>(_e449.y) * 2654435769u)) ^ _e406);
                        let _e461 = ((_e457 ^ (_e457 >> bitcast<u32>(16u))) * 2146121005u);
                        let _e465 = ((_e461 ^ (_e461 >> bitcast<u32>(15u))) * 2221713035u);
                        let _e473 = (_e389 + vec2<i32>(1i, 1i));
                        let _e481 = (((bitcast<u32>(_e473.x) * 1367130551u) ^ (bitcast<u32>(_e473.y) * 2654435769u)) ^ _e406);
                        let _e485 = ((_e481 ^ (_e481 >> bitcast<u32>(16u))) * 2146121005u);
                        let _e489 = ((_e485 ^ (_e485 >> bitcast<u32>(15u))) * 2221713035u);
                        let _e501 = ((0.68f + (0.35f * sin((_e378 + (_e206 * 2f))))) + (0.48f * mix(mix((f32(((_e415 ^ (_e415 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e439 ^ (_e439 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e394.x), mix((f32(((_e465 ^ (_e465 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e489 ^ (_e489 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e394.x), _e394.y)));
                        let _e502 = _e192.yzw;
                        phi_1425_ = (((_e502 * _e501) * exp(((_e376 * -1.72f) / _e190.z))) + (((_e502 * vec3<f32>(0.76f, 1.9f, 1f)) * exp((abs((_e376 - ((_e190.z * _e501) * 0.22f))) * -28f))) * 0.33f));
                        phi_1426_ = _e193;
                    } else {
                        if (_e210 == 55i) {
                            let _e521 = radians(_e190.y);
                            let _e539 = (abs((dot(_e199, vec2<f32>(cos(_e521), -(sin(_e521)))) - ((((fract(_e206) * (((2f * _e190.z) + 1f) + _e197)) - _e190.z) - 0.5f) - (0.5f * _e197)))) / _e190.z);
                            phi_1423_ = (_e192.yzw * ((0.62f * exp(((-(_e539) * _e539) * 1.55f))) + (0.22f * exp((abs((_e539 - 1.33f)) * -9f)))));
                            phi_1424_ = _e193;
                        } else {
                            if (_e210 == 56i) {
                                let _e555 = select(2i, 3i, (_e192.x >= 0.5f));
                                phi_580_ = 0i;
                                phi_583_ = vec3<f32>(0f, 0f, 0f);
                                loop {
                                    let _e557 = phi_580_;
                                    let _e559 = phi_583_;
                                    local_2 = _e559;
                                    if (_e557 < _e555) {
                                        let _e566 = radians((_e190.w + (f32(_e557) * (180f / f32(_e555)))));
                                        phi_584_ = _e559;
                                        phi_606_ = -8i;
                                        loop {
                                            let _e577 = phi_584_;
                                            let _e579 = phi_606_;
                                            local_1 = _e577;
                                            if (_e579 <= 8i) {
                                                continue;
                                            } else {
                                                break;
                                            }
                                            continuing {
                                                let _e584 = (_e173 + (((((vec2<f32>(cos(_e566), -(sin(_e566))) * _e190.y) / _e172) * (_e162 * 0.0009259259f)) * f32(_e579)) * vec2<f32>(0.125f, 0.125f)));
                                                let _e589 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e584.x, (1f - _e584.y)), 0f);
                                                let _e594 = (_e589.xyz / vec3(max(0.000001f, _e589.w)));
                                                let _e599 = vec4<f32>(_e594.x, _e594.y, _e594.z, _e589.w).xyz;
                                                phi_584_ = (_e577 + ((((_e599 * smoothstep((_e190.z - 0.07f), (_e190.z + 0.07f), dot(_e599, vec3<f32>(0.2126f, 0.7152f, 0.0722f)))) * _e589.w) * (1f - (f32(abs(_e579)) * 0.11111111f))) * vec3<f32>(0.07692308f, 0.07692308f, 0.07692308f)));
                                                phi_606_ = (_e579 + 1i);
                                            }
                                        }
                                        continue;
                                    } else {
                                        break;
                                    }
                                    continuing {
                                        phi_580_ = (_e557 + 1i);
                                        let _e1480 = local_1;
                                        phi_583_ = _e1480;
                                    }
                                }
                                let _e1491 = local_2;
                                phi_1421_ = _e1491;
                                phi_1422_ = _e193;
                            } else {
                                if (_e210 == 57i) {
                                    let _e618 = radians(_e190.z);
                                    let _e619 = sin(_e618);
                                    let _e620 = cos(_e618);
                                    let _e633 = ((vec2<f32>(((_e199.x * _e620) - (_e199.y * _e619)), ((_e199.y * _e620) + (_e199.x * _e619))) * vec2<f32>(5f, 8f)) / vec2(_e190.y));
                                    let _e640 = ((_e633 * 2f) + vec2((0.5f * _e206)));
                                    let _e642 = vec2<i32>(floor(_e640));
                                    let _e643 = fract(_e640);
                                    let _e647 = ((_e643 * _e643) * (vec2<f32>(3f, 3f) - (_e643 * 2f)));
                                    let _e657 = Controls._C[3i];
                                    let _e659 = (u32(_e657) * 2246822507u);
                                    let _e660 = (((bitcast<u32>(_e642.x) * 1367130551u) ^ (bitcast<u32>(_e642.y) * 2654435769u)) ^ _e659);
                                    let _e664 = ((_e660 ^ (_e660 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e668 = ((_e664 ^ (_e664 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e676 = (_e642 + vec2<i32>(1i, 0i));
                                    let _e684 = (((bitcast<u32>(_e676.x) * 1367130551u) ^ (bitcast<u32>(_e676.y) * 2654435769u)) ^ _e659);
                                    let _e688 = ((_e684 ^ (_e684 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e692 = ((_e688 ^ (_e688 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e702 = (_e642 + vec2<i32>(0i, 1i));
                                    let _e710 = (((bitcast<u32>(_e702.x) * 1367130551u) ^ (bitcast<u32>(_e702.y) * 2654435769u)) ^ _e659);
                                    let _e714 = ((_e710 ^ (_e710 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e718 = ((_e714 ^ (_e714 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e726 = (_e642 + vec2<i32>(1i, 1i));
                                    let _e734 = (((bitcast<u32>(_e726.x) * 1367130551u) ^ (bitcast<u32>(_e726.y) * 2654435769u)) ^ _e659);
                                    let _e738 = ((_e734 ^ (_e734 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e742 = ((_e738 ^ (_e738 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e754 = ((_e633 + vec2((0.33f * _e206))) + vec2(mix(mix((f32(((_e668 ^ (_e668 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e692 ^ (_e692 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e647.x), mix((f32(((_e718 ^ (_e718 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e742 ^ (_e742 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e647.x), _e647.y)));
                                    let _e756 = vec2<i32>(floor(_e754));
                                    let _e757 = fract(_e754);
                                    let _e761 = ((_e757 * _e757) * (vec2<f32>(3f, 3f) - (_e757 * 2f)));
                                    let _e769 = (((bitcast<u32>(_e756.x) * 1367130551u) ^ (bitcast<u32>(_e756.y) * 2654435769u)) ^ _e659);
                                    let _e773 = ((_e769 ^ (_e769 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e777 = ((_e773 ^ (_e773 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e785 = (_e756 + vec2<i32>(1i, 0i));
                                    let _e793 = (((bitcast<u32>(_e785.x) * 1367130551u) ^ (bitcast<u32>(_e785.y) * 2654435769u)) ^ _e659);
                                    let _e797 = ((_e793 ^ (_e793 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e801 = ((_e797 ^ (_e797 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e811 = (_e756 + vec2<i32>(0i, 1i));
                                    let _e819 = (((bitcast<u32>(_e811.x) * 1367130551u) ^ (bitcast<u32>(_e811.y) * 2654435769u)) ^ _e659);
                                    let _e823 = ((_e819 ^ (_e819 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e827 = ((_e823 ^ (_e823 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e835 = (_e756 + vec2<i32>(1i, 1i));
                                    let _e843 = (((bitcast<u32>(_e835.x) * 1367130551u) ^ (bitcast<u32>(_e835.y) * 2654435769u)) ^ _e659);
                                    let _e847 = ((_e843 ^ (_e843 >> bitcast<u32>(16u))) * 2146121005u);
                                    let _e851 = ((_e847 ^ (_e847 >> bitcast<u32>(15u))) * 2221713035u);
                                    let _e862 = smoothstep(0.34f, 0.65f, mix(mix((f32(((_e777 ^ (_e777 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e801 ^ (_e801 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e761.x), mix((f32(((_e827 ^ (_e827 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e851 ^ (_e851 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e761.x), _e761.y));
                                    phi_1419_ = (mix(vec3<f32>(0.32f, 0.32f, 0.34f), vec3<f32>(0.53f, 0.29f, 0.08f), vec3(_e192.y)) * _e862);
                                    phi_1420_ = (_e193 * (0.65f + (0.35f * _e862)));
                                } else {
                                    if (_e210 == 58i) {
                                        let _e872 = radians(_e190.w);
                                        phi_1417_ = vec3<f32>(0f, 0f, 0f);
                                        phi_1418_ = (_e193 * smoothstep((-0.001f - _e192.y), (0.001f + _e192.y), ((abs((fract(((dot((_e199 * 1080f), vec2<f32>(cos(_e872), -(sin(_e872)))) / _e190.y) + _e192.x)) - 0.5f)) * 2f) - _e190.z)));
                                    } else {
                                        if (_e210 == 59i) {
                                            let _e897 = ((_e173 - vec2<f32>(_e190.z, (1f - _e190.w))) * _e198);
                                            let _e899 = radians(_e190.y);
                                            let _e916 = (1f - smoothstep((_e192.x * (1f - _e192.y)), (_e192.x + 0.01f), degrees(acos(clamp((dot(_e897, vec2<f32>(cos(_e899), -(sin(_e899)))) / max(0.0001f, length(_e897))), -1f, 1f)))));
                                            phi_1415_ = (vec3<f32>(1f, 0.96f, 0.86f) * (_e916 * _e192.z));
                                            phi_1416_ = (_e193 * (0.31f + (0.69f * _e916)));
                                        } else {
                                            if (_e210 == 60i) {
                                                let _e931 = (_e162 * 0.0009259259f);
                                                let _e932 = ((vec2(_e190.y) / _e172) * _e931);
                                                let _e933 = (_e173 - _e932);
                                                let _e938 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e933.x, (1f - _e933.y)), 0f);
                                                let _e943 = (_e938.xyz / vec3(max(0.000001f, _e938.w)));
                                                let _e949 = (vec4<f32>(_e943.x, _e943.y, _e943.z, _e938.w).xyz * _e938.w);
                                                let _e954 = (_e173 + _e932);
                                                let _e959 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e954.x, (1f - _e954.y)), 0f);
                                                let _e964 = (_e959.xyz / vec3(max(0.000001f, _e959.w)));
                                                let _e970 = (vec4<f32>(_e964.x, _e964.y, _e964.z, _e959.w).xyz * _e959.w);
                                                let _e979 = (_e173 + vec2<f32>(_e932.x, -(_e932.y)));
                                                let _e984 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e979.x, (1f - _e979.y)), 0f);
                                                let _e989 = (_e984.xyz / vec3(max(0.000001f, _e984.w)));
                                                let _e995 = (vec4<f32>(_e989.x, _e989.y, _e989.z, _e984.w).xyz * _e984.w);
                                                let _e1002 = (_e173 + vec2<f32>(-(_e932.x), _e932.y));
                                                let _e1007 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1002.x, (1f - _e1002.y)), 0f);
                                                let _e1012 = (_e1007.xyz / vec3(max(0.000001f, _e1007.w)));
                                                let _e1018 = (vec4<f32>(_e1012.x, _e1012.y, _e1012.z, _e1007.w).xyz * _e1007.w);
                                                let _e1034 = ((vec2((_e190.y * 2.4f)) / _e172) * _e931);
                                                let _e1035 = (_e173 - _e1034);
                                                let _e1040 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1035.x, (1f - _e1035.y)), 0f);
                                                let _e1045 = (_e1040.xyz / vec3(max(0.000001f, _e1040.w)));
                                                let _e1051 = (vec4<f32>(_e1045.x, _e1045.y, _e1045.z, _e1040.w).xyz * _e1040.w);
                                                let _e1056 = (_e173 + _e1034);
                                                let _e1061 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1056.x, (1f - _e1056.y)), 0f);
                                                let _e1066 = (_e1061.xyz / vec3(max(0.000001f, _e1061.w)));
                                                let _e1072 = (vec4<f32>(_e1066.x, _e1066.y, _e1066.z, _e1061.w).xyz * _e1061.w);
                                                let _e1081 = (_e173 + vec2<f32>(_e1034.x, -(_e1034.y)));
                                                let _e1086 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1081.x, (1f - _e1081.y)), 0f);
                                                let _e1091 = (_e1086.xyz / vec3(max(0.000001f, _e1086.w)));
                                                let _e1097 = (vec4<f32>(_e1091.x, _e1091.y, _e1091.z, _e1086.w).xyz * _e1086.w);
                                                let _e1104 = (_e173 + vec2<f32>(-(_e1034.x), _e1034.y));
                                                let _e1109 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e1104.x, (1f - _e1104.y)), 0f);
                                                let _e1114 = (_e1109.xyz / vec3(max(0.000001f, _e1109.w)));
                                                let _e1120 = (vec4<f32>(_e1114.x, _e1114.y, _e1114.z, _e1109.w).xyz * _e1109.w);
                                                let _e1141 = Controls._A[0i];
                                                let _e1144 = mix(_e193, clamp(((_e193 * (1f - _e190.z)) + ((_e192.xyz * (dot((abs((vec4<f32>(_e949.x, _e949.y, _e949.z, _e938.w) - vec4<f32>(_e970.x, _e970.y, _e970.z, _e959.w)).xyz) + abs((vec4<f32>(_e1018.x, _e1018.y, _e1018.z, _e1007.w) - vec4<f32>(_e995.x, _e995.y, _e995.z, _e984.w)).xyz)), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) + (0.24f * dot((abs((vec4<f32>(_e1051.x, _e1051.y, _e1051.z, _e1040.w) - vec4<f32>(_e1072.x, _e1072.y, _e1072.z, _e1061.w)).xyz) + abs((vec4<f32>(_e1120.x, _e1120.y, _e1120.z, _e1109.w) - vec4<f32>(_e1097.x, _e1097.y, _e1097.z, _e1086.w)).xyz)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))))) * _e190.w)), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e1141, 0f, 1f)));
                                                phi_1445_ = vec4<f32>(_e1144.x, _e1144.y, _e1144.z, _e179.w);
                                                break;
                                            }
                                            let _e1150 = radians(_e190.z);
                                            let _e1151 = sin(_e1150);
                                            let _e1152 = cos(_e1150);
                                            let _e1164 = (vec2<f32>(((_e199.x * _e1152) - (_e199.y * _e1151)), ((_e199.y * _e1152) + (_e199.x * _e1151))) / vec2(_e190.y));
                                            let _e1168 = ((_e1164 * vec2<f32>(4f, 0.5f)) + vec2((_e206 * 0.33f)));
                                            let _e1170 = vec2<i32>(floor(_e1168));
                                            let _e1171 = fract(_e1168);
                                            let _e1175 = ((_e1171 * _e1171) * (vec2<f32>(3f, 3f) - (_e1171 * 2f)));
                                            let _e1185 = Controls._C[3i];
                                            let _e1187 = (u32(_e1185) * 2246822507u);
                                            let _e1188 = (((bitcast<u32>(_e1170.x) * 1367130551u) ^ (bitcast<u32>(_e1170.y) * 2654435769u)) ^ _e1187);
                                            let _e1192 = ((_e1188 ^ (_e1188 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1196 = ((_e1192 ^ (_e1192 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1204 = (_e1170 + vec2<i32>(1i, 0i));
                                            let _e1212 = (((bitcast<u32>(_e1204.x) * 1367130551u) ^ (bitcast<u32>(_e1204.y) * 2654435769u)) ^ _e1187);
                                            let _e1216 = ((_e1212 ^ (_e1212 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1220 = ((_e1216 ^ (_e1216 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1230 = (_e1170 + vec2<i32>(0i, 1i));
                                            let _e1238 = (((bitcast<u32>(_e1230.x) * 1367130551u) ^ (bitcast<u32>(_e1230.y) * 2654435769u)) ^ _e1187);
                                            let _e1242 = ((_e1238 ^ (_e1238 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1246 = ((_e1242 ^ (_e1242 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1254 = (_e1170 + vec2<i32>(1i, 1i));
                                            let _e1262 = (((bitcast<u32>(_e1254.x) * 1367130551u) ^ (bitcast<u32>(_e1254.y) * 2654435769u)) ^ _e1187);
                                            let _e1266 = ((_e1262 ^ (_e1262 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1270 = ((_e1266 ^ (_e1266 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1280 = mix(mix((f32(((_e1196 ^ (_e1196 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1220 ^ (_e1220 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1175.x), mix((f32(((_e1246 ^ (_e1246 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1270 ^ (_e1270 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1175.x), _e1175.y);
                                            let _e1290 = ((_e1164.y + (0.25f * sin(((_e1164.x * 6f) + _e206)))) + (0.33f * (_e1280 - 0.5f)));
                                            let _e1295 = vec2<f32>((_e1164.x * 92f), _e206);
                                            let _e1297 = vec2<i32>(floor(_e1295));
                                            let _e1298 = fract(_e1295);
                                            let _e1302 = ((_e1298 * _e1298) * (vec2<f32>(3f, 3f) - (_e1298 * 2f)));
                                            let _e1310 = (((bitcast<u32>(_e1297.x) * 1367130551u) ^ (bitcast<u32>(_e1297.y) * 2654435769u)) ^ _e1187);
                                            let _e1314 = ((_e1310 ^ (_e1310 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1318 = ((_e1314 ^ (_e1314 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1326 = (_e1297 + vec2<i32>(1i, 0i));
                                            let _e1334 = (((bitcast<u32>(_e1326.x) * 1367130551u) ^ (bitcast<u32>(_e1326.y) * 2654435769u)) ^ _e1187);
                                            let _e1338 = ((_e1334 ^ (_e1334 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1342 = ((_e1338 ^ (_e1338 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1352 = (_e1297 + vec2<i32>(0i, 1i));
                                            let _e1360 = (((bitcast<u32>(_e1352.x) * 1367130551u) ^ (bitcast<u32>(_e1352.y) * 2654435769u)) ^ _e1187);
                                            let _e1364 = ((_e1360 ^ (_e1360 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1368 = ((_e1364 ^ (_e1364 >> bitcast<u32>(15u))) * 2221713035u);
                                            let _e1376 = (_e1297 + vec2<i32>(1i, 1i));
                                            let _e1384 = (((bitcast<u32>(_e1376.x) * 1367130551u) ^ (bitcast<u32>(_e1376.y) * 2654435769u)) ^ _e1187);
                                            let _e1388 = ((_e1384 ^ (_e1384 >> bitcast<u32>(16u))) * 2146121005u);
                                            let _e1392 = ((_e1388 ^ (_e1388 >> bitcast<u32>(15u))) * 2221713035u);
                                            phi_1415_ = ((vec3<f32>(0.52f, 0.52f, 0.52f) + (cos(((vec3(((_e192.y + (_e1290 * 0.72f)) + (_e1280 * 0.26f))) + vec3<f32>(0f, 0.66667f, 0.33333f)) * 6.2831855f)) * 0.48f)) * (exp((abs(_e1290) * -7f)) * (0.23f + (0.88f * mix(mix((f32(((_e1318 ^ (_e1318 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1342 ^ (_e1342 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1302.x), mix((f32(((_e1368 ^ (_e1368 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), (f32(((_e1392 ^ (_e1392 >> bitcast<u32>(16u))) >> bitcast<u32>(8u))) * 0.000000059604645f), _e1302.x), _e1302.y)))));
                                            phi_1416_ = _e193;
                                        }
                                        let _e1419 = phi_1415_;
                                        let _e1421 = phi_1416_;
                                        phi_1417_ = _e1419;
                                        phi_1418_ = _e1421;
                                    }
                                    let _e1423 = phi_1417_;
                                    let _e1425 = phi_1418_;
                                    phi_1419_ = _e1423;
                                    phi_1420_ = _e1425;
                                }
                                let _e1427 = phi_1419_;
                                let _e1429 = phi_1420_;
                                phi_1421_ = _e1427;
                                phi_1422_ = _e1429;
                            }
                            let _e1431 = phi_1421_;
                            let _e1433 = phi_1422_;
                            phi_1423_ = _e1431;
                            phi_1424_ = _e1433;
                        }
                        let _e1435 = phi_1423_;
                        let _e1437 = phi_1424_;
                        phi_1425_ = _e1435;
                        phi_1426_ = _e1437;
                    }
                    let _e1439 = phi_1425_;
                    let _e1441 = phi_1426_;
                    phi_1427_ = _e1439;
                    phi_1428_ = _e1441;
                }
                let _e1443 = phi_1427_;
                let _e1445 = phi_1428_;
                phi_1429_ = _e1443;
                phi_1430_ = _e1445;
            }
            let _e1447 = phi_1429_;
            let _e1449 = phi_1430_;
            let _e1457 = Controls._A[0i];
            let _e1460 = mix(_e193, clamp((_e1449 + ((vec3<f32>(1f, 1f, 1f) - _e1449) * clamp(_e1447, vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)))), vec3<f32>(0f, 0f, 0f), vec3<f32>(1f, 1f, 1f)), vec3(clamp(_e1457, 0f, 1f)));
            phi_1445_ = vec4<f32>(_e1460.x, _e1460.y, _e1460.z, _e179.w);
            break;
        }
    }
    let _e1466 = phi_1445_;
    let _e1469 = (_e1466.xyz * _e1466.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e1469.x, _e1469.y, _e1469.z, _e1466.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
