use super::{DrawableGraphicsManager, static_graphics};
use ascending_graphics::{
    AdapterOptions, AsBufferPass, AtlasSet, EnabledPipelines, GpuRenderer, Image, ImageRenderer,
    InstanceExt, RenderImage, SetBuffers, System,
    camera::{Projection, controls::FlatControls},
    wgpu,
    winit::{dpi::PhysicalSize, event::WindowEvent, event_loop::ActiveEventLoop, window::Window},
};
use std::sync::Arc;

pub struct GraphicsController {
    instance: wgpu::Instance,
    gpu: GpuRenderer,
    system: System<FlatControls>,
    atlas: AtlasSet,
    images: Vec<Option<Image>>,
    batch: ImageRenderer,
}

impl GraphicsController {
    pub fn new(events: &ActiveEventLoop) -> Self {
        let attributes = Window::default_attributes()
            .with_title("Insanity Engine Rust")
            .with_inner_size(PhysicalSize::new(800, 600));
        let window = Arc::new(
            events
                .create_window(attributes)
                .expect("create engine window"),
        );
        let instance = wgpu::Instance::default();
        let options = AdapterOptions {
            allowed_backends: wgpu::Backends::all(),
            power: Default::default(),
            compatible_surface: Some(
                instance
                    .create_surface(window.clone())
                    .expect("create window surface"),
            ),
        };
        let mut gpu = pollster::block_on(instance.create_device(
            window,
            options,
            &Default::default(),
            wgpu::PresentMode::AutoVsync,
            EnabledPipelines {
                image_pipeline: true,
                ..Default::default()
            },
        ))
        .expect("initialize GPU renderer");
        let size = gpu.size();
        let system = System::new(
            &mut gpu,
            Projection::Orthographic {
                left: 0.,
                right: 800.,
                bottom: -600.,
                top: 0.,
                near: -1.,
                far: 1.,
            },
            FlatControls::new(Default::default()),
            [size.width, size.height],
        );
        let atlas = AtlasSet::new(&mut gpu, wgpu::TextureFormat::Rgba8UnormSrgb, false, 2048);
        let batch = ImageRenderer::new(&gpu).expect("create sprite batch");
        gpu.window().request_redraw();
        Self {
            instance,
            gpu,
            system,
            atlas,
            images: Vec::new(),
            batch,
        }
    }

    pub fn window(&self) -> &Window {
        self.gpu.window()
    }

    pub fn begin_frame(&mut self, event: &WindowEvent) -> bool {
        let size = self.window().inner_size();
        if size.width == 0 || size.height == 0 {
            return false;
        }
        let ready = self
            .gpu
            .update(&self.instance, event)
            .expect("update window surface");
        if let WindowEvent::Resized(size) = event {
            self.gpu.update_depth_texture();
            self.system
                .update_screen(&self.gpu, [size.width as f32, size.height as f32]);
        }
        ready
    }

    pub fn render(&mut self, scene: &DrawableGraphicsManager) {
        let gpu = &mut self.gpu;
        // Static objects are append-only. Rebuild the batch only when new ones arrive.
        if self.images.len() < scene.objects.len() {
            for object in &scene.objects[self.images.len()..] {
                self.images.push(static_graphics::upload(
                    object.as_ref(),
                    gpu,
                    &mut self.atlas,
                ));
            }
            for image in self.images.iter_mut().flatten() {
                self.batch.update(image, gpu, &mut self.atlas, 0);
            }
            self.batch.finalize(gpu);
        }

        let mut encoder = gpu.device().create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: gpu.frame_buffer().as_ref().expect("acquired frame"),
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        // Linear equivalents of sRGB (100, 149, 255).
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.12744,
                            g: 0.30054,
                            b: 1.,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: gpu.depth_buffer(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_buffers(gpu.buffer_object.as_buffer_pass());
            pass.set_bind_group(0, self.system.bind_group(), &[]);
            pass.render_image(gpu, &self.batch, &self.atlas, 0);
        }
        gpu.queue().submit([encoder.finish()]);
        gpu.present().expect("present frame");
        gpu.window().request_redraw();
    }
}
