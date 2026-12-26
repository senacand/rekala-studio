// SPDX-License-Identifier: MPL-2.0
use super::*;
use wgpu::util::DeviceExt;
pub(super) struct Grader {
    pipeline: RenderPipeline,
    cache: HashMap<String, ([[f32; 4]; 3], Buffer)>,
}
impl Grader {
    pub fn new(d: &Device) -> Result<Self> {
        Ok(Self {
            pipeline: pipeline(d, include_str!("lut.wgsl"), "Color table", false, 1, None)?,
            cache: HashMap::new(),
        })
    }
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    pub fn run(
        &mut self,
        gpu: &Gpu,
        f: &mut Frame,
        v: &View<'_>,
        layer: &Layer,
        src: &Texture,
    ) -> Result<Texture> {
        let a = v.project.asset(&layer.asset).context("Missing LUT")?;
        let key = format!("{}:{}", layer.asset, s(a, "hash"));
        if !self.cache.contains_key(&key) {
            let lut = crate::lut::Table::read(&resolve(v.root, s(a, "path"))?)?;
            let table = gpu.device.create_buffer_init(&util::BufferInitDescriptor {
                label: Some("LUT RGB lattice"),
                contents: bytemuck::cast_slice(&lut.colors),
                usage: BufferUsages::STORAGE,
            });
            let values = [
                glam::Vec3::from(lut.low).extend(0.).to_array(),
                glam::Vec3::from(lut.high).extend(0.).to_array(),
                [lut.size as f32, lut.dims as f32, 1., 0.],
            ];
            if self.cache.len() >= 32 {
                self.cache.clear();
            }
            self.cache.insert(key.clone(), (values, table));
        }
        let (values, colors) = self.cache.get(&key).context("Missing color table")?;
        let mut values = *values;
        values[2][2] = layer.f("strength", v.tick, 1.);
        let image = src.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Color mapping"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&image),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: uniform(gpu, &values).as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: colors.as_entire_binding(),
                },
            ],
        });
        let result = gpu.target(src.width(), src.height());
        let dest = result.create_view(&Default::default());
        let mut pass = f.cmd.begin_render_pass(&RenderPassDescriptor {
            label: Some("Apply color table"),
            color_attachments: &[attachment(&dest, Some(Color::TRANSPARENT))],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
        f.triangles += 1;
        Ok(result)
    }
}
