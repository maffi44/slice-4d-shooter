// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod buffers;
mod dynamic_texture;
mod dynamic_texture_type;
use buffers::WorldGpuBuffers;
use dynamic_texture::DynamicTextureInstance;
pub use dynamic_texture::DynamicTexture;
pub use dynamic_texture_type::{DynamicTextureType, ScannerPlane};

use super::{actors::Actors, world_descriptor::WorldDescriptor, WorldRenderConfig};
use crate::engine::shared_systems::{
    render::{
        passes::{texture_view, Draw, TextureDraw, WorldPlan},
        render_data::RenderData,
        render_scheduler::WorldRenderShared,
        uniform::Uniform,
        GpuContext, RenderQualityData, WorldTextureId,
    },
    resources::{
        graphics::{BuiltinPipelineType, CubemapTexture, RenderPipelineResource},
        ResourceLoader,
    },
    EngineSharedSystems,
};
use fyrox_resource::Resource;
use glam::UVec2;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tokio::runtime::Handle;
use winit::dpi::PhysicalSize;

pub struct WorldRenderSystem {
    shared: Arc<WorldRenderShared>,
    hud_packet:crate::engine::shared_systems::render::fyrox_hud::HudPacket,
    texture_id: WorldTextureId,
    gpu: GpuContext,
    runtime: Handle,
    buffers: WorldGpuBuffers,
    render_data: RenderData,
    stickiness_radius: f32,
    scene: Draw,
    level_key: String,
    _level: Resource<crate::engine::shared_systems::resources::graphics::LevelResource>,
    main: Resource<RenderPipelineResource>,
    _sky: Resource<CubemapTexture>,
    pending_scene: Option<Resource<RenderPipelineResource>>,
    upscale: bool,
    dynamic_textures: Vec<Arc<DynamicTextureInstance>>,
    dirty: Arc<AtomicBool>,
}

impl WorldRenderSystem {
    pub(in crate::engine) fn new(
        descriptor: &WorldDescriptor,
        config: WorldRenderConfig,
        shared: &mut EngineSharedSystems,
    ) -> Self {
        let gpu = shared.gpu.as_ref().expect("validated graphics host");
        let scheduler = shared.render.as_mut().expect("validated graphics host");
        let descriptor_gpu = descriptor.gpu.as_ref().expect("validated graphical descriptor");
        let render_data = RenderData::new(descriptor.static_render_data().clone());
        let buffers = WorldGpuBuffers::new(gpu, &render_data);
        let scene_groups = buffers.bind_scene(
            gpu,
            descriptor_gpu.sky.data_ref().value().as_ref().expect("prepared sky"),
            &descriptor.skybox.filter.sampler(&gpu.device),
        );
        let slot = Arc::new(WorldRenderShared::new(&config));
        let texture_id = scheduler.register_world(&slot);
        Self {
            texture_id,
            shared: slot,
            gpu: gpu.clone(),
            runtime: shared.runtime.handle().clone(),
            scene: Draw {
                pipeline: descriptor_gpu.main.data_ref().value().as_ref().expect("prepared scene").clone(),
                groups: scene_groups,
            },
            buffers,
            render_data,
            stickiness_radius: descriptor.all_shapes_stickiness_radius,
            level_key: descriptor.level_key.clone(),
            _level: descriptor.source.clone(),
            main: descriptor_gpu.main.clone(),
            _sky: descriptor_gpu.sky.clone(),
            pending_scene: None,
            upscale: config.with_upscale.unwrap_or(descriptor.with_upscale),
            hud_packet:Default::default(),
            dynamic_textures: Vec::new(),
            dirty: Arc::new(AtomicBool::new(true)),
        }
    }

    /// All scene variants consume the same level specialization and instance buffers.
    #[allow(dead_code)] // Runtime scene changes are available to gameplay.
    pub fn set_scene(
        &mut self,
        loader: &mut ResourceLoader,
        shader: BuiltinPipelineType,
    ) -> Result<(), &'static str> {
        if matches!(
            shader,
            BuiltinPipelineType::Scanner | BuiltinPipelineType::XwzMinimap
        ) {
            return Err("Expected a scene pipeline");
        }
        self.pending_scene = Some(RenderPipelineResource::request(
            loader,
            shader,
            Some(&self.level_key),
        ));
        Ok(())
    }

    pub fn update(&mut self, actors: &Actors, shared: &EngineSharedSystems) {
        let (resolution, _) = self.shared.output();

        let output_size = PhysicalSize::new(resolution.x.max(1), resolution.y.max(1));

        let render_quality_data = RenderQualityData {
            shadows_enabled: shared.global_settings.user.shadows_enabled,
        };

        let static_bounding_box = self.render_data.static_data.static_bounding_box.clone();

        self.render_data.update_dynamic_render_data(
            actors,
            &shared.time,
            output_size,
            &static_bounding_box,
            &render_quality_data,
            self.stickiness_radius,
        );

        self.buffers
            .write(&self.gpu.queue, &self.render_data.dynamic_data);

        if let Some(resource) = &self.pending_scene {
            use crate::engine::shared_systems::resources::ResourceRead;
            if let std::task::Poll::Ready(result) = resource.try_read(|asset| asset.value().clone())
            {
                match result {
                    Ok(Ok(pipeline)) => {
                        self.scene.pipeline = pipeline;
                        self.main = resource.clone();
                        self.dirty.store(true, Ordering::Release);
                    }
                    Ok(Err(_)) => log::error!("Replacing scene pipeline requires a GPU"),
                    Err(error) => log::error!("Replacing scene pipeline failed: {error:?}"),
                }
                self.pending_scene = None;
            }
        }

        if self.dirty.swap(false, Ordering::AcqRel) {
            self.dynamic_textures
                .retain(|entry| entry.owned.load(Ordering::Acquire));
            let textures = self
                .dynamic_textures
                .iter()
                .filter_map(|entry| entry.state.borrow().as_ref()?.as_ref().ok().cloned())
                .collect();
            shared.render.as_ref().unwrap().publish(
                self.texture_id,
                Arc::new(WorldPlan {
                    scene: self.scene.clone(),
                    upscale: self.upscale,
                    textures,
                }),
            );
        }
    }

    pub fn output_image(&self) -> fyrox_ui::texture::TextureResource {
        self.shared.output_image.clone()
    }

    pub(super) fn ui_size(&self) -> fyrox_core::algebra::Vector2<f32> {
        let (resolution, scale) = self.shared.output();
        let (size, _) = crate::engine::shared_systems::render::render_scheduler::target_sizes(
            resolution,
            scale,
            self.upscale,
            self.gpu.device.limits().max_texture_dimension_2d,
        );
        fyrox_core::algebra::Vector2::new(size.x as f32, size.y as f32)
    }

    pub(super) fn publish_hud(&mut self, ui: &mut fyrox_ui::UserInterface) {
        self.shared.hud.publish(ui,&mut self.hud_packet);
    }

    pub fn texture_id(&self) -> WorldTextureId {
        self.texture_id
    }

    pub fn output_info(&self) -> Option<crate::engine::shared_systems::render::WorldOutputInfo> {
        self.shared.submitted_output()
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_render_rate(&self, render_rate: u32) {
        self.shared.set_render_rate(render_rate);
    }

    pub fn set_output_resolution(&self, resolution: UVec2) {
        let (_, scale) = self.shared.output();
        self.shared.set_output(resolution, scale);
    }

    pub fn set_output_scale(&self, scale: f32) {
        let (resolution, _) = self.shared.output();
        self.shared.set_output(resolution, scale);
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_output_resolution_and_scale(&self, resolution: UVec2, scale: f32) {
        self.shared.set_output(resolution, scale);
    }

    pub fn output_scale(&self) -> f32 {
        self.shared.output().1
    }
}
