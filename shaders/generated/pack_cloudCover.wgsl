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

struct type_u002e_u0024_Globals {
    _Scene_speed: f32,
    _Scene_phase: f32,
    _Scene_horizon: f32,
    _Scene_scale: f32,
    _Scene_direction: f32,
    _Scene_elevation: f32,
    _Scene_amount: f32,
    _Scene_haze: f32,
    _Scene_dusk: f32,
    _Scene_exposure: f32,
    _Unproject: mat4x4<f32>,
    _Eye: vec3<f32>,
}

@group(0) @binding(0) 
var<uniform> Controls: type_u002e_Controls;
@group(0) @binding(5) 
var<uniform> u0024_Globals: type_u002e_u0024_Globals;
var<private> global: vec4<f32>;
var<private> out_u002e_var_u002e_SV_Target: vec4<f32>;

fn fs_main_1() {
    let _e95 = global;
    let _e99 = Controls._Size[1i];
    let _e108 = Controls._Size;
    let _e112 = u0024_Globals._Unproject;
    let _e115 = (((vec4<f32>(_e95.x, (_e99 - _e95.y), _e95.z, _e95.w).xy / _e108.xy) * 2f) - vec2<f32>(1f, 1f));
    let _e119 = (vec4<f32>(_e115.x, _e115.y, 0f, 1f) * transpose(_e112));
    let _e122 = u0024_Globals._Eye;
    let _e126 = normalize((_e119.xyz - (_e122 * _e119.w)));
    let _e129 = Controls.Clock[0i];
    let _e131 = u0024_Globals._Scene_speed;
    let _e134 = u0024_Globals._Scene_phase;
    let _e135 = ((_e129 * _e131) + _e134);
    let _e139 = u0024_Globals._Scene_horizon;
    let _e140 = (_e126.y + _e139);
    let _e147 = u0024_Globals._Scene_scale;
    let _e151 = (((_e126.xz / vec2(max(0.075f, (_e140 + 0.31f)))) * _e147) + vec2<f32>((_e135 * 0.058f), (_e135 * 0.0069599994f)));
    let _e153 = u0024_Globals._Scene_direction;
    let _e154 = radians(_e153);
    let _e157 = u0024_Globals._Scene_elevation;
    let _e160 = normalize(vec3<f32>(sin(_e154), _e157, cos(_e154)));
    let _e164 = length((_e160 - _e126));
    let _e165 = floor(_e151);
    let _e166 = fract(_e151);
    let _e170 = (_e166 * (_e166 * (vec2<f32>(3f, 3f) - (_e166 * 2f))));
    let _e173 = fract((_e165.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e178 = (_e173 + vec3(dot(_e173, (_e173.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e188 = fract(((_e165 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e193 = (_e188 + vec3(dot(_e188, (_e188.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e205 = fract(((_e165 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e210 = (_e205 + vec3(dot(_e205, (_e205.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e220 = fract(((_e165 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e225 = (_e220 + vec3(dot(_e220, (_e220.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e237 = ((_e151 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e238 = floor(_e237);
    let _e239 = fract(_e237);
    let _e243 = (_e239 * (_e239 * (vec2<f32>(3f, 3f) - (_e239 * 2f))));
    let _e246 = fract((_e238.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e251 = (_e246 + vec3(dot(_e246, (_e246.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e261 = fract(((_e238 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e266 = (_e261 + vec3(dot(_e261, (_e261.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e278 = fract(((_e238 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e283 = (_e278 + vec3(dot(_e278, (_e278.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e293 = fract(((_e238 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e298 = (_e293 + vec3(dot(_e293, (_e293.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e311 = ((_e237 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e312 = floor(_e311);
    let _e313 = fract(_e311);
    let _e317 = (_e313 * (_e313 * (vec2<f32>(3f, 3f) - (_e313 * 2f))));
    let _e320 = fract((_e312.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e325 = (_e320 + vec3(dot(_e320, (_e320.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e335 = fract(((_e312 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e340 = (_e335 + vec3(dot(_e335, (_e335.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e352 = fract(((_e312 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e357 = (_e352 + vec3(dot(_e352, (_e352.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e367 = fract(((_e312 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e372 = (_e367 + vec3(dot(_e367, (_e367.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e385 = ((_e311 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e386 = floor(_e385);
    let _e387 = fract(_e385);
    let _e391 = (_e387 * (_e387 * (vec2<f32>(3f, 3f) - (_e387 * 2f))));
    let _e394 = fract((_e386.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e399 = (_e394 + vec3(dot(_e394, (_e394.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e409 = fract(((_e386 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e414 = (_e409 + vec3(dot(_e409, (_e409.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e426 = fract(((_e386 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e431 = (_e426 + vec3(dot(_e426, (_e426.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e441 = fract(((_e386 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e446 = (_e441 + vec3(dot(_e441, (_e441.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e459 = ((_e385 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e460 = floor(_e459);
    let _e461 = fract(_e459);
    let _e465 = (_e461 * (_e461 * (vec2<f32>(3f, 3f) - (_e461 * 2f))));
    let _e468 = fract((_e460.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e473 = (_e468 + vec3(dot(_e468, (_e468.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e483 = fract(((_e460 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e488 = (_e483 + vec3(dot(_e483, (_e483.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e500 = fract(((_e460 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e505 = (_e500 + vec3(dot(_e500, (_e500.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e515 = fract(((_e460 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e520 = (_e515 + vec3(dot(_e515, (_e515.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e531 = (((((0.52f * mix(mix(fract(((_e178.x + _e178.y) * _e178.z)), fract(((_e193.x + _e193.y) * _e193.z)), _e170.x), mix(fract(((_e210.x + _e210.y) * _e210.z)), fract(((_e225.x + _e225.y) * _e225.z)), _e170.x), _e170.y)) + (0.26f * mix(mix(fract(((_e251.x + _e251.y) * _e251.z)), fract(((_e266.x + _e266.y) * _e266.z)), _e243.x), mix(fract(((_e283.x + _e283.y) * _e283.z)), fract(((_e298.x + _e298.y) * _e298.z)), _e243.x), _e243.y))) + (0.13f * mix(mix(fract(((_e325.x + _e325.y) * _e325.z)), fract(((_e340.x + _e340.y) * _e340.z)), _e317.x), mix(fract(((_e357.x + _e357.y) * _e357.z)), fract(((_e372.x + _e372.y) * _e372.z)), _e317.x), _e317.y))) + (0.065f * mix(mix(fract(((_e399.x + _e399.y) * _e399.z)), fract(((_e414.x + _e414.y) * _e414.z)), _e391.x), mix(fract(((_e431.x + _e431.y) * _e431.z)), fract(((_e446.x + _e446.y) * _e446.z)), _e391.x), _e391.y))) + (0.0325f * mix(mix(fract(((_e473.x + _e473.y) * _e473.z)), fract(((_e488.x + _e488.y) * _e488.z)), _e465.x), mix(fract(((_e505.x + _e505.y) * _e505.z)), fract(((_e520.x + _e520.y) * _e520.z)), _e465.x), _e465.y)));
    let _e532 = (_e151 + (_e160.xz * 0.122f));
    let _e533 = floor(_e532);
    let _e534 = fract(_e532);
    let _e538 = (_e534 * (_e534 * (vec2<f32>(3f, 3f) - (_e534 * 2f))));
    let _e541 = fract((_e533.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e546 = (_e541 + vec3(dot(_e541, (_e541.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e556 = fract(((_e533 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e561 = (_e556 + vec3(dot(_e556, (_e556.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e573 = fract(((_e533 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e578 = (_e573 + vec3(dot(_e573, (_e573.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e588 = fract(((_e533 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e593 = (_e588 + vec3(dot(_e588, (_e588.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e605 = ((_e532 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e606 = floor(_e605);
    let _e607 = fract(_e605);
    let _e611 = (_e607 * (_e607 * (vec2<f32>(3f, 3f) - (_e607 * 2f))));
    let _e614 = fract((_e606.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e619 = (_e614 + vec3(dot(_e614, (_e614.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e629 = fract(((_e606 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e634 = (_e629 + vec3(dot(_e629, (_e629.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e646 = fract(((_e606 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e651 = (_e646 + vec3(dot(_e646, (_e646.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e661 = fract(((_e606 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e666 = (_e661 + vec3(dot(_e661, (_e661.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e679 = ((_e605 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e680 = floor(_e679);
    let _e681 = fract(_e679);
    let _e685 = (_e681 * (_e681 * (vec2<f32>(3f, 3f) - (_e681 * 2f))));
    let _e688 = fract((_e680.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e693 = (_e688 + vec3(dot(_e688, (_e688.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e703 = fract(((_e680 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e708 = (_e703 + vec3(dot(_e703, (_e703.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e720 = fract(((_e680 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e725 = (_e720 + vec3(dot(_e720, (_e720.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e735 = fract(((_e680 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e740 = (_e735 + vec3(dot(_e735, (_e735.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e753 = ((_e679 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e754 = floor(_e753);
    let _e755 = fract(_e753);
    let _e759 = (_e755 * (_e755 * (vec2<f32>(3f, 3f) - (_e755 * 2f))));
    let _e762 = fract((_e754.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e767 = (_e762 + vec3(dot(_e762, (_e762.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e777 = fract(((_e754 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e782 = (_e777 + vec3(dot(_e777, (_e777.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e794 = fract(((_e754 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e799 = (_e794 + vec3(dot(_e794, (_e794.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e809 = fract(((_e754 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e814 = (_e809 + vec3(dot(_e809, (_e809.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e827 = ((_e753 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e828 = floor(_e827);
    let _e829 = fract(_e827);
    let _e833 = (_e829 * (_e829 * (vec2<f32>(3f, 3f) - (_e829 * 2f))));
    let _e836 = fract((_e828.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e841 = (_e836 + vec3(dot(_e836, (_e836.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e851 = fract(((_e828 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e856 = (_e851 + vec3(dot(_e851, (_e851.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e868 = fract(((_e828 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e873 = (_e868 + vec3(dot(_e868, (_e868.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e883 = fract(((_e828 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e888 = (_e883 + vec3(dot(_e883, (_e883.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e901 = u0024_Globals._Scene_amount;
    let _e911 = (clamp(((_e531 - (((((0.52f * mix(mix(fract(((_e546.x + _e546.y) * _e546.z)), fract(((_e561.x + _e561.y) * _e561.z)), _e538.x), mix(fract(((_e578.x + _e578.y) * _e578.z)), fract(((_e593.x + _e593.y) * _e593.z)), _e538.x), _e538.y)) + (0.26f * mix(mix(fract(((_e619.x + _e619.y) * _e619.z)), fract(((_e634.x + _e634.y) * _e634.z)), _e611.x), mix(fract(((_e651.x + _e651.y) * _e651.z)), fract(((_e666.x + _e666.y) * _e666.z)), _e611.x), _e611.y))) + (0.13f * mix(mix(fract(((_e693.x + _e693.y) * _e693.z)), fract(((_e708.x + _e708.y) * _e708.z)), _e685.x), mix(fract(((_e725.x + _e725.y) * _e725.z)), fract(((_e740.x + _e740.y) * _e740.z)), _e685.x), _e685.y))) + (0.065f * mix(mix(fract(((_e767.x + _e767.y) * _e767.z)), fract(((_e782.x + _e782.y) * _e782.z)), _e759.x), mix(fract(((_e799.x + _e799.y) * _e799.z)), fract(((_e814.x + _e814.y) * _e814.z)), _e759.x), _e759.y))) + (0.0325f * mix(mix(fract(((_e841.x + _e841.y) * _e841.z)), fract(((_e856.x + _e856.y) * _e856.z)), _e833.x), mix(fract(((_e873.x + _e873.y) * _e873.z)), fract(((_e888.x + _e888.y) * _e888.z)), _e833.x), _e833.y)))) * 4f), 0f, 1f) * smoothstep(0.4f, 0.8f, _e531));
    let _e925 = u0024_Globals._Scene_dusk;
    let _e926 = vec3(_e925);
    let _e935 = (_e164 * _e164);
    let _e951 = u0024_Globals._Scene_haze;
    let _e958 = u0024_Globals._Scene_exposure;
    let _e959 = (mix((((mix(mix(vec3<f32>(0.73f, 0.92f, 0.98f), vec3<f32>(0.133f, 0.44f, 0.8f), vec3(clamp((1.55f * _e140), 0f, 1f))), mix(vec3<f32>(0.68f, 0.8f, 0.93f), vec3<f32>(0.95f, 0.997f, 1f), vec3(clamp(((0.14f + (0.61f * _e531)) + _e911), 0f, 1f))), vec3(smoothstep((0.51f - (0.34f * _e901)), (0.72f - (0.32f * _e901)), _e531))) * mix(vec3<f32>(1f, 1f, 1f), vec3<f32>(0.62f, 0.42f, 0.66f), _e926)) + ((vec3<f32>(0.57f, 0.21f, 0.087f) * _e925) * exp((-10.889999f * (_e140 * _e140))))) + (vec3<f32>(1f, 0.92f, 0.84f) * ((exp((-9f * _e935)) * (0.26f + (0.37f * _e911))) + (exp((-144f * _e935)) * 0.94f)))), mix(vec3<f32>(0.899f, 0.955f, 0.99f), vec3<f32>(0.8f, 0.65f, 0.68f), _e926), vec3(clamp((exp((max(0f, _e140) * -6f)) * _e951), 0f, 1f))) * _e958);
    let _e965 = (vec4<f32>(_e959.x, _e959.y, _e959.z, 1f).xyz * 1f);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e965.x, _e965.y, _e965.z, 1f);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
