# Window and viewport decision

Rekala Studio uses egui 0.37 with eframe on desktop and wgpu 30. The editor owns the output texture, the window displays it and offscreen operations can use the renderer without a window. The timeline uses a custom painter and hit testing. The inspector uses standard input controls with the application's existing units and shortcuts.

## What decided it

The GPU preview must remain on the graphics device while the mouse moves or a video plays. The presenter needs to replace the current view during resize, dock within clipped panels, composite controls above it and share resources with the renderer.

| Requirement | GPUI 0.3.0 | egui 0.37 |
| --- | --- | --- |
| Windows GPU preview | The published crate gates its surface element and paint_surface on macOS or iOS. Integrating a separate wgpu target would need an additional interop path. | eframe exposes the render state. egui-wgpu can register a texture view and update its binding when dimensions change. |
| Inspector and captions | Flexible input handlers. Building editing behavior on them requires extra work. | TextEdit supports composition events, clipboard, selection and multiline editing. Test Windows IMEs and keep project typography independent of UI fonts. |
| Large timelines | Canvas and virtualized lists are available. | A painter handles the ruler and keys. Virtual rows bound the work for a large property list. |
| Change risk | The project documents breaking changes before 1.0. | Pin egui, eframe and egui-wgpu to compatible versions, keep display code outside the project model. |

## Measured check

Run `cargo run --example viewport --locked` with WGPU_BACKEND set to dx12 and again with vulkan. On a Windows RTX 5080 both passed. The test renders into 3840 × 2160, 1080 × 1920 and 779 × 541 textures. It reuses the same UI identifier and checks both a sampled pixel and the untouched clipped region in an 801 × 487 target. The test reads back only the final verification image. These checks establish texture interoperability, not decoder throughput or a 60 fps guarantee.

## Sources

- [GPUI release and design](https://docs.rs/crate/gpui/0.3.0) and [the upstream texture discussion](https://github.com/zed-industries/zed/discussions/64849). The published 0.3.0 sources in src/elements/surface.rs and src/window.rs were inspected for platform support.
- [egui-wgpu texture registration](https://docs.rs/egui-wgpu/0.37.0/egui_wgpu/struct.Renderer.html#method.register_native_texture) and [the eframe render state](https://docs.rs/eframe/0.37.0/eframe/struct.CreationContext.html#structfield.wgpu_render_state).
- [Window input and IME changes](https://github.com/emilk/egui/blob/main/crates/egui-winit/CHANGELOG.md).
