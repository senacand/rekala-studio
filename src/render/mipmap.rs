// SPDX-License-Identifier: MPL-2.0
use super::{Frame, Renderer};
use crate::gpu::attachment;
use wgpu::*;
impl Renderer {
    /// Upload only level zero. Construct the remaining levels on the GPU
    /// before an image can enter the resident asset cache. A static texture
    /// can be held across frames, including when a frame is abandoned.
    pub(super) fn upload_filtered(&self, pixels: &image::RgbaImage) -> anyhow::Result<Texture> {
        let image =
            super::pipeline::upload_rgba(&self.gpu, pixels.width(), pixels.height(), pixels.as_raw(), true)?;
        if image.mip_level_count() > 1 {
            let mut cmd = self.gpu.device.create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Asset mipmaps"),
            });
            self.downsample(&mut cmd, &image);
            self.gpu.submit(cmd.finish());
        }
        Ok(image)
    }
    /// Lens effects sample explicit LODs. Keep the whole pyramid on the device.
    pub(super) fn pyramid(&self, f: &mut Frame, src: &Texture) -> Texture {
        self.build_pyramid(&mut f.cmd, src)
    }
    pub(super) fn build_pyramid(&self, cmd: &mut CommandEncoder, src: &Texture) -> Texture {
        let levels = src.width().max(src.height()).ilog2() + 1;
        if levels <= 1 {
            return src.clone();
        }
        let device = &self.gpu.device;
        let image = device.create_texture(&TextureDescriptor {
            label: Some("Lens pyramid"),
            size: src.size(),
            sample_count: 1,
            mip_level_count: levels,
            dimension: TextureDimension::D2,
            format: src.format(),
            usage: src.usage(),
            view_formats: &[],
        });
        cmd.copy_texture_to_texture(src.as_image_copy(), image.as_image_copy(), src.size());
        self.downsample(cmd, &image);
        image
    }
    fn downsample(&self, cmd: &mut CommandEncoder, image: &Texture) {
        let levels = image.mip_level_count();
        let level = |base_mip_level| {
            image.create_view(&TextureViewDescriptor {
                base_mip_level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let mut prev = level(0);
        for i in 1..levels {
            let next = level(i);
            self.reduce(cmd, &prev, &next);
            prev = next;
        }
    }

    /// Downsample one level without allocating a full-size duplicate. Motion
    /// analysis discards the largest levels before searching for matches.
    pub(super) fn half_image(&self, f: &mut Frame, source: &Texture) -> Texture {
        let target = self
            .gpu
            .target((source.width() / 2).max(1), (source.height() / 2).max(1));
        self.reduce(
            &mut f.cmd,
            &source.create_view(&Default::default()),
            &target.create_view(&Default::default()),
        );
        target
    }

    fn reduce(&self, cmd: &mut CommandEncoder, prev: &TextureView, next: &TextureView) {
        let group = self.gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Downsample"),
            layout: &self.mipmap.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(prev),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut pass = cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Lens mip"),
            color_attachments: &[attachment(next, Some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(&self.mipmap);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
    }
}
