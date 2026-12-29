// SPDX-License-Identifier: MPL-2.0
// Integrate the current premultiplied color along its screen-space trajectory.
struct Exposure {
    size: vec4f,
    clock: vec4f,
    parameters: array<vec4f, 18>,
    layer: vec4f,
    forward: mat4x4f,
};
@group(0) @binding(0) var<uniform> cfg: Exposure;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var motion: texture_2d<f32>;

@fragment fn fs_main(@builtin(position) p: vec4f) -> @location(0) vec4f {
    let original = textureLoad(image, vec2i(p.xy), 0);
    let uv = p.xy / cfg.size.xy;
    let params = cfg.parameters[0]; // mix, open time, max sample count, grid spacing
    var velocity: vec2f;
    if (params.w > 0.) {
        let field = textureSampleLevel(motion, linear_sampler, uv, 0.).xy;
        velocity = (field * 255. - 128.) * (8. * params.w / 127.);
    } else {
        let ndc = (uv - 0.5) * vec2f(2., -2.);
        let h = cfg.forward * vec4f(ndc, 0., 1.);
        if (h.w < 0.00001) { return original; }
        velocity = (h.xy / h.w - ndc) * vec2f(0.5, -0.5) * cfg.size.xy;
    }
    let travel = velocity * params.y;
    let pixels = length(travel);
    if (pixels < 0.25) { return original; }
    let count = i32(min(params.z, ceil(pixels) + 1.));
    let step_uv = travel / (cfg.size.xy * f32(count - 1));
    var sum = original;
    for (var i = 1; i < count; i++) {
        let at = uv + step_uv * f32(i);
        // Artwork has transparent margins. Clamp full-frame footage at its border.
        if (params.w > 0. || (all(at >= vec2f(0.)) && all(at <= vec2f(1.)))) {
            sum += textureSampleLevel(image, linear_sampler, at, 0.);
        }
    }
    return mix(original, sum / f32(count), params.x);
}
