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
    var phi_725_: f32;
    var phi_726_: f32;
    var phi_727_: f32;

    let _e89 = global;
    let _e93 = Controls._Size[1i];
    let _e102 = Controls._Size;
    let _e104 = (vec4<f32>(_e89.x, (_e93 - _e89.y), _e89.z, _e89.w).xy / _e102.xy);
    let _e109 = textureSample(_Source, sampler_Source, vec2<f32>(_e104.x, (1f - _e104.y)));
    let _e114 = (_e109.xyz / vec3(max(0.000001f, _e109.w)));
    let _e118 = vec4<f32>(_e114.x, _e114.y, _e114.z, _e109.w);
    let _e121 = Controls._Size[2i];
    let _e126 = Controls._A[0i];
    let _e128 = (vec2<f32>((1f / _e121), 1f) * (_e126 * 0.0009259259f));
    let _e134 = max(0f, log2(max(0.01f, ((_e128.y * _e93) * 0.32f))));
    let _e140 = Controls._A[3i];
    let _e141 = radians(_e140);
    let _e148 = Controls._B[0i];
    let _e152 = Controls._B[2i];
    let _e155 = Controls._B[1i];
    let _e158 = Controls.Clock[0i];
    let _e163 = ((dot(((_e104 - vec2<f32>(0.5f, 0.5f)) * vec2<f32>(_e121, 1f)), vec2<f32>(cos(_e141), sin(_e141))) - _e148) + (0.62f * sin((_e152 + (_e155 * _e158)))));
    let _e173 = ((0.15f * exp(((-48f * _e163) * _e163))) + (0.26f * exp((-167f * abs((_e163 + 0.082f))))));
    phi_725_ = 0f;
    phi_726_ = 0f;
    phi_727_ = 0f;
    if (_e109.w < 0.999f) {
        let _e175 = (vec2<f32>(0.9914449f, 0.1305262f) * _e128);
        let _e176 = (_e104 + _e175);
        let _e187 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e176.x, (1f - _e176.y)), _e134);
        let _e193 = (_e104 + (_e175 * 0.55f));
        let _e195 = max(0f, (_e134 - 0.62f));
        let _e206 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e193.x, (1f - _e193.y)), _e195);
        let _e214 = (vec2<f32>(0.7933533f, 0.6087614f) * _e128);
        let _e215 = (_e104 + _e214);
        let _e226 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e215.x, (1f - _e215.y)), _e134);
        let _e232 = (_e104 + (_e214 * 0.55f));
        let _e243 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e232.x, (1f - _e232.y)), _e195);
        let _e252 = (vec2<f32>(0.38268343f, 0.9238795f) * _e128);
        let _e253 = (_e104 + _e252);
        let _e264 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e253.x, (1f - _e253.y)), _e134);
        let _e270 = (_e104 + (_e252 * 0.55f));
        let _e281 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e270.x, (1f - _e270.y)), _e195);
        let _e290 = (vec2<f32>(-0.13052621f, 0.9914449f) * _e128);
        let _e291 = (_e104 + _e290);
        let _e302 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e291.x, (1f - _e291.y)), _e134);
        let _e308 = (_e104 + (_e290 * 0.55f));
        let _e319 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e308.x, (1f - _e308.y)), _e195);
        let _e328 = (vec2<f32>(-0.6087614f, 0.7933533f) * _e128);
        let _e329 = (_e104 + _e328);
        let _e340 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e329.x, (1f - _e329.y)), _e134);
        let _e346 = (_e104 + (_e328 * 0.55f));
        let _e357 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e346.x, (1f - _e346.y)), _e195);
        let _e366 = (vec2<f32>(-0.9238796f, 0.38268328f) * _e128);
        let _e367 = (_e104 + _e366);
        let _e378 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e367.x, (1f - _e367.y)), _e134);
        let _e384 = (_e104 + (_e366 * 0.55f));
        let _e395 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e384.x, (1f - _e384.y)), _e195);
        let _e404 = (vec2<f32>(-0.9914448f, -0.13052626f) * _e128);
        let _e405 = (_e104 + _e404);
        let _e416 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e405.x, (1f - _e405.y)), _e134);
        let _e422 = (_e104 + (_e404 * 0.55f));
        let _e433 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e422.x, (1f - _e422.y)), _e195);
        let _e442 = (vec2<f32>(-0.7933532f, -0.6087616f) * _e128);
        let _e443 = (_e104 + _e442);
        let _e454 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e443.x, (1f - _e443.y)), _e134);
        let _e460 = (_e104 + (_e442 * 0.55f));
        let _e471 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e460.x, (1f - _e460.y)), _e195);
        let _e480 = (vec2<f32>(-0.38268313f, -0.9238797f) * _e128);
        let _e481 = (_e104 + _e480);
        let _e492 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e481.x, (1f - _e481.y)), _e134);
        let _e498 = (_e104 + (_e480 * 0.55f));
        let _e509 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e498.x, (1f - _e498.y)), _e195);
        let _e518 = (vec2<f32>(0.13052641f, -0.9914448f) * _e128);
        let _e519 = (_e104 + _e518);
        let _e530 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e519.x, (1f - _e519.y)), _e134);
        let _e536 = (_e104 + (_e518 * 0.55f));
        let _e547 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e536.x, (1f - _e536.y)), _e195);
        let _e556 = (vec2<f32>(0.60876155f, -0.79335326f) * _e128);
        let _e557 = (_e104 + _e556);
        let _e568 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e557.x, (1f - _e557.y)), _e134);
        let _e574 = (_e104 + (_e556 * 0.55f));
        let _e585 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e574.x, (1f - _e574.y)), _e195);
        let _e594 = (vec2<f32>(0.92387956f, -0.38268343f) * _e128);
        let _e595 = (_e104 + _e594);
        let _e606 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e595.x, (1f - _e595.y)), _e134);
        let _e612 = (_e104 + (_e594 * 0.55f));
        let _e623 = textureSampleLevel(_Source, sampler_Source, vec2<f32>(_e612.x, (1f - _e612.y)), _e195);
        phi_725_ = ((((((((((((select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e187.w), vec4((all((_e176 >= vec2<f32>(0f, 0f))) && all((_e176 <= vec2<f32>(1f, 1f)))))).w * 0.8609187f) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e226.w), vec4((all((_e215 >= vec2<f32>(0f, 0f))) && all((_e215 <= vec2<f32>(1f, 1f)))))).w * 0.18459189f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e264.w), vec4((all((_e253 >= vec2<f32>(0f, 0f))) && all((_e253 <= vec2<f32>(1f, 1f)))))).w * -0.5411961f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e302.w), vec4((all((_e291 >= vec2<f32>(0f, 0f))) && all((_e291 <= vec2<f32>(1f, 1f)))))).w * -1.1219711f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e340.w), vec4((all((_e329 >= vec2<f32>(0f, 0f))) && all((_e329 <= vec2<f32>(1f, 1f)))))).w * -1.4021147f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e378.w), vec4((all((_e367 >= vec2<f32>(0f, 0f))) && all((_e367 <= vec2<f32>(1f, 1f)))))).w * -1.3065629f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e416.w), vec4((all((_e405 >= vec2<f32>(0f, 0f))) && all((_e405 <= vec2<f32>(1f, 1f)))))).w * -0.8609186f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e454.w), vec4((all((_e443 >= vec2<f32>(0f, 0f))) && all((_e443 <= vec2<f32>(1f, 1f)))))).w * -0.18459159f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e492.w), vec4((all((_e481 >= vec2<f32>(0f, 0f))) && all((_e481 <= vec2<f32>(1f, 1f)))))).w * 0.5411966f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e530.w), vec4((all((_e519 >= vec2<f32>(0f, 0f))) && all((_e519 <= vec2<f32>(1f, 1f)))))).w * 1.1219712f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e568.w), vec4((all((_e557 >= vec2<f32>(0f, 0f))) && all((_e557 <= vec2<f32>(1f, 1f)))))).w * 1.4021149f)) + (select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e606.w), vec4((all((_e595 >= vec2<f32>(0f, 0f))) && all((_e595 <= vec2<f32>(1f, 1f)))))).w * 1.306563f));
        phi_726_ = max(max(max(max(max(max(max(max(max(max(max(max(0f, select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e206.w), vec4((all((_e193 >= vec2<f32>(0f, 0f))) && all((_e193 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e243.w), vec4((all((_e232 >= vec2<f32>(0f, 0f))) && all((_e232 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e281.w), vec4((all((_e270 >= vec2<f32>(0f, 0f))) && all((_e270 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e319.w), vec4((all((_e308 >= vec2<f32>(0f, 0f))) && all((_e308 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e357.w), vec4((all((_e346 >= vec2<f32>(0f, 0f))) && all((_e346 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e395.w), vec4((all((_e384 >= vec2<f32>(0f, 0f))) && all((_e384 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e433.w), vec4((all((_e422 >= vec2<f32>(0f, 0f))) && all((_e422 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e471.w), vec4((all((_e460 >= vec2<f32>(0f, 0f))) && all((_e460 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e509.w), vec4((all((_e498 >= vec2<f32>(0f, 0f))) && all((_e498 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e547.w), vec4((all((_e536 >= vec2<f32>(0f, 0f))) && all((_e536 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e585.w), vec4((all((_e574 >= vec2<f32>(0f, 0f))) && all((_e574 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e623.w), vec4((all((_e612 >= vec2<f32>(0f, 0f))) && all((_e612 <= vec2<f32>(1f, 1f)))))).w);
        phi_727_ = max(max(max(max(max(max(max(max(max(max(max(max(0f, select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e187.w), vec4((all((_e176 >= vec2<f32>(0f, 0f))) && all((_e176 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e226.w), vec4((all((_e215 >= vec2<f32>(0f, 0f))) && all((_e215 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e264.w), vec4((all((_e253 >= vec2<f32>(0f, 0f))) && all((_e253 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e302.w), vec4((all((_e291 >= vec2<f32>(0f, 0f))) && all((_e291 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e340.w), vec4((all((_e329 >= vec2<f32>(0f, 0f))) && all((_e329 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e378.w), vec4((all((_e367 >= vec2<f32>(0f, 0f))) && all((_e367 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e416.w), vec4((all((_e405 >= vec2<f32>(0f, 0f))) && all((_e405 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e454.w), vec4((all((_e443 >= vec2<f32>(0f, 0f))) && all((_e443 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e492.w), vec4((all((_e481 >= vec2<f32>(0f, 0f))) && all((_e481 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e530.w), vec4((all((_e519 >= vec2<f32>(0f, 0f))) && all((_e519 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e568.w), vec4((all((_e557 >= vec2<f32>(0f, 0f))) && all((_e557 <= vec2<f32>(1f, 1f)))))).w), select(vec4<f32>(0f, 0f, 0f, 0f), vec4<f32>(f32(), f32(), f32(), _e606.w), vec4((all((_e595 >= vec2<f32>(0f, 0f))) && all((_e595 <= vec2<f32>(1f, 1f)))))).w);
    }
    let _e633 = phi_725_;
    let _e635 = phi_726_;
    let _e637 = phi_727_;
    let _e640 = Controls._LayerSize[2i];
    let _e643 = select(1f, clamp(_e640, 0f, 1f), (_e640 > 0f));
    let _e648 = clamp(((max(_e637, _e635) * 1.8f) / max(_e643, 0.001f)), 0f, 1f);
    let _e659 = Controls._A[2i];
    let _e662 = (_e659 * (_e173 + (0.47f * (clamp((_e637 - _e635), 0f, 1f) * _e648))));
    let _e665 = Controls._A[1i];
    let _e671 = ((_e648 * clamp((_e665 + _e662), 0f, 1f)) * max(0f, (_e643 - _e109.w)));
    let _e675 = (_e118.xyz + vec3((_e659 * _e173)));
    let _e676 = (_e109.w + _e671);
    let _e680 = vec4<f32>(_e675.x, _e675.y, _e675.z, _e676);
    let _e689 = (((_e680.xyz * _e109.w) + ((mix(vec3<f32>(0.28f, 0.54f, 0.78f), vec3<f32>(0.88f, 0.97f, 1f), vec3(clamp((0.46f + (_e633 * 0.17f)), 0f, 1f))) + vec3(_e662)) * _e671)) / vec3(max(0.0001f, _e676)));
    let _e697 = Controls._B[3i];
    let _e699 = mix(_e118, vec4<f32>(_e689.x, _e689.y, _e689.z, _e680.w), vec4(_e697));
    let _e702 = (_e699.xyz * _e699.w);
    out_u002e_var_u002e_SV_Target = vec4<f32>(_e702.x, _e702.y, _e702.z, _e699.w);
    return;
}

@fragment 
fn fs_main(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    fs_main_1();
    let _e3 = out_u002e_var_u002e_SV_Target;
    return _e3;
}
