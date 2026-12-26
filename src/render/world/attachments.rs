// SPDX-License-Identifier: MPL-2.0
//! Offscreen multisample attachments are private to a render pass. Unlike
//! the resolved picture they never escape to an effect or the preview cache.
use super::*;

#[derive(Clone)]
pub(in crate::render) struct Attachments {
    size: [u32; 2],
    pub(super) depth: TextureView,
    pub(super) multi: Option<TextureView>,
    pub(super) coverage: Option<TextureView>,
    pub(super) focus: Option<super::focus::Buffers>,
}
impl Renderer {
    pub(super) fn attachments(&mut self, size: [u32; 2], mask: bool) -> Attachments {
        if self.attachments.as_ref().is_some_and(|x| x.size != size) {
            self.attachments = None;
        }
        let gpu = &self.gpu;
        let n = self.msaa;
        let view = |kind| attachment_tex(gpu, size, kind, n).create_view(&Default::default());
        let buffers = self.attachments.get_or_insert_with(|| Attachments {
            size,
            depth: view(DEPTH),
            multi: (n > 1).then(|| view(DISPLAY)),
            coverage: None,
            focus: None,
        });
        if mask && n > 1 && buffers.coverage.is_none() {
            buffers.coverage = Some(view(DISPLAY));
        }
        buffers.clone()
    }
}
