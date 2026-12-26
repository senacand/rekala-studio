// SPDX-License-Identifier: MPL-2.0
//! Frame-local uniform addresses backed by reusable, renderer-owned GPU pages.
//! A draw cannot reuse a sibling's slot, even across nested cameras and FX
//! passes. Queue writes are ordered after the preceding frame's submission.
use super::*;
use bytemuck::Pod;

const SLOTS: usize = 256;
const MAX_PAGES: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Surface,
    Shadow,
    Mask,
    Distance,
}
struct Slot {
    kind: Kind,
    texture: Texture,
    group: BindGroup,
    size: usize,
}
struct Page {
    buffer: Buffer,
    staging: Vec<u8>,
    slots: Vec<Option<Slot>>,
    left: usize,
    right: usize,
    used: usize,
}
impl Page {
    fn new(gpu: &Gpu, stride: usize) -> Self {
        let size = stride * SLOTS;
        let buffer = gpu.device.create_buffer(&BufferDescriptor {
            label: Some("3D draw parameters"),
            size: size as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            buffer,
            staging: vec![0; size],
            slots: Vec::with_capacity(SLOTS),
            left: size,
            right: 0,
            used: 0,
        }
    }
    fn flush(&mut self, q: &Queue) {
        if self.left < self.right {
            q.write_buffer(
                &self.buffer,
                self.left as u64,
                &self.staging[self.left..self.right],
            );
            self.left = self.staging.len();
            self.right = 0;
        }
    }
}

pub(super) struct Pool {
    pages: Vec<Page>,
    next: usize,
    stride: usize,
    surface: BindGroupLayout,
    shadow: BindGroupLayout,
    mask: BindGroupLayout,
    distance: BindGroupLayout,
}
impl Pool {
    pub fn new(
        d: &Device,
        surface: &RenderPipeline,
        shadow: &RenderPipeline,
        mask: &RenderPipeline,
        distance: &RenderPipeline,
    ) -> Self {
        let align = (d.limits().min_uniform_buffer_offset_alignment as usize).max(4);
        let stride = 256usize.next_multiple_of(align);
        Self {
            pages: Vec::new(),
            next: 0,
            stride,
            surface: surface.get_bind_group_layout(1),
            shadow: shadow.get_bind_group_layout(0),
            mask: mask.get_bind_group_layout(0),
            distance: distance.get_bind_group_layout(0),
        }
    }
    pub fn begin(&mut self) {
        self.next = 0;
        for page in &mut self.pages {
            page.used = 0;
        }
    }
    pub fn clear(&mut self) {
        self.pages.clear();
        self.next = 0;
    }
    pub fn upload(&mut self, q: &Queue, finish: bool) {
        if finish {
            self.pages.truncate(self.next.div_ceil(SLOTS));
        }
        for page in &mut self.pages {
            page.flush(q);
            if finish {
                page.slots.truncate(page.used);
            }
        }
    }
    pub fn bind<T: Pod>(
        &mut self,
        gpu: &Gpu,
        kind: Kind,
        data: &T,
        texture: &Texture,
        sampler: &Sampler,
    ) -> BindGroup {
        let layout = match kind {
            Kind::Surface => &self.surface,
            Kind::Shadow => &self.shadow,
            Kind::Mask => &self.mask,
            Kind::Distance => &self.distance,
        };
        let bytes = bytemuck::bytes_of(data);
        let index = self.next / SLOTS;
        if index >= MAX_PAGES
            || bytes.len() > self.stride
            || bytes.is_empty()
            || !bytes.len().is_multiple_of(4)
        {
            return super::pipeline::bind(gpu, layout, &uniform(gpu, data), texture, sampler);
        }
        let slot = self.next % SLOTS;
        self.next += 1;
        if index == self.pages.len() {
            self.pages.push(Page::new(gpu, self.stride));
        }
        let page = &mut self.pages[index];
        page.used = slot + 1;
        let pos = slot * self.stride;
        let end = pos + bytes.len();
        if &page.staging[pos..end] != bytes {
            page.staging[pos..end].copy_from_slice(bytes);
            page.left = page.left.min(pos);
            page.right = page.right.max(end);
        }
        if let Some(Some(v)) = page.slots.get(slot)
            && v.kind == kind
            && v.texture == *texture
            && v.size == bytes.len()
        {
            return v.group.clone();
        }
        let view = texture.create_view(&Default::default());
        let group = gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("3D draw bindings"),
            layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::Buffer(BufferBinding {
                        buffer: &page.buffer,
                        offset: pos as u64,
                        size: BufferSize::new(bytes.len() as u64),
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(sampler),
                },
            ],
        });
        let next = Some(Slot {
            kind,
            texture: texture.clone(),
            group: group.clone(),
            size: bytes.len(),
        });
        if let Some(item) = page.slots.get_mut(slot) {
            *item = next;
        } else {
            page.slots.push(next);
        }
        group
    }
}
