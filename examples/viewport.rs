// SPDX-License-Identifier: MPL-2.0
//! Prove a changing wgpu texture can be sampled directly in the UI, then resized.
use eframe::egui_wgpu::{Renderer, ScreenDescriptor};
use egui::{
    Color32, Rect,
    epaint::{ClippedPrimitive, Mesh, Primitive},
    pos2, vec2,
};
use rekala_studio::gpu::*;
fn main() -> anyhow::Result<()> {
    let gpu = Gpu::headless()?;
    let (d, q) = (&gpu.device, &gpu.queue);
    let mut ui = Renderer::new(d, DISPLAY, Default::default());
    let mut id = None;
    for (n, (width, height, reference)) in [
        (3840, 2160, [245u8, 68, 25, 255]),
        (1080, 1920, [87, 217, 193, 255]),
        (779, 541, [71, 60, 235, 255]),
    ]
    .into_iter()
    .enumerate()
    {
        let source = gpu.target(width, height);
        let src = source.create_view(&Default::default());
        let dest = gpu.target(801, 487);
        let dst = dest.create_view(&Default::default());
        if let Some(i) = id {
            ui.update_egui_texture_from_wgpu_texture(d, &src, wgpu::FilterMode::Linear, i);
        } else {
            id = Some(ui.register_native_texture(d, &src, wgpu::FilterMode::Linear));
        }
        let rect = Rect::from_min_size(pos2(21., 18.), vec2(772., 450.));
        let mut mesh = Mesh::with_texture(id.ok_or_else(|| anyhow::anyhow!("No viewport registered"))?);
        mesh.add_rect_with_uv(
            rect,
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
        let jobs = [ClippedPrimitive {
            clip_rect: rect,
            primitive: Primitive::Mesh(mesh),
        }];
        let screen = ScreenDescriptor {
            size_in_pixels: [801, 487],
            pixels_per_point: 1.,
        };
        let mut cmd = d.create_command_encoder(&Default::default());
        let [r, g, b, a] = reference.map(|x| x as f64 / 255.);
        let clear = wgpu::Color { r, g, b, a };
        cmd.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[attachment(&src, Some(clear))],
            ..Default::default()
        });
        let preparation = ui.update_buffers(d, q, &mut cmd, &jobs, &screen);
        let pass = cmd.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[attachment(&dst, Some(wgpu::Color::BLACK))],
            ..Default::default()
        });
        ui.render(&mut pass.forget_lifetime(), &jobs, &screen);
        q.submit(preparation.into_iter().chain([cmd.finish()]));
        // The probe alone reads screen pixels back. Normal preview never reads its GPU texture.
        let screen = gpu.pixels(&dest)?;
        anyhow::ensure!(
            screen.get_pixel_checked(0, 0).map(|p| p.0) == Some([0, 0, 0, 255]),
            "Outside the viewport should stay black"
        );
        anyhow::ensure!(
            screen.get_pixel_checked(400, 240).map(|p| p.0) == Some(reference),
            "Native texture does not match framebuffer"
        );
        println!(
            "{n}: {} {width}x{height} clipped native texture sampled correctly",
            gpu.name
        );
    }
    ui.free_texture(&id.ok_or_else(|| anyhow::anyhow!("No viewport registered"))?);
    Ok(())
}
