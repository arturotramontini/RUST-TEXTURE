use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::mesh::{build_axes_lines, build_ground_grid, LineVertex, MeshData, TexturedVertex};
use crate::state::{FilterMode, WrapMode, MSAA_SAMPLE_COUNT};
use crate::texture::LoadedTexture;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct SceneUniform {
    pub view_proj: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub light_dir: [f32; 4],
    pub uv_params: [f32; 4],
    pub mode_params: [u32; 4],
}

pub struct GpuState {
    pub view_window: Arc<Window>,
    pub view_surface: wgpu::Surface<'static>,
    pub view_config: wgpu::SurfaceConfiguration,

    pub hud_window: Arc<Window>,
    pub hud_surface: wgpu::Surface<'static>,
    pub hud_config: wgpu::SurfaceConfiguration,

    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub msaa_view: wgpu::TextureView,
    pub depth_view: wgpu::TextureView,

    pub scene_buffer: wgpu::Buffer,
    pub scene_bind_group: wgpu::BindGroup,

    pub texture_bgl: wgpu::BindGroupLayout,
    pub albedo_texture: wgpu::Texture,
    pub albedo_view: wgpu::TextureView,
    pub albedo_sampler: wgpu::Sampler,
    pub texture_bind_group: wgpu::BindGroup,

    pub mesh_pipeline: wgpu::RenderPipeline,
    pub world_line_pipeline: wgpu::RenderPipeline,
    pub model_line_pipeline: wgpu::RenderPipeline,

    pub mesh_vertex_buffer: wgpu::Buffer,
    pub mesh_index_buffer: wgpu::Buffer,
    pub mesh_index_count: u32,
    pub wire_vertex_buffer: wgpu::Buffer,
    pub wire_vertex_count: u32,

    pub grid_vertex_buffer: wgpu::Buffer,
    pub grid_vertex_count: u32,
    pub axes_vertex_buffer: wgpu::Buffer,
    pub axes_vertex_count: u32,

    pub egui_ctx: egui::Context,
    pub egui_state: egui_winit::State,
    pub egui_renderer: egui_wgpu::Renderer,
    pub preview_texture_handle: Option<egui::TextureHandle>,
}

impl GpuState {
    pub fn new(
        view_window: Arc<Window>,
        hud_window: Arc<Window>,
        initial_mesh: &MeshData,
        initial_texture: &LoadedTexture,
        filter_mode: FilterMode,
        wrap_mode: WrapMode,
    ) -> Self {
        let view_size = view_window.inner_size();
        let hud_size = hud_window.inner_size();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let view_surface = instance
            .create_surface(view_window.clone())
            .expect("Impossibile creare la surface 3D wgpu");
        let hud_surface = instance
            .create_surface(hud_window.clone())
            .expect("Impossibile creare la surface Controlli wgpu");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&view_surface),
            force_fallback_adapter: false,
        }))
        .expect("Nessun adapter GPU Metal/wgpu trovato");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("rust_texture_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .expect("Impossibile creare device/queue wgpu");

        let view_caps = view_surface.get_capabilities(&adapter);
        let view_format = view_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(view_caps.formats[0]);
        let view_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: view_format,
            width: view_size.width.max(1),
            height: view_size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: view_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        view_surface.configure(&device, &view_config);

        let hud_caps = hud_surface.get_capabilities(&adapter);
        let hud_format = hud_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(hud_caps.formats[0]);
        let hud_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: hud_format,
            width: hud_size.width.max(1),
            height: hud_size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: hud_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        hud_surface.configure(&device, &hud_config);

        let msaa_view = Self::create_msaa_view(
            &device,
            view_config.format,
            view_config.width,
            view_config.height,
        );
        let depth_view = Self::create_depth_view(&device, view_config.width, view_config.height);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("texture_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let scene_uniform = SceneUniform {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            model: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0, 2.0, 5.0, 1.0],
            light_dir: [-0.5, 0.8, 0.4, 0.0],
            uv_params: [1.0, 0.0, 0.0, 4.0],
            mode_params: [0, 0, 0, 0],
        };
        let scene_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene_buffer"),
            contents: bytemuck::cast_slice(&[scene_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene_bg"),
            layout: &scene_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene_buffer.as_entire_binding(),
            }],
        });

        let texture_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let (albedo_texture, albedo_view) = Self::upload_texture(&device, &queue, initial_texture);
        let albedo_sampler = Self::create_sampler(&device, filter_mode, wrap_mode);
        let texture_bind_group =
            Self::create_texture_bind_group(&device, &texture_bgl, &albedo_view, &albedo_sampler);

        let mesh_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("mesh_pipeline_layout"),
                bind_group_layouts: &[&scene_bgl, &texture_bgl],
                push_constant_ranges: &[],
            });
        let line_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("line_pipeline_layout"),
                bind_group_layouts: &[&scene_bgl],
                push_constant_ranges: &[],
            });

        let depth_stencil = Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });

        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mesh_pipeline"),
            layout: Some(&mesh_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_mesh"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<TexturedVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Uint32
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_mesh"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: view_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: depth_stencil.clone(),
            multisample: wgpu::MultisampleState {
                count: MSAA_SAMPLE_COUNT,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        let line_vbl = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<LineVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
        };

        let world_line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("world_line_pipeline"),
            layout: Some(&line_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_line_world"),
                buffers: &[line_vbl.clone()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_line"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: view_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: depth_stencil.clone(),
            multisample: wgpu::MultisampleState {
                count: MSAA_SAMPLE_COUNT,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        let model_line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("model_line_pipeline"),
            layout: Some(&line_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_line_model"),
                buffers: &[line_vbl],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_line"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: view_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: MSAA_SAMPLE_COUNT,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        let (mesh_vertex_buffer, mesh_index_buffer, mesh_index_count, wire_vertex_buffer, wire_vertex_count) =
            Self::create_mesh_buffers(&device, initial_mesh);

        let grid_verts = build_ground_grid(6);
        let grid_vertex_count = grid_verts.len() as u32;
        let grid_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("grid_vb"),
            contents: bytemuck::cast_slice(&grid_verts),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let axes_verts = build_axes_lines(2.4);
        let axes_vertex_count = axes_verts.len() as u32;
        let axes_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("axes_vb"),
            contents: bytemuck::cast_slice(&axes_verts),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let egui_ctx = egui::Context::default();
        let viewport_id = egui_ctx.viewport_id();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            viewport_id,
            &hud_window,
            Some(hud_window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, hud_config.format, None, 1, false);
        let preview_texture_handle = Some(egui_ctx.load_texture(
            "active_png_preview",
            initial_texture.to_egui_color_image(),
            egui::TextureOptions::LINEAR,
        ));

        Self {
            view_window,
            view_surface,
            view_config,
            hud_window,
            hud_surface,
            hud_config,
            device,
            queue,
            msaa_view,
            depth_view,
            scene_buffer,
            scene_bind_group,
            texture_bgl,
            albedo_texture,
            albedo_view,
            albedo_sampler,
            texture_bind_group,
            mesh_pipeline,
            world_line_pipeline,
            model_line_pipeline,
            mesh_vertex_buffer,
            mesh_index_buffer,
            mesh_index_count,
            wire_vertex_buffer,
            wire_vertex_count,
            grid_vertex_buffer,
            grid_vertex_count,
            axes_vertex_buffer,
            axes_vertex_count,
            egui_ctx,
            egui_state,
            egui_renderer,
            preview_texture_handle,
        }
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    fn create_mesh_buffers(
        device: &wgpu::Device,
        mesh: &MeshData,
    ) -> (wgpu::Buffer, wgpu::Buffer, u32, wgpu::Buffer, u32) {
        let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh_vb"),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh_ib"),
            contents: bytemuck::cast_slice(&mesh.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let wire = mesh.build_wireframe_lines([0.08, 0.96, 0.92, 0.72]);
        let wvb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("wire_vb"),
            contents: bytemuck::cast_slice(&wire),
            usage: wgpu::BufferUsages::VERTEX,
        });
        (vb, ib, mesh.indices.len() as u32, wvb, wire.len() as u32)
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn update_mesh(&mut self, mesh: &MeshData) {
        let (vb, ib, ic, wvb, wc) = Self::create_mesh_buffers(&self.device, mesh);
        self.mesh_vertex_buffer = vb;
        self.mesh_index_buffer = ib;
        self.mesh_index_count = ic;
        self.wire_vertex_buffer = wvb;
        self.wire_vertex_count = wc;
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    fn upload_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tex: &LoadedTexture,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let size = wgpu::Extent3d {
            width: tex.width.max(1),
            height: tex.height.max(1),
            depth_or_array_layers: 1,
        };
        let gpu_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("albedo_tex"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &gpu_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &tex.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * tex.width),
                rows_per_image: Some(tex.height),
            },
            size,
        );
        let view = gpu_tex.create_view(&wgpu::TextureViewDescriptor::default());
        (gpu_tex, view)
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    fn create_sampler(
        device: &wgpu::Device,
        filter_mode: FilterMode,
        wrap_mode: WrapMode,
    ) -> wgpu::Sampler {
        let filter = match filter_mode {
            FilterMode::Linear => wgpu::FilterMode::Linear,
            FilterMode::Nearest => wgpu::FilterMode::Nearest,
        };
        let address = match wrap_mode {
            WrapMode::Repeat => wgpu::AddressMode::Repeat,
            WrapMode::Clamp => wgpu::AddressMode::ClampToEdge,
            WrapMode::Mirror => wgpu::AddressMode::MirrorRepeat,
        };
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("albedo_sampler"),
            address_mode_u: address,
            address_mode_v: address,
            address_mode_w: address,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: filter,
            ..Default::default()
        })
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    fn create_texture_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture_bg"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn update_texture(
        &mut self,
        tex: &LoadedTexture,
        filter_mode: FilterMode,
        wrap_mode: WrapMode,
    ) {
        let (gpu_tex, view) = Self::upload_texture(&self.device, &self.queue, tex);
        self.albedo_texture = gpu_tex;
        self.albedo_view = view;
        self.albedo_sampler = Self::create_sampler(&self.device, filter_mode, wrap_mode);
        self.texture_bind_group = Self::create_texture_bind_group(
            &self.device,
            &self.texture_bgl,
            &self.albedo_view,
            &self.albedo_sampler,
        );

        let egui_opts = match filter_mode {
            FilterMode::Linear => egui::TextureOptions::LINEAR,
            FilterMode::Nearest => egui::TextureOptions::NEAREST,
        };
        self.preview_texture_handle = Some(self.egui_ctx.load_texture(
            "active_png_preview",
            tex.to_egui_color_image(),
            egui_opts,
        ));
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn update_sampler(&mut self, filter_mode: FilterMode, wrap_mode: WrapMode) {
        self.albedo_sampler = Self::create_sampler(&self.device, filter_mode, wrap_mode);
        self.texture_bind_group = Self::create_texture_bind_group(
            &self.device,
            &self.texture_bgl,
            &self.albedo_view,
            &self.albedo_sampler,
        );
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn create_msaa_view(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> wgpu::TextureView {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("msaa_tex"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: MSAA_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        tex.create_view(&wgpu::TextureViewDescriptor::default())
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("depth_tex"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: MSAA_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        tex.create_view(&wgpu::TextureViewDescriptor::default())
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn resize_view(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.view_config.width = width;
        self.view_config.height = height;
        self.view_surface.configure(&self.device, &self.view_config);
        self.msaa_view =
            Self::create_msaa_view(&self.device, self.view_config.format, width, height);
        self.depth_view = Self::create_depth_view(&self.device, width, height);
    }

    //--------------------------------------
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //
    //blk
    //--------------------------------------
    pub fn resize_hud(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.hud_config.width = width;
        self.hud_config.height = height;
        self.hud_surface.configure(&self.device, &self.hud_config);
    }
}
