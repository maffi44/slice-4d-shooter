// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::world::{
    input::{ActionProfile, Axis2Action, ButtonAction, Delta2Action},
    WorldContext,
};
use glam::Vec2;

#[derive(Default)]
pub struct PlayerButton {
    pub pressed: bool,
    pub just_pressed: bool,
}

/// Gameplay values used by player movement, tutorial and equipped devices.
#[derive(Default)]
pub struct PlayerInput {
    pub move_forward: PlayerButton,
    pub move_backward: PlayerButton,
    pub move_left: PlayerButton,
    pub move_right: PlayerButton,
    pub jump: PlayerButton,
    pub jump_w: PlayerButton,
    pub fire: PlayerButton,
    pub second_mouse: PlayerButton,
    pub middle_mouse: PlayerButton,
    pub w_scanner: PlayerButton,
    pub anti_projection_mode: PlayerButton,
    pub w_aim: PlayerButton,
    pub activate_hand_slot_0: PlayerButton,
    pub activate_hand_slot_1: PlayerButton,
    pub activate_hand_slot_2: PlayerButton,
    pub activate_hand_slot_3: PlayerButton,
    pub connect_to_server: PlayerButton,
    pub show_hide_controls: PlayerButton,
    pub arrow_up: PlayerButton,
    pub arrow_down: PlayerButton,
    pub arrow_left: PlayerButton,
    pub arrow_right: PlayerButton,
    pub move_camera_back_in_example: PlayerButton,
    pub look: Vec2,
    pub wheel_lines: Vec2,
    pub wheel_pixels: Vec2,
    pub move_stick: Vec2,
    pub look_stick: Vec2,
}

macro_rules! player_actions {
    ($name:ident, buttons [$($button:ident),*], axes [$($axis:ident),*], deltas [$($delta:ident),*]) => {
        pub struct $name {
            $($button: ButtonAction,)* $($axis: Axis2Action,)* $($delta: Delta2Action,)*
        }
        impl $name {
            pub fn bind(profile: &ActionProfile) -> Result<Self,String> {
                Ok(Self {
                    $($button: profile.require_button(stringify!($button))?,)*
                    $($axis: profile.require_axis2(stringify!($axis))?,)*
                    $($delta: profile.require_delta2(stringify!($delta))?,)*
                })
            }
            pub fn read(&self, world: &WorldContext) -> PlayerInput {
                let ui = world.graphics.as_deref().map(|g| &g.ui);
                if ui.is_some_and(|ui| ui.has_keyboard_focus()) { return PlayerInput::default(); }
                let input = world.input;
                let mut player = PlayerInput {
                    $($button: PlayerButton { pressed: input.pressed(self.$button), just_pressed: input.just_pressed(self.$button) },)*
                    $($axis: input.axis2(self.$axis),)* $($delta: input.delta2(self.$delta),)*
                    ..Default::default()
                };
                if input.cursor_enabled() && ui.is_some_and(|ui| ui.pointer_over_widget()) {
                    player.fire = Default::default();
                    player.look = Vec2::ZERO;
                }
                player
            }
        }
    };
}

player_actions!(MainPlayerActions, buttons [
    move_forward, move_backward, move_left, move_right, jump, jump_w, fire, second_mouse,
    w_scanner, anti_projection_mode, w_aim, activate_hand_slot_0, activate_hand_slot_1,
    activate_hand_slot_2, activate_hand_slot_3, connect_to_server, show_hide_controls
], axes [], deltas [look]);

player_actions!(ObserverActions, buttons [
    move_forward, move_backward, move_left, move_right, jump, jump_w, second_mouse, w_scanner
], axes [], deltas [look]);

player_actions!(ObstacleCourseActions, buttons [
    move_forward, move_backward, move_left, move_right, jump, jump_w, fire, second_mouse, middle_mouse,
    w_scanner, anti_projection_mode, activate_hand_slot_0, activate_hand_slot_1, activate_hand_slot_2,
    activate_hand_slot_3, show_hide_controls
], axes [move_stick, look_stick], deltas [look, wheel_lines, wheel_pixels]);

player_actions!(ExampleActions, buttons [
    move_left, move_right, jump, jump_w, fire, second_mouse, w_scanner, anti_projection_mode, w_aim,
    activate_hand_slot_0, activate_hand_slot_1, activate_hand_slot_2, activate_hand_slot_3,
    arrow_up, arrow_down, arrow_left, arrow_right, move_camera_back_in_example, show_hide_controls
], axes [], deltas [look]);
