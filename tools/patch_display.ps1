# SPDX-License-Identifier: MPL-2.0
# Regenerate the egui-wgpu integration patches from Cargo's published sources.
# The Rust app and its GUI share a GPU. Surface reconfiguration needs an idle
# queue. Keep every worker submission outside the brief configure call.
param([Parameter(Mandatory)][string]$Registry)
$ErrorActionPreference='Stop'
$base=(Resolve-Path -LiteralPath (Join-Path $Registry 'egui-wgpu-0.37.0')).Path
$commit='7c0b40402271e8d40cda69f87cf3c2617c2e4382'
$info=Get-Content -Raw -LiteralPath (Join-Path $base '.cargo_vcs_info.json') | ConvertFrom-Json
if ($info.git.sha1 -ne $commit){throw 'Unexpected egui source revision'}
$dst=Join-Path $PSScriptRoot '../vendor/egui-wgpu'
New-Item -ItemType Directory -Force -Path "$dst/src"|Out-Null
foreach ($name in 'Cargo.toml','README.md','src/capture.rs','src/egui.wgsl','src/lib.rs','src/renderer.rs','src/setup.rs','src/texture_copy.wgsl','src/winit.rs'){
    Copy-Item -LiteralPath (Join-Path $base $name) -Destination (Join-Path $dst $name)
}
$license=Join-Path $dst 'LICENSE-MIT'
if(!(Test-Path -LiteralPath $license)){
    Invoke-WebRequest "https://raw.githubusercontent.com/emilk/egui/master/LICENSE-MIT" -OutFile $license
}
if((Get-Content -LiteralPath $license -Raw) -notmatch "Permission is hereby granted"){throw 'Missing license'}
$file=Join-Path $dst 'src/winit.rs'
$old=[System.IO.File]::ReadAllText($file)
$line='            .configure(&render_state.device, &surf_config);'
$point=$old.IndexOf($line,[System.StringComparison]::Ordinal)
if($point -lt 0){throw 'Unexpected surface initialization'}
$point=$old.LastIndexOf('        surface_state',$point,[System.StringComparison]::Ordinal)
if($point -lt 0){throw 'Unexpected surface configuration'}
$lock=@'
        // MV Studio: no worker submissions during the device idle check.
        let _surface = crate::SURFACE_ACCESS.write().unwrap_or_else(|e| e.into_inner());
'@
[System.IO.File]::WriteAllText($file,$old.Insert($point,$lock+[Environment]::NewLine))
$lib=Join-Path $dst 'src/lib.rs'
[System.IO.File]::AppendAllText($lib,@'

// MV Studio integration. Keep recording, rendering and readback parallel.
// Only the submission itself competes with the window's configure operation.
static SURFACE_ACCESS: std::sync::RwLock<()> = std::sync::RwLock::new(());

/// Submit work from a renderer that shares the display device.
pub fn submit_offscreen(
    queue: &wgpu::Queue,
    commands: wgpu::CommandBuffer,
) -> wgpu::SubmissionIndex {
    let _permit = SURFACE_ACCESS.read().unwrap_or_else(|e| e.into_inner());
    queue.submit([commands])
}
'@)

# Epaint 0.37 defaults to alpha = 1 - (1 - coverage)^2. On pale surfaces that
# white-on-dark compensation makes black labels noticeably heavier. Choose
# the coverage in the glyph draw, without a second atlas or changing video.
$source=Join-Path $dst 'src/renderer.rs'
$rs=[System.IO.File]::ReadAllText($source)
$draw='render_pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);'
if(!$rs.Contains($draw)){throw 'Unexpected mesh draw call'}
$useAtlas=@'
let glyphs = match mesh.texture_id {
                            egui::TextureId::Managed(0) => 1,
                            egui::TextureId::User(_) => 2,
                            _ => 0,
                        };
                        render_pass.draw_indexed(0..mesh.indices.len() as u32, 0, glyphs..glyphs+1);
'@
[System.IO.File]::WriteAllText($source,$rs.Replace($draw,$useAtlas))
$wgsl=Join-Path $dst 'src/egui.wgsl'
$source=[System.IO.File]::ReadAllText($wgsl)
if(!$source.Contains('out.color = unpack_color(a_color);')){throw 'Unexpected GUI vertex format'}
$source=$source.Replace('    @builtin(position) position:',"    @location(2) dark_glyph: f32,`n    @builtin(position) position:")
$source=$source.Replace('    @location(2) a_color: u32,',"    @location(2) a_color: u32,`n    @builtin(instance_index) glyphs: u32,")
$vertex=@'
out.color = unpack_color(a_color);
    let ink = dot(out.color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    out.dark_glyph = select(select(0.0, -1.0, glyphs == 2u), 1.0 - smoothstep(0.12, 0.54, ink), glyphs == 1u);
'@
$source=$source.Replace('out.color = unpack_color(a_color);',$vertex)
$coverage=@'
// Recover raw black-on-light glyph coverage. Solid geometry has alpha 1,
// and native preview images never use the managed font atlas.
fn mask(in: VertexOutput) -> vec4<f32> {
    let tex = sample_texture(in);
    // Motion frames have no mip chain. Integrate a small grid on the GPU
    // when fitted views reduce them, especially in a camera inset.
    let dx = dpdx(in.tex_coord);
    let dy = dpdy(in.tex_coord);
    if in.dark_glyph < -0.5 {
        let size = vec2<f32>(textureDimensions(r_tex_color, 0));
        let span = max(length(dx * size), length(dy * size));
        if span < 1.35 { return tex; }
        let n = select(2u, select(3u, 4u, span > 6.0), span > 3.5);
        var sum = vec4<f32>(0.0);
        for(var j=0u; j<n; j++){
            for(var i=0u; i<n; i++){
                let o = (vec2<f32>(f32(i), f32(j)) + 0.5) / f32(n) - 0.5;
                sum += textureSampleLevel(r_tex_color, r_tex_sampler, in.tex_coord + o.x*dx + o.y*dy, 0.0);
            }
        }
        return sum / f32(n*n);
    }
    let base = 1.0 - sqrt(max(0.0, 1.0 - tex.a));
    let mono = all(abs(tex.rgb - vec3<f32>(tex.a)) < vec3<f32>(0.004));
    return mix(tex, vec4<f32>(base), select(0.0, in.dark_glyph, mono));
}

@fragment
fn fs_main_linear_framebuffer
'@
$source=$source.Replace('let tex_gamma = sample_texture(in);','let tex_gamma = mask(in);')
$source=$source.Replace("`r`n","`n").Replace("@fragment`nfn fs_main_linear_framebuffer",$coverage)
if(!$source.Contains('fn mask(')){throw 'Unexpected GUI shader'}
[System.IO.File]::WriteAllText($wgsl,$source)
