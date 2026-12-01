// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

//! Device-wide GPU state shared by all world HUDs.
use super::{GpuContext, ImageSource, Vertex};
use crate::engine::shared_systems::resources::ResourceRead;
use fyrox_core::parking_lot::Mutex;
use fyrox_resource::untyped::ResourceHeader;
use fyrox_ui::texture::{TextureKind, TexturePixelKind, TextureResource};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
    task::Poll,
};

pub(crate) struct HudPipeline {
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) mask_pipeline: wgpu::RenderPipeline,
    pub(super) clipped_pipeline: wgpu::RenderPipeline,
    pub(super) gradient_layout: wgpu::BindGroupLayout,
    fonts: HashMap<(u64, fyrox_ui::font::FontHeight, usize), FontPage>,
    layout: wgpu::BindGroupLayout,
    images: HashMap<u64, ImageBinding>,
    sampler: wgpu::Sampler,
    image_modes: [wgpu::Buffer; 3],
    pub(super) white: wgpu::BindGroup,
}

impl HudPipeline {
    pub fn new(gpu: &GpuContext) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/fyrox_hud.wgsl"));
        let attributes = wgpu::vertex_attr_array![0=>Float32x2, 1=>Float32x2, 2=>Float32x4,3=>Float32x4,4=>Float32x2,5=>Uint32x3];
        use wgpu::util::DeviceExt;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Fyrox texture"),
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
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let gradient_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Fyrox gradient stops"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Fyrox HUD"),
            bind_group_layouts: &[Some(&layout), Some(&layout), Some(&gradient_layout)],
            immediate_size: 0,
        });
        let image_modes = [0u32, 1, 2].map(|mode| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Sample image alpha or opaque world output"),
                contents: bytemuck::bytes_of(&mode),
                usage: wgpu::BufferUsages::UNIFORM,
            })
        });
        let make_pipeline = |depth_stencil, write_mask| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Fyrox HUD images"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &attributes,
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.output_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };

        let stencil = |compare, pass_op, write_mask| {
            let face = wgpu::StencilFaceState {
                compare,
                pass_op,
                ..Default::default()
            };
            Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Stencil8,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState {
                    front: face,
                    back: face,
                    read_mask: 0xff,
                    write_mask,
                },
                bias: Default::default(),
            })
        };
        let pipeline = make_pipeline(None, wgpu::ColorWrites::ALL);
        let mask_pipeline = make_pipeline(
            stencil(
                wgpu::CompareFunction::Always,
                wgpu::StencilOperation::Replace,
                0xff,
            ),
            wgpu::ColorWrites::empty(),
        );
        let clipped_pipeline = make_pipeline(
            stencil(
                wgpu::CompareFunction::Equal,
                wgpu::StencilOperation::Keep,
                0,
            ),
            wgpu::ColorWrites::ALL,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let white = Self::bind_view(
            gpu,
            &layout,
            &sampler,
            &image_modes[0],
            &gpu.create_texture_from_rgba(&[255; 4], 1, 1, "White UI brush"),
        );
        Self {
            pipeline,
            mask_pipeline,
            clipped_pipeline,
            gradient_layout,
            fonts: Default::default(),
            layout,
            image_modes,
            white,
            images: HashMap::new(),
            sampler,
        }
    }

    fn bind_view(
        gpu: &GpuContext,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        mode: &wgpu::Buffer,
        view: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Fyrox image"),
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
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: mode.as_entire_binding(),
                },
            ],
        })
    }
    pub(super) fn binding(
        &self,
        gpu: &GpuContext,
        view: &wgpu::TextureView,
        opaque: bool,
    ) -> wgpu::BindGroup {
        Self::bind_view(
            gpu,
            &self.layout,
            &self.sampler,
            &self.image_modes[usize::from(opaque)],
            view,
        )
    }
}

struct FontPage {
    owner: Weak<Mutex<ResourceHeader>>,
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
    glyph_count: usize,
}

struct ImageBinding {
    owner: Weak<Mutex<ResourceHeader>>,
    group: wgpu::BindGroup,
}

impl HudPipeline {
    pub(super) fn image(
        &mut self,
        gpu: &GpuContext,
        texture: &TextureResource,
    ) -> Poll<Option<ImageSource>> {
        let key = texture.key();
        if let Some(image) = self.images.get(&key) {
            return Poll::Ready(Some(ImageSource::Static(image.group.clone())));
        }
        let view = match texture.try_read(|data| {
            let TextureKind::Rectangle { width, height } = data.kind() else {
                return None;
            };
            if data.is_render_target() {
                return Some(None);
            }
            if data.pixel_kind() != TexturePixelKind::RGBA8 {
                return None;
            }
            Some(Some(gpu.create_texture_from_rgba(
                data.data(),
                width,
                height,
                "HUD PNG",
            )))
        }) {
            Poll::Ready(Ok(Some(Some(view)))) => view,
            Poll::Ready(Ok(Some(None))) => {
                return Poll::Ready(Some(ImageSource::Target(texture.clone())))
            }
            Poll::Ready(_) => return Poll::Ready(None),
            Poll::Pending => return Poll::Pending,
        };
        let group = self.binding(gpu, &view, false);
        self.images.insert(
            key,
            ImageBinding {
                group: group.clone(),
                owner: Arc::downgrade(&texture.clone().into_untyped().0),
            },
        );
        Poll::Ready(Some(ImageSource::Static(group)))
    }

    pub(super) fn font(
        &mut self,
        gpu: &GpuContext,
        font: &fyrox_ui::font::FontResource,
        height: fyrox_ui::font::FontHeight,
        page_index: usize,
    ) -> Poll<Option<ImageSource>> {
        let key = (font.key(), height, page_index);
        match font.try_read(|data| {
            let atlas = data.atlases.get(&height)?;
            let page = atlas.pages.get(page_index)?;
            let entry = self.fonts.entry(key).or_insert_with(|| {
                let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Fyrox glyph atlas"),
                    size: wgpu::Extent3d {
                        width: data.page_size as u32,
                        height: data.page_size as u32,
                        depth_or_array_layers: 1,
                    },
                    dimension: wgpu::TextureDimension::D2,
                    mip_level_count: 1,
                    sample_count: 1,
                    format: wgpu::TextureFormat::R8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                let group = Self::bind_view(
                    gpu,
                    &self.layout,
                    &self.sampler,
                    &self.image_modes[2],
                    &texture.create_view(&Default::default()),
                );
                FontPage {
                    owner: Arc::downgrade(&font.clone().into_untyped().0),
                    texture,
                    group,
                    glyph_count: usize::MAX,
                }
            });
            if entry.glyph_count != atlas.glyphs.len() {
                gpu.queue.write_texture(
                    entry.texture.as_image_copy(),
                    &page.pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(data.page_size as u32),
                        rows_per_image: None,
                    },
                    entry.texture.size(),
                );
                entry.glyph_count = atlas.glyphs.len();
            }
            Some(ImageSource::Static(entry.group.clone()))
        }) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(result) => Poll::Ready(result.ok().flatten()),
        }
    }

    pub(crate) fn release_unused(&mut self) {
        self.fonts.retain(|_, page| page.owner.strong_count() != 0);
        self.images
            .retain(|_, binding| binding.owner.strong_count() != 0);
    }
}
