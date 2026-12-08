// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



pub mod static_object;
pub mod world_descriptor;
pub mod actors;
pub mod input;
use input::WorldInput;
pub mod messenger;
pub mod time;
pub mod physics;
pub mod effects;
pub mod render;
pub mod ui;
pub mod audio;
use audio::WorldAudio;
use self::render::WorldRenderSystem;
use crate::engine::world::ui::UISystem;

use std::sync::Arc;

use glam::UVec2;

use crate::{
    actor::{Actor, ActorID, ActorWrapper, Message, MessageType},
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
    input: WorldInput,
    actors: Actors,
    messenger: Messenger,
    physics: PhysicsSystem,
    time: WorldTimeSystem,
    pub(super) graphics: Option<WorldGraphics>,
    audio: Option<WorldAudio>,
}


pub struct WorldConfig
{
    pub graphics: Option<WorldRenderConfig>,
    pub audio: Option<WorldAudioOutput>,
}

pub struct WorldGraphics {
    pub render: WorldRenderSystem,
    pub ui: UISystem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldAudioOutput {
    Direct,
    #[allow(dead_code)] // Reserved for the spatial-world-audio stage.
    Spatial,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorldCreateError {
    GraphicsUnavailable(String),
    AudioUnavailable(String),
    DifferentHost(String),
    SpatialAudioNotImplemented,
}

impl std::fmt::Display for WorldCreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GraphicsUnavailable(map) => write!(f, "{map}: graphics require a prepared GPU scene and a renderer"),
            Self::AudioUnavailable(map) => write!(f, "{map}: Direct audio requires an output device"),
            Self::DifferentHost(map) => write!(f, "{map}: descriptor belongs to a different host"),
            Self::SpatialAudioNotImplemented => f.write_str("Spatial audio output is not implemented"),
        }
    }
}

impl std::error::Error for WorldCreateError {}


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
    pub input: &'a WorldInput,
    pub messenger: &'a mut Messenger,
    pub graphics: Option<&'a mut WorldGraphics>,
    pub audio: Option<&'a mut WorldAudio>,
    pub physics: &'a PhysicsSystem,
    pub time: &'a WorldTimeSystem,
    /// The world's main (camera) actor.
    pub main_actor_id: ActorID,
}


/// Requests from a world to its owner: the Engine for the root world, the owner actor for a nested world.
/// The receiver decides what to do.
pub enum OuterWorldMessage
{
    /// Close the application. Root: the engine exits. Nested: the owner may forward it outward.
    QuitApplication,
    AdjustOutputScale(f32),
    ToggleShadows,
    AdjustMouseSensitivity(f32),
    AdjustMasterVolume(f32),
    SaveUserSettings,
    /// Open an actor-selected link in the graphical host.
    OpenLink(&'static str),
    /// Replace the root with a prepared world. On failure the engine exits with the construction error.
    /// Nested: the owner may forward it to its own world's outer mailbox.
    ReplaceRootWorld(Arc<WorldDescriptor>),
    /// This world has finished its job; the owner may drop it. Root: ignored, the world keeps running;
    /// `QuitApplication` requests normal shutdown.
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

        let graphics = config.graphics.map(|view| WorldGraphics {
            render: WorldRenderSystem::new(descriptor, view, shared),
            ui: UISystem::default(),
        });
        let audio = config.audio.map(|_| WorldAudio::direct(
            shared.audio.as_ref().expect("validated audio host"),
            shared.global_settings.user.master_volume,
        ));

        let mut world = World {
            input: WorldInput::new(descriptor.actions.clone(), descriptor.input_origin.clone(), graphics.is_some()),
            actors: Actors::new(),
            messenger: Messenger::new(),
            physics,
            time: WorldTimeSystem::new(),
            graphics,
            audio,
        };

        world.messenger.add_main_actor(main_actor, &mut world.actors, &world.physics, &world.time, &world.input, &mut world.graphics, &mut world.audio, shared);
        world.messenger.add_actors(actors, &mut world.actors, &world.physics, &world.time, &world.input, &mut world.graphics, &mut world.audio, shared);
        world.messenger.start_world(&mut world.actors, &world.physics, &world.time, &world.input, &mut world.graphics, &mut world.audio, shared);
        world.deliver_messages(shared);

        world.update_graphics(shared, 0.0);
        world
    }


    pub fn input(&self) -> &WorldInput { &self.input }

    pub fn input_mut(&mut self) -> &mut WorldInput { &mut self.input }

    /// Let the owner populate a graphical child with interactive controls.
    #[allow(dead_code)] // Embedded view API, covered by the offscreen regression.
    pub fn ui_mut(&mut self) -> Option<&mut UISystem> { self.graphics.as_mut().map(|g| &mut g.ui) }

    /// Whether the child UI currently routes keys to a widget.
    pub fn has_keyboard_focus(&self) -> bool {
        self.graphics.as_ref().is_some_and(|g| g.ui.has_keyboard_focus())
    }

    /// Each phase sees the actors left by the preceding FIFO drain.
    pub fn simulate(&mut self, shared: &mut EngineSharedSystems)
    {
        self.time.begin_simulate(&shared.time);
        self.input.begin_step(self.graphics.as_mut().map(|g| &mut g.ui));

        self.run_actor_phase(shared, ActorWrapper::pre_tick);
        self.deliver_messages(shared);
        self.run_actor_phase(shared, ActorWrapper::tick);
        self.deliver_messages(shared);
        self.physics.process_physics(&mut self.actors, self.time.delta(), &mut self.messenger);
        self.deliver_messages(shared);
        self.run_actor_phase(shared, ActorWrapper::post_physics_tick);
        self.deliver_messages(shared);

        self.update_graphics(shared, self.time.delta());
    }

    fn run_actor_phase(
        &mut self,
        shared: &mut EngineSharedSystems,
        callback: impl Fn(&mut ActorWrapper, &mut WorldContext, &mut EngineSharedSystems),
    )
    {
        let mut world = WorldContext {
            input: &self.input,
            main_actor_id: self.actors.main_actor_id(),
            messenger: &mut self.messenger,
            physics: &self.physics,
            time: &self.time,
            graphics: self.graphics.as_mut(),
            audio: self.audio.as_mut(),
        };

        for (_, actor) in self.actors.iter_mut()
        {
            callback(actor, &mut world, shared);
        }
    }

    fn deliver_messages(&mut self, shared: &mut EngineSharedSystems)
    {
        self.messenger.process_messages(&mut self.actors, &self.physics, &self.time, &mut self.input, &mut self.graphics, &mut self.audio, shared);
    }

    fn update_graphics(&mut self, shared: &EngineSharedSystems, dt: f32) {
        if let Some(graphics) = &mut self.graphics {
            graphics.ui.update_widgets(&mut graphics.render, dt);
            graphics.render.update(&self.actors, shared);
        }
    }


    // ---- rendering control (atomics; callable any time) ----

    pub fn output_texture_id(&self) -> Option<WorldTextureId>
    {
        self.graphics.as_ref().map(|graphics| graphics.render.texture_id())
    }

    #[allow(dead_code)] // World owners can put a nested view in any Fyrox image.
    pub fn output_image(&self) -> Option<fyrox_ui::texture::TextureResource> {
        self.graphics.as_ref().map(|graphics| graphics.render.output_image())
    }

    /// Extent and generation of the last submitted image, including across a paused resize.
    #[allow(dead_code)] // Nested-world gameplay API, exercised by the offscreen regression.
    pub fn output_info(&self) -> Option<crate::engine::shared_systems::render::WorldOutputInfo> {
        self.graphics.as_ref()?.render.output_info()
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_render_rate(&self, render_rate: u32)
    {
        if let Some(graphics) = &self.graphics
        {
            graphics.render.set_render_rate(render_rate);
        }
    }

    pub fn set_output_resolution(&self, resolution: UVec2)
    {
        if let Some(graphics) = &self.graphics
        {
            graphics.render.set_output_resolution(resolution);
        }
    }

    pub fn set_output_scale(&self, scale: f32)
    {
        if let Some(graphics) = &self.graphics
        {
            graphics.render.set_output_scale(scale);
        }
    }

    #[allow(dead_code)] // nested-world API (issues/programming/engine-refactoring-world-isolation/), not used by the game yet
    pub fn set_output_resolution_and_scale(&self, resolution: UVec2, scale: f32)
    {
        if let Some(graphics) = &self.graphics
        {
            graphics.render.set_output_resolution_and_scale(resolution, scale);
        }
    }

    pub fn output_scale(&self) -> Option<f32>
    {
        self.graphics.as_ref().map(|graphics| graphics.render.output_scale())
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
pub(in crate::engine) mod construction_tests;

#[cfg(test)]
pub(crate) mod phase_tests;
