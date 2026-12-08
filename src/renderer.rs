use crate::{motion::Rect, tiles::Atlas};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use wgpu::{
    self as w,
    rwh::{HasDisplayHandle, HasWindowHandle},
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Transform {
    offset: [f32; 2],
    scale: [f32; 2],
    opacity: [f32; 4],
}

pub(crate) struct Layer {
    pub bounds: Rect,
    pub level: usize,
    uniforms: w::Buffer,
    bind: w::BindGroup,
}

pub(crate) struct Renderer {
    _instance: w::Instance,
    surface: w::Surface<'static>,
    device: w::Device,
    queue: w::Queue,
    config: w::SurfaceConfiguration,
    pipeline: w::RenderPipeline,
    layout: w::BindGroupLayout,
    sampler: w::Sampler,
}

impl Renderer {
    pub fn window(
        window: Arc<impl HasWindowHandle + HasDisplayHandle + Send + Sync + 'static>,
        size: [u32; 2],
    ) -> Result<Self> {
        let instance = w::Instance::new(&w::InstanceDescriptor::from_env_or_default());
        let surface = instance.create_surface(window)?;
        Self::new(instance, surface, size)
    }

    #[cfg(target_os = "macos")]
    pub unsafe fn appkit(
        view: std::ptr::NonNull<std::ffi::c_void>,
        size: [u32; 2],
    ) -> Result<Self> {
        let instance = w::Instance::new(&w::InstanceDescriptor::from_env_or_default());
        // The ScreenSaverView owns the NSView and drops the player before releasing it.
        let surface = unsafe {
            instance.create_surface_unsafe(w::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: w::rwh::RawDisplayHandle::AppKit(
                    w::rwh::AppKitDisplayHandle::new(),
                ),
                raw_window_handle: w::rwh::RawWindowHandle::AppKit(
                    w::rwh::AppKitWindowHandle::new(view),
                ),
            })?
        };
        Self::new(instance, surface, size)
    }

    fn new(instance: w::Instance, surface: w::Surface<'static>, size: [u32; 2]) -> Result<Self> {
        let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .context("No graphics adapter for Deep Sky Glide")?;
        let (device, queue) = pollster::block_on(adapter.request_device(&w::DeviceDescriptor {
            required_limits: w::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))?;
        let mut config = surface
            .get_default_config(&adapter, size[0].max(1), size[1].max(1))
            .context("No supported display format")?;
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(srgb) = formats.into_iter().find(w::TextureFormat::is_srgb) {
            config.format = srgb;
        }
        surface.configure(&device, &config);
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Panorama"),
            source: w::ShaderSource::Wgsl(include_str!("panorama.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&w::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                w::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Texture {
                        sample_type: w::TextureSampleType::Float { filterable: true },
                        view_dimension: w::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                w::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Sampler(w::SamplerBindingType::Filtering),
                    count: None,
                },
                w::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: w::ShaderStages::FRAGMENT,
                    ty: w::BindingType::Buffer {
                        ty: w::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&w::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(w::ColorTargetState {
                    format: config.format,
                    blend: Some(w::BlendState::ALPHA_BLENDING),
                    write_mask: w::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let sampler = device.create_sampler(&w::SamplerDescriptor {
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            ..Default::default()
        });
        Ok(Self {
            _instance: instance,
            surface,
            device,
            queue,
            config,
            pipeline,
            layout,
            sampler,
        })
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size.contains(&0) || size == [self.config.width, self.config.height] {
            return;
        }
        self.config.width = size[0];
        self.config.height = size[1];
        self.surface.configure(&self.device, &self.config);
    }

    pub fn upload(&self, atlas: Atlas) -> Layer {
        let [width, height] = atlas.layout.size;
        let size = w::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&w::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format: w::TextureFormat::Rgba8UnormSrgb,
            usage: w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            texture.as_image_copy(),
            &atlas.rgba,
            w::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            size,
        );
        let view = texture.create_view(&Default::default());
        let uniforms = self.device.create_buffer(&w::BufferDescriptor {
            label: None,
            size: size_of::<Transform>() as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = self.device.create_bind_group(&w::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                w::BindGroupEntry {
                    binding: 0,
                    resource: w::BindingResource::TextureView(&view),
                },
                w::BindGroupEntry {
                    binding: 1,
                    resource: w::BindingResource::Sampler(&self.sampler),
                },
                w::BindGroupEntry {
                    binding: 2,
                    resource: uniforms.as_entire_binding(),
                },
            ],
        });
        Layer {
            bounds: atlas.layout.bounds,
            level: atlas.layout.level,
            uniforms,
            bind,
        }
    }

    pub fn draw(&mut self, layers: &[(&Layer, Rect, f32)]) -> Result<bool> {
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(w::SurfaceError::Outdated | w::SurfaceError::Lost) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            Err(w::SurfaceError::Timeout) => return Ok(false),
            Err(error) => return Err(error.into()),
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::BLACK),
                        store: w::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            for &(layer, rect, opacity) in layers {
                let transform = Transform {
                    offset: std::array::from_fn(|i| {
                        ((rect.origin[i] - layer.bounds.origin[i]) / layer.bounds.size[i]) as f32
                    }),
                    scale: std::array::from_fn(|i| (rect.size[i] / layer.bounds.size[i]) as f32),
                    opacity: [opacity, 0.0, 0.0, 0.0],
                };
                self.queue
                    .write_buffer(&layer.uniforms, 0, bytemuck::bytes_of(&transform));
                pass.set_bind_group(0, &layer.bind, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(true)
    }
}
