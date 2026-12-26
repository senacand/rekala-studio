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
    var phi_887_: vec4<f32>;
    var phi_890_: i32;
    var local: vec4<f32>;
    var phi_2338_: vec4<f32>;
    var phi_2522_: vec2<f32>;
    var phi_2546_: vec2<f32>;
    var phi_2598_: vec4<f32>;

    let _e200 = global;
    let _e204 = Controls._Size[1i];
    let _e213 = Controls._Size;
    let _e214 = _e213.xy;
    let _e215 = (vec4<f32>(_e200.x, (_e204 - _e200.y), _e200.z, _e200.w).xy / _e214);
    switch bitcast<i32>(0u) {
        default: {
            let _e220 = vec2<f32>(_e215.x, (1f - _e215.y));
            let _e221 = textureSampleLevel(_Source, sampler_Source, _e220, 0f);
            let _e226 = (_e221.xyz / vec3(max(0.000001f, _e221.w)));
            let _e230 = vec4<f32>(_e226.x, _e226.y, _e226.z, _e221.w);
            let _e232 = Controls._A;
            let _e234 = Controls._B;
            let _e238 = vec2<f32>(_e232.z, (1f - _e232.w));
            let _e242 = Controls._Size[2i];
            let _e243 = vec2<f32>(_e242, 1f);
            let _e244 = ((_e215 - _e238) * _e243);
            let _e247 = Controls.Clock[2i];
            let _e248 = i32(_e247);
            if (_e248 == 42i) {
                let _e2456 = (6.2831855f / _e232.y);
                let _e2469 = (abs((fract((((atan2(_e244.y, (_e244.x + 0.00000001f)) + radians(_e234.x)) / _e2456) + 0.5f)) - 0.5f)) * _e2456);
                phi_2546_ = ((vec2<f32>(cos(_e2469), sin(_e2469)) * length(_e244)) / vec2(_e234.y));
            } else {
                if (_e248 == 43i) {
                    let _e2437 = (1f - smoothstep(0f, _e234.x, length(_e244)));
                    let _e2441 = ((radians(_e232.y) * _e2437) * _e2437);
                    let _e2442 = sin(_e2441);
                    let _e2443 = cos(_e2441);
                    phi_2522_ = vec2<f32>(((_e244.x * _e2443) - (_e244.y * _e2442)), ((_e244.y * _e2443) + (_e244.x * _e2442)));
                } else {
                    if (_e248 == 44i) {
                    } else {
                        if (_e248 == 45i) {
                            let _e2311 = radians(_e232.w);
                            let _e2315 = vec2<f32>(cos(_e2311), -(sin(_e2311)));
                            let _e2328 = ((((_e2315 * _e232.y) * ((2f * fract((dot(((_e215 * _e243) * 1080f), _e2315) / _e232.z))) - 1f)) / _e214) * (_e204 * 0.0009259259f));
                            let _e2335 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + _e2328) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                            let _e2340 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2335.x, (1f - _e2335.y)), 0f);
                            let _e2347 = vec4<f32>(f32(), (_e2340.xyz / vec3(max(0.000001f, _e2340.w))).y, f32(), _e2340.w);
                            let _e2357 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e2328 * (1f + _e234.x))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                            let _e2362 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2357.x, (1f - _e2357.y)), 0f);
                            let _e2373 = vec4<f32>((_e2362.xyz / vec3(max(0.000001f, _e2362.w))).x, _e2347.y, _e2347.z, _e2347.w);
                            let _e2382 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e2328 * (1f - _e234.x))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                            let _e2387 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2382.x, (1f - _e2382.y)), 0f);
                            let _e2401 = (_e230.xyz * _e221.w);
                            let _e2407 = (vec4<f32>(_e2373.x, _e2373.y, (_e2387.xyz / vec3(max(0.000001f, _e2387.w))).z, _e2373.w).xyz * _e2340.w);
                            let _e2414 = mix(vec4<f32>(_e2401.x, _e2401.y, _e2401.z, _e221.w), vec4<f32>(_e2407.x, _e2407.y, _e2407.z, _e2340.w), vec4(clamp(_e232.x, 0f, 1f)));
                            let _e2419 = (_e2414.xyz / vec3(max(_e2414.w, 0.000001f)));
                            phi_2598_ = vec4<f32>(_e2419.x, _e2419.y, _e2419.z, _e2414.w);
                            break;
                        } else {
                            if (_e248 == 46i) {
                                let _e996 = ((_e220 - vec2<f32>(0.5f, 0.5f)) * _e243);
                                let _e999 = Controls.Clock[0i];
                                let _e1002 = Controls._A[3i];
                                let _e1006 = Controls._B[0i];
                                let _e1007 = ((_e999 * _e1002) + _e1006);
                                let _e1010 = Controls._A[1i];
                                let _e1011 = max(0.075f, _e1010);
                                let _e1015 = Controls._C[2i];
                                let _e1016 = (13.21f + _e1015);
                                let _e1017 = (_e996 * (8.5f / _e1011));
                                let _e1019 = floor(_e1017.x);
                                let _e1023 = fract((vec2<f32>(_e1019, _e1016).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1028 = (_e1023 + vec3(dot(_e1023, (_e1023.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1034 = fract(((_e1028.x + _e1028.y) * _e1028.z));
                                let _e1035 = (_e1034 * 6.2831855f);
                                let _e1039 = ((_e1007 * (0.7f + (1.31f * _e1034))) + _e1035);
                                let _e1040 = (_e1039 * 2f);
                                let _e1041 = sin(_e1040);
                                let _e1052 = ((_e1017.y - (((_e1039 - (0.65f * _e1041)) + (0.086f * sin((_e1039 * 4f)))) + (_e1034 * 28f))) * 0.25f);
                                let _e1056 = (vec2<f32>(_e1019, floor(_e1052)) + vec2(_e1016));
                                let _e1059 = fract((_e1056.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1064 = (_e1059 + vec3(dot(_e1059, (_e1059.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1070 = fract(((_e1064.x + _e1064.y) * _e1064.z));
                                let _e1074 = Controls._B[2i];
                                let _e1078 = Controls._C[3i];
                                let _e1079 = ((1.08f * _e1074) * _e1078);
                                let _e1080 = smoothstep(_e1070, (_e1070 + 0.08f), _e1079);
                                let _e1083 = ((fract(_e1052) * 4f) - 3.53f);
                                let _e1098 = fract(((_e1056 + vec2<f32>(8.4f, 8.4f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1103 = (_e1098 + vec3(dot(_e1098, (_e1098.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1112 = (((fract(_e1017.x) - 0.27f) - (0.46f * fract(((_e1103.x + _e1103.y) * _e1103.z)))) - ((0.054f * sin(((_e1017.y * 2.7f) + _e1035))) + (0.017f * sin(((_e1017.y * 5.8f) - _e1035)))));
                                let _e1116 = fract(((_e1056 + vec2<f32>(4.32f, 4.32f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1121 = (_e1116 + vec3(dot(_e1116, (_e1116.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1129 = (0.057f + (0.102f * fract(((_e1121.x + _e1121.y) * _e1121.z))));
                                let _e1132 = (_e1129 * (1f + (0.18f * _e1041)));
                                let _e1133 = (_e1112 / _e1132);
                                let _e1138 = (_e1083 / (_e1129 * (1.48f - (0.33f * cos(_e1040)))));
                                let _e1139 = vec2<f32>(_e1133, _e1138);
                                let _e1144 = (_e1133 * (1f + (0.17f * clamp(-(_e1138), 0f, 1f))));
                                let _e1147 = vec2<f32>(_e1144, _e1139.y);
                                let _e1151 = clamp(((10.115001f / _e1011) / (_e1132 * _e204)), 0.04f, 1f);
                                let _e1152 = dot(_e1147, _e1147);
                                let _e1158 = (_e1147 - vec2<f32>(-0.33f, -0.48f));
                                let _e1162 = (_e1152 - 0.68f);
                                let _e1175 = (_e1147 * (0.37f + (0.54f * _e1152)));
                                let _e1179 = (vec4<f32>(_e1175.x, _e1175.y, 1f, (((0.82f * exp2((-24f * dot(_e1158, _e1158)))) + (exp2(((-19f * _e1162) * _e1162)) * ((0.38f * _e1138) + (0.18f * _e1144)))) - 0.14f)) * (_e1080 * (1f - smoothstep((1f - _e1151), (1f + _e1151), _e1152))));
                                let _e1187 = Controls._C[0i];
                                let _e1188 = (((_e1080 * smoothstep(-3.52f, -0.45f, _e1083)) * (1f - smoothstep(-0.18f, 0.02f, _e1083))) * _e1187);
                                let _e1195 = ((_e1017.y * 3.87f) + _e1035);
                                let _e1201 = fract((vec2<f32>((_e1019 + _e1016), floor(_e1195)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1206 = (_e1201 + vec3(dot(_e1201, (_e1201.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1212 = fract(((_e1206.x + _e1206.y) * _e1206.z));
                                let _e1224 = (vec2<f32>((_e1112 + ((_e1212 - 0.5f) * 0.05f)), ((fract(_e1195) - 0.5f) * 0.255f)) / vec2((_e1129 * (0.12f + (0.28f * _e1212)))));
                                let _e1232 = min(1f, (_e1151 * 3f));
                                let _e1233 = dot(_e1224, _e1224);
                                let _e1239 = (_e1224 - vec2<f32>(-0.33f, -0.48f));
                                let _e1243 = (_e1233 - 0.68f);
                                let _e1258 = (_e1224 * (0.37f + (0.54f * _e1233)));
                                let _e1270 = (_e1179 + ((((vec4<f32>(_e1258.x, _e1258.y, 1f, (((0.82f * exp2((-24f * dot(_e1239, _e1239)))) + (exp2(((-19f * _e1243) * _e1243)) * ((0.38f * _e1224.y) + (0.18f * _e1224.x)))) - 0.14f)) * (_e1188 * (1f - smoothstep((1f - _e1232), (1f + _e1232), _e1233)))) * 0.79f) + (vec4<f32>(_e1133, -0.1f, 0.37f, 0.1f) * (exp2((((-25f * _e1112) * _e1112) / (_e1132 * _e1132))) * _e1188))) * (1f - _e1179.z)));
                                let _e1273 = (73.12f + _e1015);
                                let _e1274 = (_e996 * (14.3f / _e1011));
                                let _e1276 = floor(_e1274.x);
                                let _e1280 = fract((vec2<f32>(_e1276, _e1273).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1285 = (_e1280 + vec3(dot(_e1280, (_e1280.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1291 = fract(((_e1285.x + _e1285.y) * _e1285.z));
                                let _e1292 = (_e1291 * 6.2831855f);
                                let _e1296 = (((_e1007 * 0.77f) * (0.7f + (1.31f * _e1291))) + _e1292);
                                let _e1297 = (_e1296 * 2f);
                                let _e1298 = sin(_e1297);
                                let _e1309 = ((_e1274.y - (((_e1296 - (0.65f * _e1298)) + (0.086f * sin((_e1296 * 4f)))) + (_e1291 * 28f))) * 0.25f);
                                let _e1313 = (vec2<f32>(_e1276, floor(_e1309)) + vec2(_e1273));
                                let _e1316 = fract((_e1313.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1321 = (_e1316 + vec3(dot(_e1316, (_e1316.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1327 = fract(((_e1321.x + _e1321.y) * _e1321.z));
                                let _e1329 = smoothstep(_e1327, (_e1327 + 0.08f), _e1079);
                                let _e1332 = ((fract(_e1309) * 4f) - 3.53f);
                                let _e1347 = fract(((_e1313 + vec2<f32>(8.4f, 8.4f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1352 = (_e1347 + vec3(dot(_e1347, (_e1347.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1361 = (((fract(_e1274.x) - 0.27f) - (0.46f * fract(((_e1352.x + _e1352.y) * _e1352.z)))) - ((0.054f * sin(((_e1274.y * 2.7f) + _e1292))) + (0.017f * sin(((_e1274.y * 5.8f) - _e1292)))));
                                let _e1365 = fract(((_e1313 + vec2<f32>(4.32f, 4.32f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1370 = (_e1365 + vec3(dot(_e1365, (_e1365.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1378 = (0.057f + (0.102f * fract(((_e1370.x + _e1370.y) * _e1370.z))));
                                let _e1381 = (_e1378 * (1f + (0.18f * _e1298)));
                                let _e1382 = (_e1361 / _e1381);
                                let _e1387 = (_e1332 / (_e1378 * (1.48f - (0.33f * cos(_e1297)))));
                                let _e1388 = vec2<f32>(_e1382, _e1387);
                                let _e1393 = (_e1382 * (1f + (0.17f * clamp(-(_e1387), 0f, 1f))));
                                let _e1396 = vec2<f32>(_e1393, _e1388.y);
                                let _e1400 = clamp(((17.017f / _e1011) / (_e1381 * _e204)), 0.04f, 1f);
                                let _e1401 = dot(_e1396, _e1396);
                                let _e1407 = (_e1396 - vec2<f32>(-0.33f, -0.48f));
                                let _e1411 = (_e1401 - 0.68f);
                                let _e1424 = (_e1396 * (0.37f + (0.54f * _e1401)));
                                let _e1428 = (vec4<f32>(_e1424.x, _e1424.y, 1f, (((0.82f * exp2((-24f * dot(_e1407, _e1407)))) + (exp2(((-19f * _e1411) * _e1411)) * ((0.38f * _e1387) + (0.18f * _e1393)))) - 0.14f)) * (_e1329 * (1f - smoothstep((1f - _e1400), (1f + _e1400), _e1401))));
                                let _e1434 = (((_e1329 * smoothstep(-3.52f, -0.45f, _e1332)) * (1f - smoothstep(-0.18f, 0.02f, _e1332))) * _e1187);
                                let _e1441 = ((_e1274.y * 3.87f) + _e1292);
                                let _e1447 = fract((vec2<f32>((_e1276 + _e1273), floor(_e1441)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1452 = (_e1447 + vec3(dot(_e1447, (_e1447.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1458 = fract(((_e1452.x + _e1452.y) * _e1452.z));
                                let _e1470 = (vec2<f32>((_e1361 + ((_e1458 - 0.5f) * 0.05f)), ((fract(_e1441) - 0.5f) * 0.255f)) / vec2((_e1378 * (0.12f + (0.28f * _e1458)))));
                                let _e1478 = min(1f, (_e1400 * 3f));
                                let _e1479 = dot(_e1470, _e1470);
                                let _e1485 = (_e1470 - vec2<f32>(-0.33f, -0.48f));
                                let _e1489 = (_e1479 - 0.68f);
                                let _e1504 = (_e1470 * (0.37f + (0.54f * _e1479)));
                                let _e1520 = (_e1270 + ((_e1428 + ((((vec4<f32>(_e1504.x, _e1504.y, 1f, (((0.82f * exp2((-24f * dot(_e1485, _e1485)))) + (exp2(((-19f * _e1489) * _e1489)) * ((0.38f * _e1470.y) + (0.18f * _e1470.x)))) - 0.14f)) * (_e1434 * (1f - smoothstep((1f - _e1478), (1f + _e1478), _e1479)))) * 0.79f) + (vec4<f32>(_e1382, -0.1f, 0.37f, 0.1f) * (exp2((((-25f * _e1361) * _e1361) / (_e1381 * _e1381))) * _e1434))) * (1f - _e1428.z))) * (1f - _e1270.z)));
                                let _e1522 = clamp(((_e1188 * (1f - smoothstep(0.52f, 1.34f, (abs(_e1112) / _e1132)))) + (_e1434 * (1f - smoothstep(0.52f, 1.34f, (abs(_e1361) / _e1381))))), 0f, 1f);
                                let _e1525 = Controls._B[3i];
                                let _e1526 = (_e1074 * _e1525);
                                let _e1530 = (_e996 * (8.7f / _e1011));
                                let _e1533 = (floor(_e1530) + vec2((49.8f + _e1015)));
                                let _e1536 = fract((_e1533.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1541 = (_e1536 + vec3(dot(_e1536, (_e1536.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1547 = fract(((_e1541.x + _e1541.y) * _e1541.z));
                                let _e1551 = fract(((_e1533 + vec2<f32>(51.67f, 51.67f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1556 = (_e1551 + vec3(dot(_e1551, (_e1551.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1562 = fract(((_e1556.x + _e1556.y) * _e1556.z));
                                let _e1567 = fract(((_e1533 - vec2<f32>(6.21f, 6.21f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1572 = (_e1567 + vec3(dot(_e1567, (_e1567.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1578 = fract(((_e1572.x + _e1572.y) * _e1572.z));
                                let _e1582 = fract(((_e1533 + vec2<f32>(12.34f, 12.34f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1587 = (_e1582 + vec3(dot(_e1582, (_e1582.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1593 = fract(((_e1587.x + _e1587.y) * _e1587.z));
                                let _e1600 = fract(((_e1533 + vec2<f32>(22.27f, 22.27f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1605 = (_e1600 + vec3(dot(_e1600, (_e1600.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1613 = fract((((_e1007 * 0.43f) * (0.041f + (0.055f * _e1593))) + fract(((_e1605.x + _e1605.y) * _e1605.z))));
                                let _e1627 = ((0.063f + ((0.157f * _e1593) * _e1593)) * mix(0.64f, 1f, smoothstep(0f, 0.6f, _e1613)));
                                let _e1634 = (fract(_e1530) - (vec2<f32>(0.5f, 0.5f) + ((vec2<f32>(_e1547, _e1562) - vec2<f32>(0.5f, 0.5f)) * (0.92f - (2.28f * _e1627)))));
                                let _e1641 = (_e1634.x + ((0.125f * _e1634.y) * ((_e1562 * 2f) - 1f)));
                                let _e1644 = (_e1634.y * (0.8f + (0.19f * _e1547)));
                                let _e1645 = vec2<f32>(_e1641, _e1644);
                                let _e1658 = clamp(((9.221999f / _e1011) / (_e204 * _e1627)), 0.05f, 1f);
                                let _e1660 = (vec2<f32>((_e1641 * (1f + (0.16f * clamp((-(_e1644) / _e1627), 0f, 1f)))), _e1645.y) / vec2(_e1627));
                                let _e1661 = dot(_e1660, _e1660);
                                let _e1667 = (_e1660 - vec2<f32>(-0.33f, -0.48f));
                                let _e1671 = (_e1661 - 0.68f);
                                let _e1686 = (_e1660 * (0.37f + (0.54f * _e1661)));
                                let _e1690 = (vec4<f32>(_e1686.x, _e1686.y, 1f, (((0.82f * exp2((-24f * dot(_e1667, _e1667)))) + (exp2(((-19f * _e1671) * _e1671)) * ((0.38f * _e1660.y) + (0.18f * _e1660.x)))) - 0.14f)) * (((smoothstep(_e1578, (_e1578 + 0.07f), (_e1074 * 0.5564f)) * smoothstep(0f, 0.08f, _e1613)) * (1f - smoothstep(0.76f, 1f, _e1613))) * (1f - smoothstep((1f - _e1658), (1f + _e1658), _e1661))));
                                let _e1694 = (_e1690.xy * (0.35f + (0.65f * _e1593)));
                                let _e1702 = (_e996 * (20.6f / _e1011));
                                let _e1705 = (floor(_e1702) + vec2((7.6f + _e1015)));
                                let _e1708 = fract((_e1705.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1713 = (_e1708 + vec3(dot(_e1708, (_e1708.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1719 = fract(((_e1713.x + _e1713.y) * _e1713.z));
                                let _e1723 = fract(((_e1705 + vec2<f32>(51.67f, 51.67f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1728 = (_e1723 + vec3(dot(_e1723, (_e1723.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1734 = fract(((_e1728.x + _e1728.y) * _e1728.z));
                                let _e1739 = fract(((_e1705 - vec2<f32>(6.21f, 6.21f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1744 = (_e1739 + vec3(dot(_e1739, (_e1739.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1750 = fract(((_e1744.x + _e1744.y) * _e1744.z));
                                let _e1754 = fract(((_e1705 + vec2<f32>(12.34f, 12.34f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1759 = (_e1754 + vec3(dot(_e1754, (_e1754.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1765 = fract(((_e1759.x + _e1759.y) * _e1759.z));
                                let _e1772 = fract(((_e1705 + vec2<f32>(22.27f, 22.27f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1777 = (_e1772 + vec3(dot(_e1772, (_e1772.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1785 = fract(((_e1007 * (0.041f + (0.055f * _e1765))) + fract(((_e1777.x + _e1777.y) * _e1777.z))));
                                let _e1799 = ((0.063f + ((0.157f * _e1765) * _e1765)) * mix(0.64f, 1f, smoothstep(0f, 0.6f, _e1785)));
                                let _e1806 = (fract(_e1702) - (vec2<f32>(0.5f, 0.5f) + ((vec2<f32>(_e1719, _e1734) - vec2<f32>(0.5f, 0.5f)) * (0.92f - (2.28f * _e1799)))));
                                let _e1813 = (_e1806.x + ((0.125f * _e1806.y) * ((_e1734 * 2f) - 1f)));
                                let _e1816 = (_e1806.y * (0.8f + (0.19f * _e1719)));
                                let _e1817 = vec2<f32>(_e1813, _e1816);
                                let _e1830 = clamp(((21.835999f / _e1011) / (_e204 * _e1799)), 0.05f, 1f);
                                let _e1832 = (vec2<f32>((_e1813 * (1f + (0.16f * clamp((-(_e1816) / _e1799), 0f, 1f)))), _e1817.y) / vec2(_e1799));
                                let _e1833 = dot(_e1832, _e1832);
                                let _e1839 = (_e1832 - vec2<f32>(-0.33f, -0.48f));
                                let _e1843 = (_e1833 - 0.68f);
                                let _e1858 = (_e1832 * (0.37f + (0.54f * _e1833)));
                                let _e1862 = (vec4<f32>(_e1858.x, _e1858.y, 1f, (((0.82f * exp2((-24f * dot(_e1839, _e1839)))) + (exp2(((-19f * _e1843) * _e1843)) * ((0.38f * _e1832.y) + (0.18f * _e1832.x)))) - 0.14f)) * (((smoothstep(_e1750, (_e1750 + 0.07f), (1.07f * _e1526)) * smoothstep(0f, 0.08f, _e1785)) * (1f - smoothstep(0.76f, 1f, _e1785))) * (1f - smoothstep((1f - _e1830), (1f + _e1830), _e1833))));
                                let _e1867 = (_e1862.xy * (0.57f * (0.35f + (0.65f * _e1765))));
                                let _e1876 = (vec4<f32>(_e1694.x, _e1694.y, _e1690.z, _e1690.w) + (vec4<f32>(_e1867.x, _e1867.y, _e1862.z, _e1862.w) * (1f - _e1690.z)));
                                let _e1879 = (_e996 * (41.7f / _e1011));
                                let _e1882 = (floor(_e1879) + vec2((81.3f + _e1015)));
                                let _e1885 = fract((_e1882.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1890 = (_e1885 + vec3(dot(_e1885, (_e1885.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1896 = fract(((_e1890.x + _e1890.y) * _e1890.z));
                                let _e1900 = fract(((_e1882 + vec2<f32>(51.67f, 51.67f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1905 = (_e1900 + vec3(dot(_e1900, (_e1900.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1911 = fract(((_e1905.x + _e1905.y) * _e1905.z));
                                let _e1916 = fract(((_e1882 - vec2<f32>(6.21f, 6.21f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1921 = (_e1916 + vec3(dot(_e1916, (_e1916.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1927 = fract(((_e1921.x + _e1921.y) * _e1921.z));
                                let _e1931 = fract(((_e1882 + vec2<f32>(12.34f, 12.34f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1936 = (_e1931 + vec3(dot(_e1931, (_e1931.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1942 = fract(((_e1936.x + _e1936.y) * _e1936.z));
                                let _e1949 = fract(((_e1882 + vec2<f32>(22.27f, 22.27f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                let _e1954 = (_e1949 + vec3(dot(_e1949, (_e1949.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                let _e1962 = fract(((_e1007 * (0.041f + (0.055f * _e1942))) + fract(((_e1954.x + _e1954.y) * _e1954.z))));
                                let _e1976 = ((0.063f + ((0.157f * _e1942) * _e1942)) * mix(0.64f, 1f, smoothstep(0f, 0.6f, _e1962)));
                                let _e1983 = (fract(_e1879) - (vec2<f32>(0.5f, 0.5f) + ((vec2<f32>(_e1896, _e1911) - vec2<f32>(0.5f, 0.5f)) * (0.92f - (2.28f * _e1976)))));
                                let _e1990 = (_e1983.x + ((0.125f * _e1983.y) * ((_e1911 * 2f) - 1f)));
                                let _e1993 = (_e1983.y * (0.8f + (0.19f * _e1896)));
                                let _e1994 = vec2<f32>(_e1990, _e1993);
                                let _e2007 = clamp(((44.202f / _e1011) / (_e204 * _e1976)), 0.05f, 1f);
                                let _e2009 = (vec2<f32>((_e1990 * (1f + (0.16f * clamp((-(_e1993) / _e1976), 0f, 1f)))), _e1994.y) / vec2(_e1976));
                                let _e2010 = dot(_e2009, _e2009);
                                let _e2016 = (_e2009 - vec2<f32>(-0.33f, -0.48f));
                                let _e2020 = (_e2010 - 0.68f);
                                let _e2035 = (_e2009 * (0.37f + (0.54f * _e2010)));
                                let _e2039 = (vec4<f32>(_e2035.x, _e2035.y, 1f, (((0.82f * exp2((-24f * dot(_e2016, _e2016)))) + (exp2(((-19f * _e2020) * _e2020)) * ((0.38f * _e2009.y) + (0.18f * _e2009.x)))) - 0.14f)) * (((smoothstep(_e1927, (_e1927 + 0.07f), (_e1526 * 0.8453001f)) * smoothstep(0f, 0.08f, _e1962)) * (1f - smoothstep(0.76f, 1f, _e1962))) * (1f - smoothstep((1f - _e2007), (1f + _e2007), _e2010))));
                                let _e2044 = (_e2039.xy * (0.27f * (0.35f + (0.65f * _e1942))));
                                let _e2060 = (_e1520 + (((_e1876 + ((vec4<f32>(_e2044.x, _e2044.y, _e2039.z, _e2039.w) * 0.69f) * (1f - _e1876.z))) * (1f - _e1520.z)) * (1f - _e1522)));
                                let _e2067 = Controls._A[2i];
                                let _e2070 = (_e204 * 0.0009259259f);
                                let _e2078 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 - (((vec2<f32>(_e2060.x, -(_e2060.y)) * _e2067) / _e214) * _e2070)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                let _e2083 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2078.x, (1f - _e2078.y)), 0f);
                                let _e2088 = (_e2083.xyz / vec3(max(0.000001f, _e2083.w)));
                                let _e2092 = vec4<f32>(_e2088.x, _e2088.y, _e2088.z, _e2083.w);
                                let _e2095 = Controls._C[1i];
                                let _e2101 = ((_e2095 * (1f - max(_e1522, clamp(_e2060.z, 0f, 1f)))) * _e1074);
                                phi_2338_ = _e2092;
                                if (_e2095 > 0f) {
                                    let _e2104 = ((vec2<f32>(2.7f, 1.48f) / _e214) * _e2070);
                                    let _e2111 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + _e2104) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e2116 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2111.x, (1f - _e2111.y)), 0f);
                                    let _e2121 = (_e2116.xyz / vec3(max(0.000001f, _e2116.w)));
                                    let _e2127 = (vec4<f32>(_e2121.x, _e2121.y, _e2121.z, _e2116.w).xyz * _e2116.w);
                                    let _e2138 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 - _e2104) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e2143 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2138.x, (1f - _e2138.y)), 0f);
                                    let _e2148 = (_e2143.xyz / vec3(max(0.000001f, _e2143.w)));
                                    let _e2154 = (vec4<f32>(_e2148.x, _e2148.y, _e2148.z, _e2143.w).xyz * _e2143.w);
                                    let _e2170 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + vec2<f32>(_e2104.x, -(_e2104.y))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e2175 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2170.x, (1f - _e2170.y)), 0f);
                                    let _e2180 = (_e2175.xyz / vec3(max(0.000001f, _e2175.w)));
                                    let _e2186 = (vec4<f32>(_e2180.x, _e2180.y, _e2180.z, _e2175.w).xyz * _e2175.w);
                                    let _e2200 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + vec2<f32>(-(_e2104.x), _e2104.y)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e2205 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2200.x, (1f - _e2200.y)), 0f);
                                    let _e2210 = (_e2205.xyz / vec3(max(0.000001f, _e2205.w)));
                                    let _e2216 = (vec4<f32>(_e2210.x, _e2210.y, _e2210.z, _e2205.w).xyz * _e2205.w);
                                    let _e2222 = ((((vec4<f32>(_e2127.x, _e2127.y, _e2127.z, _e2116.w) + vec4<f32>(_e2154.x, _e2154.y, _e2154.z, _e2143.w)) + vec4<f32>(_e2186.x, _e2186.y, _e2186.z, _e2175.w)) + vec4<f32>(_e2216.x, _e2216.y, _e2216.z, _e2205.w)) * 0.25f);
                                    let _e2227 = (_e2222.xyz / vec3(max(_e2222.w, 0.000001f)));
                                    let _e2235 = (_e2092.xyz * _e2083.w);
                                    let _e2241 = (vec4<f32>(_e2227.x, _e2227.y, _e2227.z, _e2222.w).xyz * _e2222.w);
                                    let _e2248 = mix(vec4<f32>(_e2235.x, _e2235.y, _e2235.z, _e2083.w), vec4<f32>(_e2241.x, _e2241.y, _e2241.z, _e2222.w), vec4(clamp(clamp((2f * _e2101), 0f, 1f), 0f, 1f)));
                                    let _e2253 = (_e2248.xyz / vec3(max(_e2248.w, 0.000001f)));
                                    let _e2257 = vec4<f32>(_e2253.x, _e2253.y, _e2253.z, _e2248.w);
                                    let _e2261 = mix(_e2257.xyz, vec3<f32>(0.7f, 0.81f, 0.94f), vec3((_e2101 * 0.21f)));
                                    phi_2338_ = vec4<f32>(_e2261.x, _e2261.y, _e2261.z, _e2257.w);
                                }
                                let _e2268 = phi_2338_;
                                let _e2272 = Controls._B[1i];
                                let _e2273 = (_e2060.w * _e2272);
                                let _e2285 = Controls._A[0i];
                                let _e2287 = (_e230.xyz * _e221.w);
                                let _e2294 = ((mix(_e2268.xyz, vec3<f32>(0.86f, 0.94f, 1f), vec3(clamp(_e2273, 0f, 1f))) * clamp((1f + (min(0f, _e2273) * 1.5f)), 0f, 1f)).xyz * _e2268.w);
                                let _e2301 = mix(vec4<f32>(_e2287.x, _e2287.y, _e2287.z, _e221.w), vec4<f32>(_e2294.x, _e2294.y, _e2294.z, _e2268.w), vec4(clamp(_e2285, 0f, 1f)));
                                let _e2306 = (_e2301.xyz / vec3(max(_e2301.w, 0.000001f)));
                                phi_2598_ = vec4<f32>(_e2306.x, _e2306.y, _e2306.z, _e2301.w);
                                break;
                            } else {
                                if (_e248 == 47i) {
                                    let _e908 = floor((((_e215 * _e243) * 1080f) / vec2(_e232.z)));
                                    let _e911 = fract((_e908.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e916 = (_e911 + vec3(dot(_e911, (_e911.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e926 = fract(((_e908 + vec2<f32>(1.46f, 1.46f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
                                    let _e931 = (_e926 + vec3(dot(_e926, (_e926.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
                                    let _e952 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (((((vec2<f32>(fract(((_e916.x + _e916.y) * _e916.z)), fract(((_e931.x + _e931.y) * _e931.z))) - vec2<f32>(0.5f, 0.5f)) * _e232.y) * 2f) / _e214) * (_e204 * 0.0009259259f))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                    let _e957 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e952.x, (1f - _e952.y)), 0f);
                                    let _e962 = (_e957.xyz / vec3(max(0.000001f, _e957.w)));
                                    let _e972 = (_e230.xyz * _e221.w);
                                    let _e978 = (mix(vec4<f32>(_e962.x, _e962.y, _e962.z, _e957.w).xyz, vec3<f32>(0.94f, 0.94f, 0.94f), vec3(_e232.w)).xyz * _e957.w);
                                    let _e985 = mix(vec4<f32>(_e972.x, _e972.y, _e972.z, _e221.w), vec4<f32>(_e978.x, _e978.y, _e978.z, _e957.w), vec4(clamp(_e232.x, 0f, 1f)));
                                    let _e990 = (_e985.xyz / vec3(max(_e985.w, 0.000001f)));
                                    phi_2598_ = vec4<f32>(_e990.x, _e990.y, _e990.z, _e985.w);
                                    break;
                                } else {
                                    let _e256 = (_e248 == 49i);
                                    if ((_e248 == 48i) || _e256) {
                                        let _e790 = radians((_e232.z + 90f));
                                        phi_887_ = vec4<f32>(0f, 0f, 0f, 0f);
                                        phi_890_ = 0i;
                                        loop {
                                            let _e801 = phi_887_;
                                            let _e803 = phi_890_;
                                            local = _e801;
                                            if (_e803 < 24i) {
                                                continue;
                                            } else {
                                                break;
                                            }
                                            continuing {
                                                let _e805 = f32(_e803);
                                                let _e807 = ((_e805 + 0.5f) * 0.041666668f);
                                                let _e812 = (radians(_e232.y) * (_e807 - 0.5f));
                                                let _e813 = sin(_e812);
                                                let _e814 = cos(_e812);
                                                let _e826 = (_e805 * 2.39996f);
                                                let _e844 = (vec2<f32>(1f, 1f) - abs(((fract((select((_e215 + (((((vec2<f32>(cos(_e826), sin(_e826)) * sqrt(_e807)) * _e232.y) * smoothstep(_e234.x, ((_e234.x + 0.0001f) + _e234.y), abs(((dot(((_e215 - vec2<f32>(0.5f, 0.5f)) * _e243), vec2<f32>(cos(_e790), -(sin(_e790)))) + 0.5f) - _e232.w)))) / _e214) * (_e204 * 0.0009259259f))), (_e238 + (vec2<f32>(((_e244.x * _e814) - (_e244.y * _e813)), ((_e244.y * _e814) + (_e244.x * _e813))) / _e243)), vec2(_e256)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                                let _e849 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e844.x, (1f - _e844.y)), 0f);
                                                let _e854 = (_e849.xyz / vec3(max(0.000001f, _e849.w)));
                                                let _e860 = (vec4<f32>(_e854.x, _e854.y, _e854.z, _e849.w).xyz * _e849.w);
                                                phi_887_ = (_e801 + vec4<f32>(_e860.x, _e860.y, _e860.z, _e849.w));
                                                phi_890_ = (_e803 + 1i);
                                            }
                                        }
                                        let _e868 = local;
                                        let _e869 = (_e868 * vec4<f32>(0.041666668f, 0.041666668f, 0.041666668f, 0.041666668f));
                                        let _e874 = (_e869.xyz / vec3(max(_e869.w, 0.000001f)));
                                        let _e881 = (_e230.xyz * _e221.w);
                                        let _e887 = (vec4<f32>(_e874.x, _e874.y, _e874.z, _e869.w).xyz * _e869.w);
                                        let _e894 = mix(vec4<f32>(_e881.x, _e881.y, _e881.z, _e221.w), vec4<f32>(_e887.x, _e887.y, _e887.z, _e869.w), vec4(clamp(_e232.x, 0f, 1f)));
                                        let _e899 = (_e894.xyz / vec3(max(_e894.w, 0.000001f)));
                                        phi_2598_ = vec4<f32>(_e899.x, _e899.y, _e899.z, _e894.w);
                                        break;
                                    } else {
                                        if (_e248 == 50i) {
                                            let _e345 = ((((_e244 * _e232.y) * pow(max(0.001f, length(_e244)), (_e234.x - 1f))) / _e214) * (_e204 * 0.0009259259f));
                                            let _e353 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.5f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e358 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e353.x, (1f - _e353.y)), 0f);
                                            let _e363 = (_e358.xyz / vec3(max(0.000001f, _e358.w)));
                                            let _e369 = (vec4<f32>(_e363.x, _e363.y, _e363.z, _e358.w).xyz * _e358.w);
                                            let _e384 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.4090909f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e389 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e384.x, (1f - _e384.y)), 0f);
                                            let _e394 = (_e389.xyz / vec3(max(0.000001f, _e389.w)));
                                            let _e400 = (vec4<f32>(_e394.x, _e394.y, _e394.z, _e389.w).xyz * _e389.w);
                                            let _e418 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.3181818f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e423 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e418.x, (1f - _e418.y)), 0f);
                                            let _e428 = (_e423.xyz / vec3(max(0.000001f, _e423.w)));
                                            let _e434 = (vec4<f32>(_e428.x, _e428.y, _e428.z, _e423.w).xyz * _e423.w);
                                            let _e452 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.22727272f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e457 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e452.x, (1f - _e452.y)), 0f);
                                            let _e462 = (_e457.xyz / vec3(max(0.000001f, _e457.w)));
                                            let _e468 = (vec4<f32>(_e462.x, _e462.y, _e462.z, _e457.w).xyz * _e457.w);
                                            let _e486 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.13636363f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e491 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e486.x, (1f - _e486.y)), 0f);
                                            let _e496 = (_e491.xyz / vec3(max(0.000001f, _e491.w)));
                                            let _e502 = (vec4<f32>(_e496.x, _e496.y, _e496.z, _e491.w).xyz * _e491.w);
                                            let _e520 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * -0.045454532f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e525 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e520.x, (1f - _e520.y)), 0f);
                                            let _e530 = (_e525.xyz / vec3(max(0.000001f, _e525.w)));
                                            let _e536 = (vec4<f32>(_e530.x, _e530.y, _e530.z, _e525.w).xyz * _e525.w);
                                            let _e554 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.04545456f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e559 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e554.x, (1f - _e554.y)), 0f);
                                            let _e564 = (_e559.xyz / vec3(max(0.000001f, _e559.w)));
                                            let _e570 = (vec4<f32>(_e564.x, _e564.y, _e564.z, _e559.w).xyz * _e559.w);
                                            let _e588 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.13636363f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e593 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e588.x, (1f - _e588.y)), 0f);
                                            let _e598 = (_e593.xyz / vec3(max(0.000001f, _e593.w)));
                                            let _e604 = (vec4<f32>(_e598.x, _e598.y, _e598.z, _e593.w).xyz * _e593.w);
                                            let _e622 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.22727275f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e627 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e622.x, (1f - _e622.y)), 0f);
                                            let _e632 = (_e627.xyz / vec3(max(0.000001f, _e627.w)));
                                            let _e638 = (vec4<f32>(_e632.x, _e632.y, _e632.z, _e627.w).xyz * _e627.w);
                                            let _e656 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.3181818f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e661 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e656.x, (1f - _e656.y)), 0f);
                                            let _e666 = (_e661.xyz / vec3(max(0.000001f, _e661.w)));
                                            let _e672 = (vec4<f32>(_e666.x, _e666.y, _e666.z, _e661.w).xyz * _e661.w);
                                            let _e690 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.40909094f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e695 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e690.x, (1f - _e690.y)), 0f);
                                            let _e700 = (_e695.xyz / vec3(max(0.000001f, _e695.w)));
                                            let _e706 = (vec4<f32>(_e700.x, _e700.y, _e700.z, _e695.w).xyz * _e695.w);
                                            let _e724 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 + (_e345 * 0.5f)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e729 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e724.x, (1f - _e724.y)), 0f);
                                            let _e734 = (_e729.xyz / vec3(max(0.000001f, _e729.w)));
                                            let _e740 = (vec4<f32>(_e734.x, _e734.y, _e734.z, _e729.w).xyz * _e729.w);
                                            let _e752 = (((((((((((((vec4<f32>(_e369.x, _e369.y, _e369.z, _e358.w).xyz * vec3<f32>(1f, 0f, 0.00000011920929f)) + (vec4<f32>(_e400.x, _e400.y, _e400.z, _e389.w).xyz * vec3<f32>(1f, 0.37636375f, 0f))) + (vec4<f32>(_e434.x, _e434.y, _e434.z, _e423.w).xyz * vec3<f32>(1f, 0.7527275f, 0f))) + (vec4<f32>(_e468.x, _e468.y, _e468.z, _e457.w).xyz * vec3<f32>(0.8709091f, 1f, 0f))) + (vec4<f32>(_e502.x, _e502.y, _e502.z, _e491.w).xyz * vec3<f32>(0.49454546f, 1f, 0f))) + (vec4<f32>(_e536.x, _e536.y, _e536.z, _e525.w).xyz * vec3<f32>(0.118181825f, 1f, 0f))) + (vec4<f32>(_e570.x, _e570.y, _e570.z, _e559.w).xyz * vec3<f32>(0f, 1f, 0.25818157f))) + (vec4<f32>(_e604.x, _e604.y, _e604.z, _e593.w).xyz * vec3<f32>(0f, 1f, 0.6345453f))) + (vec4<f32>(_e638.x, _e638.y, _e638.z, _e627.w).xyz * vec3<f32>(0f, 0.98909044f, 1f))) + (vec4<f32>(_e672.x, _e672.y, _e672.z, _e661.w).xyz * vec3<f32>(0f, 0.61272717f, 1f))) + (vec4<f32>(_e706.x, _e706.y, _e706.z, _e695.w).xyz * vec3<f32>(0f, 0.23636389f, 1f))) + (vec4<f32>(_e740.x, _e740.y, _e740.z, _e729.w).xyz * vec3<f32>(0.13999987f, 0f, 1f))) / max(((((((((((((vec3<f32>(1f, 0f, 0.00000011920929f) * _e358.w) + (vec3<f32>(1f, 0.37636375f, 0f) * _e389.w)) + (vec3<f32>(1f, 0.7527275f, 0f) * _e423.w)) + (vec3<f32>(0.8709091f, 1f, 0f) * _e457.w)) + (vec3<f32>(0.49454546f, 1f, 0f) * _e491.w)) + (vec3<f32>(0.118181825f, 1f, 0f) * _e525.w)) + (vec3<f32>(0f, 1f, 0.25818157f) * _e559.w)) + (vec3<f32>(0f, 1f, 0.6345453f) * _e593.w)) + (vec3<f32>(0f, 0.98909044f, 1f) * _e627.w)) + (vec3<f32>(0f, 0.61272717f, 1f) * _e661.w)) + (vec3<f32>(0f, 0.23636389f, 1f) * _e695.w)) + (vec3<f32>(0.13999987f, 0f, 1f) * _e729.w)), vec3<f32>(0.0001f, 0.0001f, 0.0001f)));
                                            let _e753 = ((((((((((((_e358.w + _e389.w) + _e423.w) + _e457.w) + _e491.w) + _e525.w) + _e559.w) + _e593.w) + _e627.w) + _e661.w) + _e695.w) + _e729.w) * 0.083333336f);
                                            let _e760 = (_e230.xyz * _e221.w);
                                            let _e766 = (vec4<f32>(_e752.x, _e752.y, _e752.z, _e753).xyz * _e753);
                                            let _e773 = mix(vec4<f32>(_e760.x, _e760.y, _e760.z, _e221.w), vec4<f32>(_e766.x, _e766.y, _e766.z, _e753), vec4(clamp(_e232.x, 0f, 1f)));
                                            let _e778 = (_e773.xyz / vec3(max(_e773.w, 0.000001f)));
                                            phi_2598_ = vec4<f32>(_e778.x, _e778.y, _e778.z, _e773.w);
                                            break;
                                        } else {
                                            let _e265 = (fract((((_e215 * _e243) * 1080f) / vec2(_e232.y))) - vec2<f32>(0.5f, 0.5f));
                                            let _e266 = length(_e265);
                                            let _e284 = (vec2<f32>(1f, 1f) - abs(((fract(((_e215 - (((((_e265 * _e232.y) * _e232.z) * clamp((1f - (4f * (_e266 * _e266))), 0f, 1f)) / _e214) * (_e204 * 0.0009259259f))) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
                                            let _e289 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e284.x, (1f - _e284.y)), 0f);
                                            let _e294 = (_e289.xyz / vec3(max(0.000001f, _e289.w)));
                                            let _e312 = (_e230.xyz * _e221.w);
                                            let _e318 = ((vec4<f32>(_e294.x, _e294.y, _e294.z, _e289.w).xyz + vec3((_e232.w * ((0.3f * sin((6f * _e265.x))) - (1.2f * smoothstep(0.91f, 1.08f, (_e266 * 2f))))))).xyz * _e289.w);
                                            let _e325 = mix(vec4<f32>(_e312.x, _e312.y, _e312.z, _e221.w), vec4<f32>(_e318.x, _e318.y, _e318.z, _e289.w), vec4(clamp(_e232.x, 0f, 1f)));
                                            let _e330 = (_e325.xyz / vec3(max(_e325.w, 0.000001f)));
                                            phi_2598_ = vec4<f32>(_e330.x, _e330.y, _e330.z, _e325.w);
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    phi_2522_ = (_e244 * (1f - (clamp((1f - (dot(_e244, _e244) / (_e234.x * _e234.x))), 0f, 1f) * _e232.y)));
                }
                let _e2454 = phi_2522_;
                phi_2546_ = _e2454;
            }
            let _e2479 = phi_2546_;
            let _e2487 = (vec2<f32>(1f, 1f) - abs(((fract(((_e238 + (_e2479 / _e243)) * 0.5f)) * 2f) - vec2<f32>(1f, 1f))));
            let _e2492 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e2487.x, (1f - _e2487.y)), 0f);
            let _e2497 = (_e2492.xyz / vec3(max(0.000001f, _e2492.w)));
            let _e2504 = Controls._A[0i];
            let _e2506 = (_e230.xyz * _e221.w);
            let _e2512 = (vec4<f32>(_e2497.x, _e2497.y, _e2497.z, _e2492.w).xyz * _e2492.w);
            let _e2519 = mix(vec4<f32>(_e2506.x, _e2506.y, _e2506.z, _e221.w), vec4<f32>(_e2512.x, _e2512.y, _e2512.z, _e2492.w), vec4(clamp(_e2504, 0f, 1f)));
            let _e2524 = (_e2519.xyz / vec3(max(_e2519.w, 0.000001f)));
            phi_2598_ = vec4<f32>(_e2524.x, _e2524.y, _e2524.z, _e2519.w);
            break;
        }
    }
    let _e2530 = phi_2598_;
    let _e2533 = (_e2530.xyz * _e2530.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e2533.x, _e2533.y, _e2533.z, _e2530.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
