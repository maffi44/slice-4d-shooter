// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::actor::hud::HudView;


use crate::{
    actor::{
        main_player::{
            player_inner_state::PlayerInnerState,
            PlayerScreenEffects,
        }, ActorID
    },
    engine::{
        world::audio::WorldAudio,
        world::messenger::Messenger,
        shared_systems::input::ActionsFrameState,
        world::physics::PhysicsSystem,
        shared_systems::render::ChildVisualElement,

    },
    engine::transform::Transform
};


use super::{Device, DeviceType};


pub struct RotatorTool {}

impl RotatorTool {
    pub fn new() -> Self {
        RotatorTool {}
    }
}

impl Device for RotatorTool {
    fn get_device_type(&self) -> DeviceType {
        DeviceType::RotatorTool
    }

    fn get_visual_element<'a>(&'a self, _transform: &'a Transform) -> Option<&'a ChildVisualElement> {
        None
    }

    fn process_input(
        &mut self,
        _player_id: ActorID,
        _player: &mut PlayerInnerState,
        _screen_effects: &mut PlayerScreenEffects,
        _input: &ActionsFrameState,
        _physic_system: &PhysicsSystem,
        _audio_system: Option<&WorldAudio>,
        _ui_system: &mut Option<HudView>,
        _messenger: &mut Messenger,
        _delta: f32,
    ) {}

    fn process_while_player_is_not_alive(
            &mut self,
            _player_id: ActorID,
            _player: &mut PlayerInnerState,
            _input: &ActionsFrameState,
            _physic_system: &PhysicsSystem,
            _audio_system: Option<&WorldAudio>,
            _ui_system: &mut Option<HudView>,
            _messenger: &mut Messenger,
            _delta: f32,
        ) {
        
    }

    fn process_while_deactive(
        &mut self,
        _player_id: ActorID,
        _player: &mut PlayerInnerState,
        _input: &ActionsFrameState,
        _physic_system: &PhysicsSystem,
        _audio_system: Option<&WorldAudio>,
        _ui_system: &mut Option<HudView>,
        _messenger: &mut Messenger,
        _delta: f32,
    ) {}

    fn deactivate(
        &mut self,
        _player_id: ActorID,
        _player: &mut PlayerInnerState,
        _physic_system: &PhysicsSystem,
        _audio_system: Option<&WorldAudio>,
        _ui_system: &mut Option<HudView>,
        _messenger: &mut Messenger,
        _screen_effects: &mut PlayerScreenEffects,
    ) {

    }

    fn activate(
        &mut self,
        _player_id: ActorID,
        _player: &mut PlayerInnerState,
        _physic_system: &PhysicsSystem,
        _audio_system: Option<&WorldAudio>,
        _ui_system: &mut Option<HudView>,
        _messenger: &mut Messenger,
    )
    {
    }
}