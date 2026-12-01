// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{
    texture_view, Draw, DynamicTextureType, ResourceLoader, TextureDraw, WorldRenderSystem,
};
use glam::UVec2;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Weak,
};
use tokio::{sync::watch, task::JoinHandle};

use fyrox_ui::texture::{TextureResource, TextureResourceExtension};

type PreparedTexture = Result<Arc<TextureDraw>, String>;
pub(super) struct DynamicTextureInstance {
    pub(super) state: watch::Receiver<Option<PreparedTexture>>,
    task: JoinHandle<()>,
    pub(super) owned: AtomicBool,
}
impl Drop for DynamicTextureInstance {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The actor owns production. Widgets may retain the native image handle independently of that lifetime.
pub struct DynamicTexture {
    image: TextureResource,
    instance: Weak<DynamicTextureInstance>,
    dirty: Option<Arc<AtomicBool>>,
}
impl DynamicTexture {
    pub(in crate::engine::world) fn headless(size: UVec2) -> Self {
        Self {
            image: TextureResource::new_render_target(size.x, size.y),
            instance: Weak::new(),
            dirty: None,
        }
    }
    pub fn image(&self) -> TextureResource {
        self.image.clone()
    }
    fn validate_headless_extent(&self) -> Result<(), String> {
        match self.image.data_ref().kind() {
            fyrox_ui::texture::TextureKind::Rectangle { width, height }
                if width == 0 || height == 0 =>
            {
                Err(format!(
                    "Invalid texture size {}",
                    UVec2::new(width, height)
                ))
            }
            _ => Ok(()),
        }
    }
    #[allow(dead_code)] // Actors may poll while the world keeps simulating.
    pub fn try_ready(&self) -> Option<Result<(), String>> {
        if self.dirty.is_none() {
            return Some(self.validate_headless_extent());
        }
        let Some(instance) = self.instance.upgrade() else {
            return Some(Err("World was dropped".into()));
        };
        let state = instance.state.borrow();
        state
            .as_ref()
            .map(|result| result.as_ref().map(|_| ()).map_err(Clone::clone))
    }
    #[allow(dead_code)] // Loading callers can wait independently of simulation and rendering.
    pub async fn ready(&self) -> Result<(), String> {
        if self.dirty.is_none() {
            return self.validate_headless_extent();
        }
        let mut state = self
            .instance
            .upgrade()
            .ok_or("World was dropped")?
            .state
            .clone();
        let ready = state
            .wait_for(Option::is_some)
            .await
            .map_err(|_| "Texture preparation ended")?;
        ready
            .as_ref()
            .unwrap()
            .as_ref()
            .map(|_| ())
            .map_err(Clone::clone)
    }
}
impl Drop for DynamicTexture {
    fn drop(&mut self) {
        if let Some(instance) = self.instance.upgrade() {
            instance.owned.store(false, Ordering::Release);
            instance.task.abort();
            if let Some(dirty) = &self.dirty {
                dirty.store(true, Ordering::Release);
            }
        }
    }
}

impl WorldRenderSystem {
    pub fn create_dynamic_texture(
        &mut self,
        loader: &mut ResourceLoader,
        texture_type: DynamicTextureType,
        size: UVec2,
    ) -> DynamicTexture {
        let image = TextureResource::new_render_target(size.x, size.y);
        let producer_image = image.clone();
        let (pipeline_resource, inputs) = texture_type.request_pipeline_and_inputs(self, loader);
        let gpu = self.gpu.clone();
        let (sender, state) = watch::channel(None);
        let dirty = self.dirty.clone();
        let task = self.runtime.spawn(async move {
            let result = async {
                let prepare_target = tokio::task::spawn_blocking(move || {
                    let limit = gpu.device.limits().max_texture_dimension_2d;
                    if size.min_element() == 0 || size.max_element() > limit {
                        return Err(format!("Invalid texture size {size}"));
                    }

                    let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
                    let groups = inputs.bind(&gpu);
                    let view = texture_view(&gpu, size, "dynamic image");
                    Ok((groups, view, scope.pop()))
                });

                let (groups, view, validation) =
                    prepare_target.await.map_err(|e| e.to_string())??;
                if let Some(error) = validation.await {
                    return Err(error.to_string());
                }

                let pipeline = pipeline_resource.await.map_err(|e| format!("{e:?}"))?;
                let draw = Draw {
                    pipeline: pipeline.data_ref().value().clone(),
                    groups,
                };
                Ok(Arc::new(TextureDraw {
                    draw,
                    _pipeline: pipeline,
                    image: producer_image,
                    view,
                }))
            }
            .await;
            if let Err(err) = &result {
                log::error!("Dynamic texture preparation failed: {err}");
            }
            let prepared = result.is_ok();
            sender.send_replace(Some(result));
            if prepared {
                dirty.store(true, Ordering::Release);
            }
        });
        let instance = Arc::new(DynamicTextureInstance {
            state,
            task,
            owned: AtomicBool::new(true),
        });
        let handle = DynamicTexture {
            image,
            instance: Arc::downgrade(&instance),
            dirty: Some(self.dirty.clone()),
        };
        self.dynamic_textures.push(instance);
        handle
    }
}
