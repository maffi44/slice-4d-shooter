// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



pub mod shared_systems;
pub mod world;
pub mod transform;
pub mod main_loop;
mod loader;

pub use loader::{create_runtime, load, EngineDeviceRequest, EngineLoader, GraphicsRequest, LoadedEngine};

use std::sync::Arc;

use glam::UVec2;
use winit::{dpi::PhysicalSize, window::Window};

use self::{
    shared_systems::{resources::ResourceSystem, EngineSharedSystems},
    world::{
        world_descriptor::WorldDescriptor,
        OuterWorldMessage,
        World,
        WorldConfig, WorldAudioOutput, WorldCreateError,
        WorldRenderConfig,
    },
};


const MIN_OUTPUT_SCALE: f32 = 0.1;
const MAX_OUTPUT_SCALE: f32 = 1.0;


/// Last grab confirmed by the window system. A failed request can be retried.
#[derive(Default)]
struct WindowCursorGrab {
    applied: Option<bool>,
}

impl WindowCursorGrab {
    fn sync(&mut self, input: &world::input::WorldInput, focused: bool, apply: impl FnOnce(bool) -> bool) {
        let cursor_enabled = input.pending_cursor_mode().unwrap_or_else(|| input.cursor_enabled());
        let grab = focused && !cursor_enabled;
        if self.applied != Some(grab) {
            self.applied = apply(grab).then_some(grab);
        }
    }
}


/// The engine: the shared systems and the root world.
///
/// The engine knows only the root world. Nested worlds are owned and simulated by actors.
///
/// Created only after EngineLoader has finished. The caller owns event delivery and tick scheduling.
pub struct Engine
{
    // Drop worlds and shared systems (including the render thread) before the window.
    root_world: Option<World>,
    resource_system: Arc<ResourceSystem>,
    pub shared: EngineSharedSystems,
    window: Option<Arc<Window>>,
    window_size: PhysicalSize<u32>,
    cursor_grab: WindowCursorGrab,
    window_ime_allowed: bool,
    quit_requested: bool,
}


impl Engine
{
    /// Consumes a completed load. Only per-instance world activation remains on this thread.
    pub fn new(loaded: LoadedEngine, window: Option<Arc<Window>>) -> Result<Engine, WorldCreateError>
    {
        let mut engine = Engine {
            root_world: None,
            resource_system: loaded.resource_system,
            shared: loaded.shared,
            window_size: window.as_ref().map_or_else(Default::default, |w| w.inner_size()),
            cursor_grab: WindowCursorGrab::default(),
            window_ime_allowed: false,
            window,
            quit_requested: false,
        };
        engine.set_root_world(loaded.descriptor)?;
        // Loading time must not become the first simulation delta.
        engine.shared.time.init();
        log::info!("engine: ready");
        Ok(engine)
    }


    pub fn window(&self) -> Option<&Arc<Window>> {
        self.window.as_ref()
    }

    /// Manual maintenance for a future long-running engine if registry growth becomes measurable.
    /// Returns the number of path mappings removed for resources already evicted by Fyrox.
    #[allow(dead_code)] // Reserved for explicit maintenance if needed.
    pub fn prune_resource_registry(&self) -> usize
    {
        self.resource_system.prune_registry()
    }


    /// Runs a complete tick and reports a failed mandatory root transition to the runner.
    pub fn tick(&mut self) -> Result<(), String>
    {
        self.shared.pre_simulate();
        self.resource_system.update(self.shared.time.prev_frame_duration());

        if let Some(root_world) = &mut self.root_world
        {
            let raw = self.shared.input.raw_events();
            let input = root_world.input_mut();
            input.update_actions_from(raw);
            input.feed_ui(raw, world::input::UiInput::All);
            root_world.simulate(&mut self.shared);
        }

        let result = self.process_root_messages();
        if self.root_world.as_ref().is_some_and(|world| world.input().pending_cursor_mode().is_some()) {
            self.sync_window_cursor(None);
        }
        if let Some(window) = &self.window {
            let requested = self.shared.input.window_ime_requested
                || self.root_world.as_ref().is_some_and(World::has_keyboard_focus);
            if requested != self.window_ime_allowed {
                window.set_ime_allowed(requested);
                self.window_ime_allowed = requested;
            }
        }
        self.shared.post_simulate();
        result
    }

    fn process_root_messages(&mut self) -> Result<(), String>
    {
        // A successful transition replaces the root and its mailbox. Fetch each request from the current root.
        while let Some(message) = self.root_world.as_mut().and_then(|world| world.pop_outer_world_message())
        {
            self.handle_outer_world_message(message)?;
        }
        Ok(())
    }


    pub fn quit_requested(&self) -> bool
    {
        self.quit_requested
    }

    /// Save the final snapshot and wait for earlier writes on the executable's main thread.
    pub fn save_settings_on_shutdown(&self)
    {
        self.shared.global_settings.save();
        self.shared.runtime.block_on(self.shared.global_settings.flush());
    }


    pub fn window_event(&mut self, event: &winit::event::WindowEvent) {
        if let winit::event::WindowEvent::Focused(focused) = event {
            self.sync_window_cursor(Some(*focused));
        }
        self.shared.input.window_event(event, self.window_size);
    }

    fn sync_window_cursor(&mut self, focus_event: Option<bool>) {
        use winit::window::CursorGrabMode;
        let (Some(window), Some(root)) = (&self.window, &self.root_world) else { return; };
        let focused = focus_event.unwrap_or_else(|| window.has_focus());
        self.cursor_grab.sync(root.input(), focused, |grab| {
            let result = if grab {
                window.set_cursor_grab(CursorGrabMode::Confined)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Locked))
            } else {
                window.set_cursor_grab(CursorGrabMode::None)
            };
            window.set_cursor_visible(!grab || result.is_err());
            match result {
                Ok(()) => true,
                Err(error) => {
                    log::warn!("Could not set cursor grab to {grab}: {error}");
                    false
                }
            }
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
    fn set_root_world(&mut self, descriptor: Arc<WorldDescriptor>) -> Result<(), WorldCreateError>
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

        let config = WorldConfig {
            graphics: render_config,
            audio: self.shared.audio.as_ref().map(|_| WorldAudioOutput::Direct),
        };
        self.replace_root(descriptor, config)
    }

    fn replace_root(&mut self, descriptor: Arc<WorldDescriptor>, config: WorldConfig) -> Result<(), WorldCreateError> {
        let new_world = descriptor.construct_world(
            config,
            &mut self.shared,
        )?;

        if let Some(render) = &self.shared.render
        {
            render.present_world(new_world.output_texture_id());
        }

        // the old world (if any) is dropped here: its actors, nested worlds and render slot
        let _old_world = self.root_world.replace(new_world);
        self.shared.input.window_ime_requested = false;
        self.sync_window_cursor(None);

        log::info!("engine: root world is '{}'", descriptor.name);
        Ok(())
    }


    fn handle_outer_world_message(&mut self, message: OuterWorldMessage) -> Result<(), String>
    {
        match message
        {
            OuterWorldMessage::QuitApplication =>
            {
                self.quit_requested = true;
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
                let volume = &mut self.shared.global_settings.user.master_volume;
                *volume = (*volume + delta).clamp(0.0, 1.0);
                if let Some(audio) = &self.shared.audio { audio.set_master_volume(*volume); }
            }
            OuterWorldMessage::SaveUserSettings => self.shared.global_settings.save(),
            OuterWorldMessage::OpenLink(url) => {
                if self.window().is_some() {
                    if let Err(error) = opener::open_browser(url) {
                        log::warn!("Could not open browser: {error}");
                    }
                }
            }
            OuterWorldMessage::ReplaceRootWorld(descriptor) =>
            {
                self.set_root_world(descriptor)
                    .map_err(|error| format!("Cannot replace root world: {error}"))?;
            }
            // A finished root world keeps running
            // (issues/programming/root-world-finished/).
            OuterWorldMessage::WorldFinished => {}
            OuterWorldMessage::Specific(_) => {}
        }
        Ok(())
    }



}


#[cfg(test)]
pub(crate) mod tests
{
    use super::*;

    pub(super) fn loaded_headless_map() -> LoadedEngine
    {
        use shared_systems::resources::{Retention, WorldResource};

        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let resource_system = ResourceSystem::new(runtime.handle().clone(), None);
        let mut resources = resource_system.loader();
        let map = resources.load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
        let descriptor = runtime.block_on(map).unwrap().data_ref().0.as_ref().unwrap().clone();
        let shared = EngineSharedSystems::new(None, runtime, Default::default(), resources);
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
        let mut engine = Engine::new(loaded, None).unwrap();

        let file = std::env::temp_dir().join(format!("{}.json", fyrox_core::uuid::Uuid::new_v4()));
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets/maps/capture_the_flag_map.json");
        std::fs::copy(fixture, &file).unwrap();
        let game_key = file.to_str().unwrap();
        let game = engine.shared.resources.load::<WorldResource>(game_key, Retention::WhileUsed);
        let game = engine.shared.runtime.block_on(game).unwrap();
        let game_uuid = game.resource_uuid();
        engine.set_root_world(game.data_ref().0.as_ref().unwrap().clone()).unwrap();

        // Re-enter the initial map after evicting it. Both CLI and marked spellings select
        // the same source, even when a developer has a local override in the working directory.
        engine.resource_system.update(61.0);
        let menu_key = crate::embedded_asset!("maps/capture_the_flag_map.json");
        let menu = engine.shared.resources.load::<WorldResource>(menu_key, Retention::Session);
        let menu = engine.shared.runtime.block_on(menu).unwrap().data_ref().0.as_ref().unwrap().clone();
        assert!(!Arc::ptr_eq(&initial, &menu));
        assert_eq!(initial.name, menu.name);
        engine.set_root_world(menu.clone()).unwrap();

        // A session pin survives the same round trip with all caller handles released.
        engine.set_root_world(game.data_ref().0.as_ref().unwrap().clone()).unwrap();
        drop(game);
        std::fs::remove_file(&file).unwrap();
        engine.resource_system.update(61.0);
        assert!(engine.prune_resource_registry() > 0);
        assert_eq!(engine.prune_resource_registry(), 0);
        let returning = engine.shared.resources.load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
        let descriptor = returning.data_ref().0.as_ref().unwrap().clone();
        assert!(Arc::ptr_eq(&menu, &descriptor));
        engine.set_root_world(descriptor).unwrap();
        let expired = engine.shared.resources.load::<WorldResource>(game_key, Retention::WhileUsed);
        assert_ne!(expired.resource_uuid(), game_uuid);
        assert!(engine.shared.runtime.block_on(expired).is_err());
    }

    #[test]
    fn unsupported_config_preserves_root_and_descriptor_for_retry() {
        let loaded = loaded_headless_map();
        let descriptor = loaded.descriptor.clone();
        let mut engine = Engine::new(loaded, None).unwrap();
        let other_cache = headless_loader(&engine.shared.runtime);
        let own_cache = std::mem::replace(&mut engine.shared.resources, other_cache);
        assert!(matches!(
            descriptor.construct_world(WorldConfig { graphics: None, audio: None }, &mut engine.shared),
            Err(WorldCreateError::DifferentHost(map)) if map == descriptor.level_key
        ));
        engine.shared.resources = own_cache;
        let view = WorldRenderConfig { resolution: UVec2::ONE, scale: 1., render_rate: 1, with_upscale: None };
        engine.shared.input.keyboard_event(winit::keyboard::KeyCode::Escape, winit::event::ElementState::Pressed, false);
        engine.root_world.as_mut().unwrap().input_mut().update_actions_from(engine.shared.input.raw_events());
        engine.root_world.as_mut().unwrap().simulate(&mut engine.shared);
        for (config, expected) in [
            (WorldConfig { graphics: Some(view), audio: None }, WorldCreateError::GraphicsUnavailable(descriptor.level_key.clone())),
            (WorldConfig { graphics: None, audio: Some(WorldAudioOutput::Direct) }, WorldCreateError::AudioUnavailable(descriptor.level_key.clone())),
            (WorldConfig { graphics: None, audio: Some(WorldAudioOutput::Spatial) }, WorldCreateError::SpatialAudioNotImplemented),
        ] {
            assert_eq!(engine.replace_root(descriptor.clone(), config), Err(expected));
        }
        let root = engine.root_world.as_mut().unwrap();
        assert!(root.take_outer_world_messages().any(|message| matches!(message, OuterWorldMessage::QuitApplication)));
        assert!(root.graphics.is_none());
        engine.shared.input.reset_input();
        engine.set_root_world(descriptor).unwrap();
        for code in [winit::keyboard::KeyCode::KeyT, winit::keyboard::KeyCode::KeyH] {
            engine.shared.input.keyboard_event(code, winit::event::ElementState::Pressed, false);
            engine.root_world.as_mut().unwrap().input_mut().update_actions_from(engine.shared.input.raw_events());
            let root = engine.root_world.as_mut().unwrap();
            root.simulate(&mut engine.shared);
            assert!(!root.take_outer_world_messages().any(|m| matches!(m, OuterWorldMessage::OpenLink(_))));
            engine.shared.input.reset_input();
        }
    }

    #[test]
    fn ctf_captures_only_for_a_press_in_the_current_window_focus_interval() {
        use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
        let mut engine = Engine::new(loaded_headless_map(), None).unwrap();
        let click = || WindowEvent::MouseInput {
            device_id: DeviceId::dummy(), state: ElementState::Pressed, button: MouseButton::Left,
        };
        engine.root_world.as_mut().unwrap().input_mut().set_cursor_enabled(true);
        engine.window_event(&click());
        engine.window_event(&WindowEvent::Focused(false));
        engine.tick().unwrap();
        let root = engine.root_world.as_ref().unwrap();
        assert!(root.input().cursor_enabled());
        assert_eq!(root.input().pending_cursor_mode(), None);

        engine.window_event(&WindowEvent::Focused(true));
        engine.window_event(&click());
        engine.window_event(&WindowEvent::Focused(false));
        engine.window_event(&WindowEvent::Focused(true));
        engine.tick().unwrap();
        assert_eq!(engine.root_world.as_ref().unwrap().input().pending_cursor_mode(), None);

        engine.window_event(&click());
        engine.window_event(&WindowEvent::Focused(false));
        engine.window_event(&WindowEvent::Focused(true));
        engine.window_event(&click());
        engine.tick().unwrap();
        let root = engine.root_world.as_ref().unwrap();
        assert!(root.input().cursor_enabled());
        assert_eq!(root.input().pending_cursor_mode(), Some(false));
        engine.tick().unwrap();
        assert!(!engine.root_world.as_ref().unwrap().input().cursor_enabled());
    }

    #[test]
    fn window_grab_follows_the_root_across_focus_changes_and_replacement() {
        let loaded = loaded_headless_map();
        let descriptor = loaded.descriptor.clone();
        let mut engine = Engine::new(loaded, None).unwrap();
        let mut cursor = WindowCursorGrab::default();
        let mut calls = Vec::new();
        let mut sync = |engine: &Engine, focused, success| {
            cursor.sync(engine.root_world.as_ref().unwrap().input(), focused, |grab| {
                calls.push(grab);
                success
            });
        };
        sync(&engine, false, true); // CTF opens in the background.
        sync(&engine, true, false); // The first native grab fails.
        sync(&engine, true, true);  // A renewed request succeeds.
        sync(&engine, true, true);  // No redundant system call.
        sync(&engine, false, true);
        sync(&engine, true, true);

        // A free pointer is already requested before the next input step.
        engine.root_world.as_mut().unwrap().input_mut().set_cursor_enabled(true);
        sync(&engine, true, true);
        engine.tick().unwrap();
        sync(&engine, false, true);
        sync(&engine, true, true);
        engine.set_root_world(descriptor).unwrap();
        sync(&engine, true, true);
        assert_eq!(calls, [false, true, true, false, true, false, true]);
    }

    #[test]
    fn ctf_actor_delivers_settings_and_quit_from_window_input() {
        use winit::{event::ElementState::*, keyboard::KeyCode::*};
        let mut engine = Engine::new(loaded_headless_map(), None).unwrap();
        use shared_systems::global_settings::{GlobalSettings,UserSettings};
        let file = std::env::temp_dir().join(format!("{}.json", fyrox_core::uuid::Uuid::new_v4()));
        {
            let _runtime = engine.shared.runtime.enter();
            engine.shared.global_settings = GlobalSettings::with_user_settings_file(file.clone());
        }
        let initial_shadows = engine.shared.global_settings.user.shadows_enabled;
        engine.shared.global_settings.user.screen_resolution_scale = 1.0;
        engine.shared.global_settings.user.mouse_sensitivity = 0.5;
        engine.shared.global_settings.user.master_volume = 0.5;
        for (key, state, repeat) in [
            (KeyI, Pressed, false), (KeyI, Pressed, true), (KeyI, Released, false),
            (KeyI, Pressed, false), (KeyI, Released, false),
            (KeyP, Pressed, false), (KeyP, Released, false),
            (KeyK, Pressed, false), (KeyK, Released, false),
            (KeyN, Pressed, false), (KeyN, Released, false),
            (Enter, Pressed, false),
        ] {
            engine.shared.input.keyboard_event(key, state, repeat);
        }
        engine.tick().unwrap();
        let user = &engine.shared.global_settings.user;
        assert!((user.screen_resolution_scale - 0.90).abs() < 0.00001);
        assert_ne!(user.shadows_enabled, initial_shadows);
        assert!((user.mouse_sensitivity - (0.5 + 0.4 / 60.0)).abs() < 0.00001);
        assert!((user.master_volume - (0.5 - 0.9 / 60.0)).abs() < 0.00001);
        assert!(!engine.quit_requested());
        engine.shared.input.keyboard_event(KeyM, Pressed, false);
        engine.tick().unwrap();
        let pressed_volume = engine.shared.global_settings.user.master_volume;
        std::thread::sleep(std::time::Duration::from_millis(12));
        engine.tick().unwrap();
        let held_volume = engine.shared.global_settings.user.master_volume;
        assert!(held_volume > pressed_volume);
        engine.window_event(&winit::event::WindowEvent::Focused(false));
        engine.tick().unwrap();
        assert_eq!(engine.shared.global_settings.user.master_volume,held_volume);
        engine.shared.runtime.block_on(engine.shared.global_settings.flush());
        let saved: UserSettings = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved.master_volume,held_volume);
        assert_eq!(saved.screen_resolution_scale,engine.shared.global_settings.user.screen_resolution_scale);
        std::fs::remove_file(file).unwrap();
        engine.shared.input.keyboard_event(Escape, Pressed, false);
        engine.shared.input.keyboard_event(Escape, Released, false);
        engine.tick().unwrap();
        assert!(engine.quit_requested());
        assert_ne!(engine.shared.global_settings.user.shadows_enabled, initial_shadows);
    }

    #[test]
    fn root_world_finished_keeps_running_and_quit_application_exits()
    {
        let mut engine = Engine::new(loaded_headless_map(), None).unwrap();

        engine.handle_outer_world_message(OuterWorldMessage::WorldFinished).unwrap();
        assert!(!engine.quit_requested());
        assert!(engine.root_world.is_some());

        engine.handle_outer_world_message(OuterWorldMessage::QuitApplication).unwrap();
        assert!(engine.quit_requested());
    }
}
