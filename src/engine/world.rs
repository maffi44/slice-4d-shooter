// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



pub mod static_object;
pub mod world_descriptor;
pub mod actors;
pub mod messenger;
pub mod time;
pub mod physics;
pub mod effects;
pub mod render;
pub mod ui;
use self::render::WorldRenderSystem;
use crate::engine::world::ui::UISystem;

use std::sync::Arc;

use glam::UVec2;

use crate::{
    actor::{Actor, ActorID, Message, MessageType},
    engine::{
        world::physics::PhysicsSystem,
        shared_systems::EngineSharedSystems,
    },
};

use self::{
    actors::Actors,
    messenger::{Messenger, OUTER_WORLD_SENDER_ID},
    time::WorldTimeSystem,
    world_descriptor::WorldDescriptor,
};


/// One isolated simulation: its actors, message bus, physics, time and render data.
///
/// The Engine owns the root world; nested worlds are owned by actors, which decide when to
/// simulate them (`simulate(shared)` inside their own `tick`). The Engine doesn't track worlds.
pub struct World
{
    actors: Actors,
    messenger: Messenger,
    physics: PhysicsSystem,
    time: WorldTimeSystem,
    render: Option<WorldRenderSystem>,
    pub(super) ui: UISystem,
}


pub struct WorldConfig
{
    /// `None`: the world is never rendered (also forced in headless mode).
    pub render: Option<WorldRenderConfig>,
}


#[derive(Clone, Copy, Debug)]
pub struct WorldRenderConfig
{
    /// Output texture resolution (any aspect ratio, independent of the window and the parent world).
    pub resolution: UVec2,
    /// Output texture scale factor (the texture is `resolution * scale` pixels).
    pub scale: f32,
    /// 0 = paused, 1 = every render frame, N = every Nth render frame.
    pub render_rate: u32,
    /// Override the level default for this view.
    pub with_upscale: Option<bool>,
}


/// The per-world part passed to actor callbacks (together with `&mut EngineSharedSystems`).
pub struct WorldContext<'a>
{
    pub messenger: &'a mut Messenger,
    pub render: Option<&'a mut WorldRenderSystem>,
    pub ui: &'a mut UISystem,
    pub physics: &'a PhysicsSystem,
    pub time: &'a WorldTimeSystem,
    /// The world's main (camera) actor.
    pub main_actor_id: ActorID,
}


impl WorldContext<'_> {
    /// The actor can always bind the image. Only rendered worlds schedule a producer.
    pub fn create_dynamic_texture(
        &mut self,
        resources: &mut crate::engine::shared_systems::resources::ResourceLoader,
        kind: render::DynamicTextureType,
        size: UVec2,
    ) -> render::DynamicTexture {
        match self.render.as_deref_mut() {
            Some(render) => render.create_dynamic_texture(resources, kind, size),
            None => render::DynamicTexture::headless(size),
        }
    }
}

/// Requests from a world to its owner: the Engine for the root world, the owner actor for a nested world.
/// The receiver decides what to do.
pub enum OuterWorldMessage
{
    /// Close the application. Root: the engine exits. Nested: the owner may forward it outward.
    QuitApplication,
    CaptureCursor,
    AdjustOutputScale(f32),
    ToggleShadows,
    AdjustMouseSensitivity(f32),
    AdjustMasterVolume(f32),
    SaveUserSettings,
    /// Open an actor-selected link in the graphical host.
    OpenLink(&'static str),
    /// Replace the root world with a prepared one. Root: the engine does it.
    /// Nested: the owner may forward it to its own world's outer mailbox.
    ReplaceRootWorld(Arc<WorldDescriptor>),
    /// This world has finished its job; the owner may drop it. Root: ignored, the world keeps running;
    /// only `QuitApplication` exits the application.
    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    WorldFinished,
    /// Game-specific messages for owner actors. The engine ignores them.
    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    Specific(SpecificOuterWorldMessage),
}


/// Hand-written, like `SpecificActorMessage`; extended as game mechanics need it.
pub enum SpecificOuterWorldMessage
{
    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    TutorialDemoFinished,
}


impl World
{
    /// Attach the prepared actors and register this instance with the shared systems.
    fn activate(
        descriptor: &WorldDescriptor,
        main_actor: crate::actor::ActorWrapper,
        actors: Vec<crate::actor::ActorWrapper>,
        config: WorldConfig,
        shared: &mut EngineSharedSystems,
    ) -> World
    {
        let physics = PhysicsSystem::new(descriptor);

        let render = match config.render
        {
            Some(render_config) => WorldRenderSystem::new(descriptor, render_config, shared),
            None => None,
        };

        let mut world = World {
            actors: Actors::new(),
            messenger: Messenger::new(),
            physics,
            time: WorldTimeSystem::new(),
            ui: UISystem::new(render.is_some()),
            render,
        };

        world.messenger.add_main_actor(main_actor, &mut world.actors, &world.physics, &world.time, &mut world.render, &mut world.ui, shared);
        world.messenger.add_actors(actors, &mut world.actors, &world.physics, &world.time, &mut world.render, &mut world.ui, shared);
        world.messenger.start_world(&mut world.actors, &world.physics, &world.time, &mut world.render, &mut world.ui, shared);
        world.messenger.process_messages(&mut world.actors, &world.physics, &world.time, &mut world.render, &mut world.ui, shared);

        world.ui.update_widgets(world.render.as_mut(), 0.0);
        if let Some(render) = &mut world.render { render.update(&world.actors, shared); }
        world
    }


    /// One full tick of this world: actors, messages, physics, messages, render data.
    pub fn simulate(&mut self, shared: &mut EngineSharedSystems)
    {
        self.time.begin_simulate(&shared.time);
        self.ui.dispatch();

        {
            let mut world = WorldContext {
                main_actor_id: self.actors.main_actor_id(),
                messenger: &mut self.messenger,
                physics: &self.physics,
                time: &self.time,
                render: self.render.as_mut(),
                ui: &mut self.ui,
            };

            for (_, actor) in self.actors.iter_mut()
            {
                actor.tick(&mut world, shared);
            }
        }

        self.messenger.process_messages(&mut self.actors, &self.physics, &self.time, &mut self.render, &mut self.ui, shared);

        self.physics.process_physics(&mut self.actors, self.time.delta(), &mut self.messenger);

        self.messenger.process_messages(&mut self.actors, &self.physics, &self.time, &mut self.render, &mut self.ui, shared);

        self.ui.update_widgets(self.render.as_mut(), self.time.delta());
        if let Some(render) = &mut self.render
        {
            render.update(&self.actors, shared);
        }
    }


    // ---- rendering control (atomics; callable any time) ----

    pub fn output_texture_id(&self) -> Option<WorldTextureId>
    {
        self.render.as_ref().map(|render| render.texture_id())
    }

    #[allow(dead_code)] // World owners can put a nested view in any Fyrox image.
    pub fn output_image(&self) -> Option<fyrox_ui::texture::TextureResource> {
        self.render.as_ref().map(WorldRenderSystem::output_image)
    }

    /// Extent and generation of the last submitted image, including across a paused resize.
    #[allow(dead_code)] // Nested-world gameplay API, exercised by the offscreen regression.
    pub fn output_info(&self) -> Option<crate::engine::shared_systems::render::WorldOutputInfo> {
        self.render.as_ref()?.output_info()
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_render_rate(&self, render_rate: u32)
    {
        if let Some(render) = &self.render
        {
            render.set_render_rate(render_rate);
        }
    }

    pub fn set_output_resolution(&self, resolution: UVec2)
    {
        if let Some(render) = &self.render
        {
            render.set_output_resolution(resolution);
        }
    }

    pub fn set_output_scale(&self, scale: f32)
    {
        if let Some(render) = &self.render
        {
            render.set_output_scale(scale);
        }
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_output_resolution_and_scale(&self, resolution: UVec2, scale: f32)
    {
        if let Some(render) = &self.render
        {
            render.set_output_resolution_and_scale(resolution, scale);
        }
    }

    pub fn output_scale(&self) -> Option<f32>
    {
        self.render.as_ref().map(|render| render.output_scale())
    }


    // ---- owner → world (sender id 0) ----

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn send_broadcast_message(&mut self, message: MessageType)
    {
        self.messenger.send_broadcast_message(
            Message {
                from: OUTER_WORLD_SENDER_ID,
                remote_sender: false,
                message,
            }
        );
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn send_direct_message(&mut self, to: ActorID, message: MessageType)
    {
        self.messenger.send_direct_message(
            to,
            Message {
                from: OUTER_WORLD_SENDER_ID,
                remote_sender: false,
                message,
            }
        );
    }


    // ---- world → owner ----

    /// The world's requests to its owner, taken one by one in sending order (no reallocation).
    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn take_outer_world_messages(&mut self) -> impl Iterator<Item = OuterWorldMessage> + '_
    {
        self.messenger.take_outer_world_messages()
    }

    /// Takes the oldest request to the owner. Useful when the owner needs `&mut self` while handling it
    /// (the iterator would keep the world borrowed).
    pub fn pop_outer_world_message(&mut self) -> Option<OuterWorldMessage>
    {
        self.messenger.pop_outer_world_message()
    }
}


use crate::engine::shared_systems::render::WorldTextureId;

#[cfg(test)]
mod hud_tests {
    use super::*;
    use fyrox_ui::image::Image;
    use winit::{event::ElementState, keyboard::KeyCode};

    #[test]
    fn headless_player_owns_scanner_score_and_tutorial_subtrees() {
        let (mut shared, descriptor) = crate::engine::tests::headless_map();
        let mut world = descriptor.give_me_world(WorldConfig { render: None }, &mut shared);
        let ui = world.ui.widgets();
        let (root, _) = ui
            .nodes()
            .pair_iter()
            .find(|(_, node)| node.name() == "Tutorial")
            .unwrap();
        let panel = ui[root].children()[0];
        let image = ui[panel].children()[0];
        assert_eq!(ui[image].parent(), panel);
        assert_eq!(ui[panel].parent(), root);
        assert!(!ui[image].is_globally_visible());
        let texture = ui[image].cast::<Image>().unwrap().texture.as_ref().unwrap();
        assert!(texture.clone().into_untyped().is_unloaded());
        assert_eq!(
            texture.key(),
            shared
                .resources
                .hud_texture(crate::embedded_asset!("textures/tutorial_window.png"))
                .key()
        );
        assert!(ui.default_font.clone().into_untyped().is_unloaded());

        let named = |name: &str| {
            ui.nodes()
                .pair_iter()
                .find(|(_, n)| n.name() == name)
                .unwrap()
                .0
        };
        let left_red = named("LeftScannerDisplayRed");
        let left_blue = named("LeftScannerDisplayBlue");
        let right = named("RightScannerDisplayRed");
        let score = named("ThirdScoreMarkRed");
        let session = named("Match HUD");
        let source = |node: fyrox_core::pool::Handle<fyrox_ui::UiNode>| {
            ui[node]
                .cast::<crate::actor::hud::HudSprite>()
                .unwrap()
                .image()
                .unwrap()
        };
        assert_eq!(source(left_red).key(), source(left_blue).key());
        assert_ne!(source(left_red).key(), source(right).key());
        assert_eq!(ui[left_red].parent(), named("ScannerFrame"));
        assert!(matches!(
            source(left_red).data_ref().kind(),
            fyrox_ui::texture::TextureKind::Rectangle {
                width: 256,
                height: 256
            }
        ));
        assert!(source(left_red).data_ref().data().is_empty());
        assert!(ui[score].visibility());
        world.messenger.send_direct_message(
            world.actors.main_actor_id(),
            crate::actor::Message {
                from: OUTER_WORLD_SENDER_ID,
                remote_sender: false,
                message: crate::actor::MessageType::SpecificActorMessage(
                    crate::actor::SpecificActorMessage::HudScore(2, 0),
                ),
            },
        );
        shared
            .input
            .keyboard_event(KeyCode::KeyT, ElementState::Pressed, false);
        shared.input.update_frame_actions();
        world.simulate(&mut shared);
        let ui = world.ui.widgets();
        assert!(!ui[score].visibility());
        assert!(ui[root].visibility());
        assert!(ui[image].is_globally_visible());
        assert!(ui.measured_bounds(image).is_none());
        assert!(ui.drawing_context.render_data.command_buffer.is_empty());
        assert!(world.output_info().is_none());

        shared.input.reset_input();
        shared
            .input
            .keyboard_event(KeyCode::KeyH, ElementState::Pressed, false);
        shared
            .input
            .keyboard_event(KeyCode::KeyH, ElementState::Released, false);
        shared.input.update_frame_actions();
        world.simulate(&mut shared);
        assert!(world
            .take_outer_world_messages()
            .any(|message| matches!(message, OuterWorldMessage::OpenLink("https://slice4d.info"))));

        world.messenger.send_command(messenger::Command {
            sender: OUTER_WORLD_SENDER_ID,
            command_type: messenger::CommandType::RemoveActor(world.actors.main_actor_id()),
        });
        shared.input.reset_input();
        shared.input.update_frame_actions();
        world.simulate(&mut shared);
        assert!(world.ui.widgets().nodes().is_valid_handle(session));
        for handle in [root, panel, image, left_red, left_blue, right, score] {
            assert!(!world.ui.widgets().nodes().is_valid_handle(handle));
        }
    }
}
