// SPDX-License-Identifier: MPL-2.0
// Estimate displacement on a sparse grid. No CPU readback or stored frames.
struct MatchConfig {
    size: vec4f,
    clock: vec4f,
    shutter: vec4f,
    grid: vec4f,
};
@group(0) @binding(0) var<uniform> cfg: MatchConfig;
@group(0) @binding(1) var current: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var previous: texture_2d<f32>;

const still = vec4f(128. / 255., 128. / 255., 0., 1.);

fn patch_uv(index: i32) -> vec2f {
    return vec2f(f32(index % 3 - 1), f32(index / 3 - 1)) * 1.25 * cfg.shutter.w / cfg.size.xy;
}

@fragment fn fs_main(@builtin(position) p: vec4f) -> @location(0) vec4f {
    let uv = p.xy / cfg.grid.xy;
    var a: array<vec4f, 9>;
    var b: array<vec4f, 9>;
    var spread = vec2f(0.);
    var baseline = 0.;
    for (var i = 0; i < 9; i++) {
        let pos = uv + patch_uv(i);
        a[i] = textureSampleLevel(current, linear_sampler, pos, 0.);
        b[i] = textureSampleLevel(previous, linear_sampler, pos, 0.);
        let d = a[i] - b[i];
        baseline += dot(d,d);
        let da = a[i] - a[0];
        let db = b[i] - b[0];
        spread += vec2f(dot(da,da), dot(db,db));
    }
    // A flat color change has no measurable direction. Ignore codec noise too.
    if (baseline < 0.003 || max(spread.x,spread.y) < 0.003) { return still; }

    // Anchor the more detailed side of a moving edge. In a disoccluded tile
    // the old frame often contains the only recognizable part of the subject.
    let reverse = spread.y > spread.x;
    var best = vec2f(0.);
    var error = baseline;
    var stride = cfg.shutter.w * 4.;
    for (var level = 0; level < 9 && stride >= 0.49; level++) {
        let center = best;
        for (var j = 0; j < 9; j++) {
            if (j == 4) { continue; }
            let candidate = center + vec2f(f32(j % 3 - 1), f32(j / 3 - 1)) * stride;
            let base = uv + candidate / cfg.size.xy;
            if (any(base < vec2f(0.)) || any(base > vec2f(1.))) { continue; }
            // Prefer the nearer match in repeating patterns and along long edges.
            let dist = candidate / (cfg.shutter.w * 8.);
            var cost = 0.03 * baseline * dot(dist,dist);
            for (var k = 0; k < 9; k++) {
                let at = base + patch_uv(k);
                var d: vec4f;
                if (reverse) {
                    d = b[k] - textureSampleLevel(current, linear_sampler, at, 0.);
                } else {
                    d = a[k] - textureSampleLevel(previous, linear_sampler, at, 0.);
                }
                cost += dot(d,d);
                if (cost >= error) { break; }
            }
            if (cost < error) {
                best = candidate;
                error = cost;
            }
        }
        stride *= 0.5;
    }
    // Poor matches and unrelated shots stay sharp. Only a displacement is
    // returned. No color from the old frame can bleed into the result.
    let confidence = 1. - smoothstep(0.12, 0.55, error / baseline);
    let velocity = select(-best, best, reverse) * confidence;
    return vec4f((128. + 127. * velocity / (8. * cfg.shutter.w)) / 255., confidence, 1.);
}
