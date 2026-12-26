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
    _Scene_sun: f32,
    _Scene_clouds: f32,
    _Scene_direction: f32,
    _Scene_elevation: f32,
    _Scene_horizon: f32,
    _Scene_exposure: f32,
    _Scene_disk: f32,
    _Scene_red: f32,
    _Scene_green: f32,
    _Scene_blue: f32,
    _Scene_phase: f32,
    _Scene_speed: f32,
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
    let _e123 = global;
    let _e127 = Controls._Size[1i];
    let _e136 = Controls._Size;
    let _e140 = u0024_Globals._Unproject;
    let _e143 = (((vec4<f32>(_e123.x, (_e127 - _e123.y), _e123.z, _e123.w).xy / _e136.xy) * 2f) - vec2<f32>(1f, 1f));
    let _e147 = (vec4<f32>(_e143.x, _e143.y, 0f, 1f) * transpose(_e140));
    let _e150 = u0024_Globals._Eye;
    let _e154 = normalize((_e147.xyz - (_e150 * _e147.w)));
    let _e157 = u0024_Globals._Scene_horizon;
    let _e158 = (_e154.y + _e157);
    let _e160 = u0024_Globals._Scene_phase;
    let _e163 = Controls.Clock[0i];
    let _e165 = u0024_Globals._Scene_speed;
    let _e167 = (_e160 + (_e163 * _e165));
    let _e170 = u0024_Globals._Scene_sun;
    let _e172 = u0024_Globals._Scene_direction;
    let _e173 = radians(_e172);
    let _e176 = u0024_Globals._Scene_elevation;
    let _e181 = length((normalize(vec3<f32>(sin(_e173), _e176, cos(_e173))) - _e154));
    let _e190 = (((_e154.xz / vec2((max(0.07f, _e158) + 0.16f))) * vec2<f32>(1.34f, 2.12f)) + vec2<f32>((_e167 * 0.024f), (_e167 * 0.00288f)));
    let _e191 = floor(_e190);
    let _e192 = fract(_e190);
    let _e196 = (_e192 * (_e192 * (vec2<f32>(3f, 3f) - (_e192 * 2f))));
    let _e199 = fract((_e191.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e204 = (_e199 + vec3(dot(_e199, (_e199.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e214 = fract(((_e191 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e219 = (_e214 + vec3(dot(_e214, (_e214.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e231 = fract(((_e191 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e236 = (_e231 + vec3(dot(_e231, (_e231.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e246 = fract(((_e191 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e251 = (_e246 + vec3(dot(_e246, (_e246.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e263 = ((_e190 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e264 = floor(_e263);
    let _e265 = fract(_e263);
    let _e269 = (_e265 * (_e265 * (vec2<f32>(3f, 3f) - (_e265 * 2f))));
    let _e272 = fract((_e264.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e277 = (_e272 + vec3(dot(_e272, (_e272.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e287 = fract(((_e264 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e292 = (_e287 + vec3(dot(_e287, (_e287.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e304 = fract(((_e264 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e309 = (_e304 + vec3(dot(_e304, (_e304.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e319 = fract(((_e264 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e324 = (_e319 + vec3(dot(_e319, (_e319.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e337 = ((_e263 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e338 = floor(_e337);
    let _e339 = fract(_e337);
    let _e343 = (_e339 * (_e339 * (vec2<f32>(3f, 3f) - (_e339 * 2f))));
    let _e346 = fract((_e338.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e351 = (_e346 + vec3(dot(_e346, (_e346.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e361 = fract(((_e338 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e366 = (_e361 + vec3(dot(_e361, (_e361.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e378 = fract(((_e338 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e383 = (_e378 + vec3(dot(_e378, (_e378.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e393 = fract(((_e338 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e398 = (_e393 + vec3(dot(_e393, (_e393.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e411 = ((_e337 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e412 = floor(_e411);
    let _e413 = fract(_e411);
    let _e417 = (_e413 * (_e413 * (vec2<f32>(3f, 3f) - (_e413 * 2f))));
    let _e420 = fract((_e412.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e425 = (_e420 + vec3(dot(_e420, (_e420.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e435 = fract(((_e412 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e440 = (_e435 + vec3(dot(_e435, (_e435.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e452 = fract(((_e412 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e457 = (_e452 + vec3(dot(_e452, (_e452.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e467 = fract(((_e412 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e472 = (_e467 + vec3(dot(_e467, (_e467.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e485 = ((_e411 * mat2x2<f32>(vec2<f32>(1.6f, -1.21f), vec2<f32>(1.21f, 1.6f))) + vec2<f32>(0.17f, 0.17f));
    let _e486 = floor(_e485);
    let _e487 = fract(_e485);
    let _e491 = (_e487 * (_e487 * (vec2<f32>(3f, 3f) - (_e487 * 2f))));
    let _e494 = fract((_e486.xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e499 = (_e494 + vec3(dot(_e494, (_e494.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e509 = fract(((_e486 + vec2<f32>(1f, 0f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e514 = (_e509 + vec3(dot(_e509, (_e509.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e526 = fract(((_e486 + vec2<f32>(0f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e531 = (_e526 + vec3(dot(_e526, (_e526.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e541 = fract(((_e486 + vec2<f32>(1f, 1f)).xyx * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e546 = (_e541 + vec3(dot(_e541, (_e541.yzx + vec3<f32>(33.33f, 33.33f, 33.33f)))));
    let _e557 = (((((0.52f * mix(mix(fract(((_e204.x + _e204.y) * _e204.z)), fract(((_e219.x + _e219.y) * _e219.z)), _e196.x), mix(fract(((_e236.x + _e236.y) * _e236.z)), fract(((_e251.x + _e251.y) * _e251.z)), _e196.x), _e196.y)) + (0.26f * mix(mix(fract(((_e277.x + _e277.y) * _e277.z)), fract(((_e292.x + _e292.y) * _e292.z)), _e269.x), mix(fract(((_e309.x + _e309.y) * _e309.z)), fract(((_e324.x + _e324.y) * _e324.z)), _e269.x), _e269.y))) + (0.13f * mix(mix(fract(((_e351.x + _e351.y) * _e351.z)), fract(((_e366.x + _e366.y) * _e366.z)), _e343.x), mix(fract(((_e383.x + _e383.y) * _e383.z)), fract(((_e398.x + _e398.y) * _e398.z)), _e343.x), _e343.y))) + (0.065f * mix(mix(fract(((_e425.x + _e425.y) * _e425.z)), fract(((_e440.x + _e440.y) * _e440.z)), _e417.x), mix(fract(((_e457.x + _e457.y) * _e457.z)), fract(((_e472.x + _e472.y) * _e472.z)), _e417.x), _e417.y))) + (0.0325f * mix(mix(fract(((_e499.x + _e499.y) * _e499.z)), fract(((_e514.x + _e514.y) * _e514.z)), _e491.x), mix(fract(((_e531.x + _e531.y) * _e531.z)), fract(((_e546.x + _e546.y) * _e546.z)), _e491.x), _e491.y)));
    let _e566 = exp((-3.32f * max((_e158 - 0.046f), 0f)));
    let _e567 = vec3(_e566);
    let _e570 = vec3(_e170);
    let _e581 = u0024_Globals._Scene_clouds;
    let _e613 = u0024_Globals._Scene_disk;
    let _e622 = u0024_Globals._Scene_red;
    let _e624 = u0024_Globals._Scene_green;
    let _e626 = u0024_Globals._Scene_blue;
    let _e630 = u0024_Globals._Scene_exposure;
    let _e631 = ((((mix(((((mix(mix(vec3<f32>(0.066f, 0.078f, 0.208f), vec3<f32>(0.563f, 0.632f, 0.764f), _e567), mix(vec3<f32>(0.358f, 0.59f, 0.78f), vec3<f32>(1f, 0.784f, 0.632f), _e567), _e570) + ((mix(vec3<f32>(0.058f, 0.087f, 0.148f), vec3<f32>(1f, 0.608f, 0.345f), _e570) * 0.42f) * exp((-3f * _e181)))) - ((mix(vec3<f32>(0.106f, 0.088f, 0.11f), vec3<f32>(0.144f, 0.132f, 0.122f), _e570) * (smoothstep(0.262f, 0.84f, (_e557 + (_e158 * 0.18f))) * smoothstep(-0.04f, 0.24f, _e158))) * _e581)) + (mix(vec3<f32>(0.108f, 0.095f, 0.159f), vec3<f32>(0.116f, 0.093f, 0.079f), _e570) * exp(((-2.14f * _e181) * _e181)))) + vec3((((((smoothstep(0.382f, 0.41f, _e557) * _e566) * _e170) * 0.034f) * _e581) * smoothstep(0f, 0.15f, _e158)))), mix(vec3<f32>(0.138f, 0.17f, 0.293f), vec3<f32>(0.64f, 0.567f, 0.657f), _e570), vec3((0.86f * smoothstep(0f, 0.56f, -(_e158))))) + (vec3<f32>(0.014880001f, 0.02688f, 0.048f) * cos(((3.1f * _e154.x) - (3f * _e158))))) + (((vec3<f32>(1f, 0.89f, 0.69f) * (1f - smoothstep(_e613, (_e613 + 0.004f), _e181))) * _e613) * 35f)) * vec3<f32>(_e622, _e624, _e626)) * _e630);
    let _e637 = (vec4<f32>(_e631.x, _e631.y, _e631.z, 1f).xyz * 1f);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e637.x, _e637.y, _e637.z, 1f);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
