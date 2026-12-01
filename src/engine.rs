// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



pub mod shared_systems;
pub mod world;
pub mod transform;
pub mod main_loop;
mod loader;

pub use loader::{load, EngineLoader, LoadedEngine};

use std::sync::Arc;

use glam::UVec2;
use winit::{dpi::PhysicalSize, window::Window};

use self::{
    shared_systems::{resources::ResourceSystem, EngineSharedSystems},
    world::{
        world_descriptor::WorldDescriptor,
        OuterWorldMessage,
        World,
        WorldConfig,
        WorldRenderConfig,
    },
};


const MIN_OUTPUT_SCALE: f32 = 0.1;
const MAX_OUTPUT_SCALE: f32 = 1.0;


/// The engine: the shared systems and the root world.
///
/// The engine knows only the root world. Nested worlds are owned and simulated by actors.
///
/// Created only after EngineLoader has finished. MainLoop owns event delivery and tick scheduling.
pub struct Engine
{
    // Drop worlds and shared systems (including the render thread) before the window.
    root_world: Option<World>,
    resource_system: Arc<ResourceSystem>,
    pub shared: EngineSharedSystems,
    window: Option<Arc<Window>>,
    window_size: PhysicalSize<u32>,
    quit_requested: bool,
}


impl Engine
{
    /// Consumes a completed load. Only per-instance world activation remains on this thread.
    pub fn new(loaded: LoadedEngine, window: Option<Arc<Window>>) -> Engine
    {
        let mut engine = Engine {
            root_world: None,
            resource_system: loaded.resource_system,
            shared: loaded.shared,
            window_size: window.as_ref().map_or_else(Default::default, |w| w.inner_size()),
            window,
            quit_requested: false,
        };
        engine.set_root_world(loaded.descriptor);
        // Loading time must not become the first simulation delta.
        engine.shared.time.init();
        log::info!("engine: ready");
        engine
    }


    pub fn window(&self) -> Option<&Arc<Window>>
    {
        self.window.as_ref()
    }


    /// Manual maintenance for a future long-running engine if registry growth becomes measurable.
    /// Returns the number of path mappings removed for resources already evicted by Fyrox.
    #[allow(dead_code)] // Reserved for explicit maintenance if needed.
    pub fn prune_resource_registry(&self) -> usize
    {
        self.resource_system.prune_registry()
    }


    /// One engine tick.
    pub fn tick(&mut self)
    {
        self.shared.pre_simulate();
        self.resource_system.update(self.shared.time.prev_frame_duration());

        if let Some(root_world) = &mut self.root_world
        {
            root_world.simulate(&mut self.shared);
        }

        // One message at a time: handling one needs `&mut self` (e.g. replacing the root world),
        // so the world can't stay borrowed by an iterator. Oldest first; nothing is reallocated.
        while let Some(message) = self.root_world.as_mut().and_then(|world| world.pop_outer_world_message())
        {
            self.handle_outer_world_message(message);
        }

        self.shared.post_simulate();
    }


    pub fn quit_requested(&self) -> bool
    {
        self.quit_requested
    }


    pub fn window_event(&mut self, event: &winit::event::WindowEvent) {
        self.shared.input.window_event(event, || {
            self.root_world
                .as_mut()
                .is_some_and(|world| world.ui.window_event(event, self.window_size))
        });
    }

    pub fn on_window_resized(&mut self, size: PhysicalSize<u32>)
    {
        self.window_size = size;
        if size.width > 0 && size.height > 0
        {
            if let Some(root_world) = &self.root_world
            {
                root_world.set_output_resolution(UVec2::new(size.width, size.height));
            }
        }
    }


    /// Replaces the root world (also used for the initial world). Activates actors and world resources.
    fn set_root_world(&mut self, descriptor: Arc<WorldDescriptor>)
    {
        let render_config = self.window.as_ref().map(|window| {
            let size = window.inner_size();

            WorldRenderConfig {
                resolution: UVec2::new(size.width.max(1), size.height.max(1)),
                scale: self.shared.global_settings.user.screen_resolution_scale
                    .clamp(MIN_OUTPUT_SCALE, MAX_OUTPUT_SCALE),
                render_rate: 1,
                with_upscale: None,
            }
        });

        let new_world = descriptor.give_me_world(
            WorldConfig { render: render_config },
            &mut self.shared,
        );

        if let Some(render) = &self.shared.render
        {
            render.present_world(new_world.output_texture_id());
        }

        // the old world (if any) is dropped here: its actors, nested worlds and render slot
        let _old_world = self.root_world.replace(new_world);

        log::info!("engine: root world is '{}'", descriptor.name);
    }


    fn handle_outer_world_message(&mut self, message: OuterWorldMessage)
    {
        match message
        {
            OuterWorldMessage::QuitApplication =>
            {
                self.quit_requested = true;
            }
            OuterWorldMessage::CaptureCursor => {
                if let Some(window) = self.window() {
                    use winit::window::CursorGrabMode;
                    match window.set_cursor_grab(CursorGrabMode::Confined)
                        .or_else(|_| window.set_cursor_grab(CursorGrabMode::Locked))
                    {
                        Ok(()) => window.set_cursor_visible(false),
                        Err(error) => log::warn!("Could not capture cursor: {error}"),
                    }
                }
            }
            OuterWorldMessage::AdjustOutputScale(delta) => {
                let settings = &mut self.shared.global_settings;
                let world = self.root_world.as_ref();
                let current = world.and_then(World::output_scale).unwrap_or(settings.user.screen_resolution_scale);
                let scale = (current + delta).clamp(MIN_OUTPUT_SCALE, MAX_OUTPUT_SCALE);
                settings.user.screen_resolution_scale = scale;
                if let Some(world) = world { world.set_output_scale(scale); }
            }
            OuterWorldMessage::ToggleShadows => {
                let enabled = &mut self.shared.global_settings.user.shadows_enabled;
                *enabled = !*enabled;
            }
            OuterWorldMessage::AdjustMouseSensitivity(delta) => {
                let sensitivity = &mut self.shared.global_settings.user.mouse_sensitivity;
                *sensitivity = (*sensitivity + delta).max(0.0);
            }
            OuterWorldMessage::AdjustMasterVolume(delta) => {
                let audio = &mut self.shared.audio;
                audio.master_volume = (audio.master_volume + delta).clamp(0.0, 1.0);
                self.shared.global_settings.user.master_volume = audio.master_volume;
            }
            OuterWorldMessage::SaveUserSettings => self.shared.global_settings.save(),
            OuterWorldMessage::OpenLink(url) => {
                if let Some(window) = self.window() {
                    match opener::open_browser(url) {
                        Ok(()) => {
                            window.set_cursor_visible(true);
                            let _ = window.set_cursor_grab(winit::window::CursorGrabMode::None);
                        }
                        Err(error) => log::warn!("Could not open browser: {error}"),
                    }
                }
            }
            OuterWorldMessage::ReplaceRootWorld(descriptor) =>
            {
                self.set_root_world(descriptor);
            }
            // Only `QuitApplication` exits; a finished root world keeps running
            // (issues/programming/root-world-finished/).
            OuterWorldMessage::WorldFinished => {}
            OuterWorldMessage::Specific(_) => {}
        }
    }



}


#[cfg(test)]
pub(crate) mod tests
{
    use super::*;

    fn loaded_headless_map() -> LoadedEngine
    {
        use shared_systems::resources::{Retention, WorldResource};

        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let resource_system = ResourceSystem::new(runtime.handle().clone(), None);
        let mut resources = resource_system.loader();
        let map = resources.load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
        let descriptor = runtime.block_on(map).unwrap().data_ref().0.as_ref().unwrap().clone();
        let shared = EngineSharedSystems::new(true, runtime, Default::default(), resources);
        LoadedEngine { resource_system, shared, descriptor }
    }

    pub(crate) fn headless_map() -> (EngineSharedSystems, Arc<WorldDescriptor>)
    {
        let loaded = loaded_headless_map();
        (loaded.shared, loaded.descriptor)
    }

    pub(crate) fn headless_loader(runtime: &tokio::runtime::Runtime) -> shared_systems::resources::ResourceLoader<'static>
    {
        ResourceSystem::new(runtime.handle().clone(), None).loader()
    }

    #[test]
    fn returning_to_a_world_respects_source_and_retention_after_expiry()
    {
        use shared_systems::resources::{Retention, WorldResource};

        let loaded = loaded_headless_map();
        let initial = loaded.descriptor.clone();
        let mut engine = Engine::new(loaded, None);

        let file = std::env::temp_dir().join(format!("{}.json", fyrox_core::uuid::Uuid::new_v4()));
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets/maps/capture_the_flag_map.json");
        std::fs::copy(fixture, &file).unwrap();
        let game_key = file.to_str().unwrap();
        let game = engine.shared.resources.load::<WorldResource>(game_key, Retention::WhileUsed);
        let game = engine.shared.runtime.block_on(game).unwrap();
        let game_uuid = game.resource_uuid();
        engine.set_root_world(game.data_ref().0.as_ref().unwrap().clone());

        // Re-enter the initial map after evicting it. Both CLI and marked spellings select
        // the same source, even when a developer has a local override in the working directory.
        engine.resource_system.update(61.0);
        let menu_key = crate::embedded_asset!("maps/capture_the_flag_map.json");
        let menu = engine.shared.resources.load::<WorldResource>(menu_key, Retention::Session);
        let menu = engine.shared.runtime.block_on(menu).unwrap().data_ref().0.as_ref().unwrap().clone();
        assert!(!Arc::ptr_eq(&initial, &menu));
        assert_eq!(initial.name, menu.name);
        engine.set_root_world(menu.clone());

        // A session pin survives the same round trip with all caller handles released.
        engine.set_root_world(game.data_ref().0.as_ref().unwrap().clone());
        drop(game);
        std::fs::remove_file(&file).unwrap();
        engine.resource_system.update(61.0);
        assert!(engine.prune_resource_registry() > 0);
        assert_eq!(engine.prune_resource_registry(), 0);
        let returning = engine.shared.resources.load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
        let descriptor = returning.data_ref().0.as_ref().unwrap().clone();
        assert!(Arc::ptr_eq(&menu, &descriptor));
        engine.set_root_world(descriptor);
        let expired = engine.shared.resources.load::<WorldResource>(game_key, Retention::WhileUsed);
        assert_ne!(expired.resource_uuid(), game_uuid);
        assert!(engine.shared.runtime.block_on(expired).is_err());
    }

    #[test]
    fn ctf_actor_delivers_settings_and_quit_from_window_input() {
        use winit::{event::ElementState::*, keyboard::KeyCode::*};
        let mut engine = Engine::new(loaded_headless_map(), None);
        let initial_shadows = engine.shared.global_settings.user.shadows_enabled;
        engine.shared.global_settings.user.screen_resolution_scale = 1.0;
        engine.shared.global_settings.user.mouse_sensitivity = 0.5;
        engine.shared.audio.master_volume = 0.5;
        for (key, state, repeat) in [
            (KeyI, Pressed, false), (KeyI, Pressed, true), (KeyI, Released, false),
            (KeyP, Pressed, false), (KeyP, Released, false),
            (KeyK, Pressed, false), (KeyK, Released, false),
            (KeyN, Pressed, false), (KeyN, Released, false),
            (Enter, Pressed, false),
        ] {
            engine.shared.input.keyboard_event(key, state, repeat);
        }
        engine.tick();
        let dt = engine.shared.time.prev_frame_duration();
        let user = &engine.shared.global_settings.user;
        assert_eq!(user.screen_resolution_scale, 0.95);
        assert_ne!(user.shadows_enabled, initial_shadows);
        assert!((user.mouse_sensitivity - (0.5 + 0.8 * dt)).abs() < 0.00001);
        assert!((user.master_volume - (0.5 - 1.8 * dt)).abs() < 0.00001);
        assert_eq!(user.master_volume, engine.shared.audio.master_volume);
        assert!(!engine.quit_requested());
        engine.shared.input.keyboard_event(Escape, Pressed, false);
        engine.shared.input.keyboard_event(Escape, Released, false);
        engine.tick();
        assert!(engine.quit_requested());
        assert_ne!(engine.shared.global_settings.user.shadows_enabled, initial_shadows);
    }

    #[test]
    fn root_world_finished_keeps_running_and_quit_application_exits()
    {
        let mut engine = Engine::new(loaded_headless_map(), None);

        engine.handle_outer_world_message(OuterWorldMessage::WorldFinished);
        assert!(!engine.quit_requested());
        assert!(engine.root_world.is_some());

        engine.handle_outer_world_message(OuterWorldMessage::QuitApplication);
        assert!(engine.quit_requested());
    }
}
