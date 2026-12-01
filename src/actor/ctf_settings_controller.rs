// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{Actor, ActorID, Message, MessageType, SpecificActorMessage};
use crate::engine::{
    shared_systems::{input::SomeButton, EngineSharedSystems},
    transform::Transform,
    world::{OuterWorldMessage, WorldContext},
};
use winit::{event::MouseButton, keyboard::KeyCode};

#[derive(Clone, Copy)]
pub enum TutorialLink {
    Video,
    Website,
}

pub struct CtfSettingsController {
    id: Option<ActorID>,
    transform: Transform,
}

impl CtfSettingsController {
    pub fn new() -> Self {
        Self {
            id: None,
            transform: Transform::new(),
        }
    }
}

impl Actor for CtfSettingsController {
    fn get_id(&self) -> Option<ActorID> {
        self.id
    }
    fn set_id(&mut self, id: ActorID) {
        self.id = Some(id);
    }
    fn get_transform(&self) -> &Transform {
        &self.transform
    }
    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn tick(&mut self, world: &mut WorldContext, shared: &mut EngineSharedSystems) {
        use KeyCode::*;
        use OuterWorldMessage::*;
        let dt = shared.time.prev_frame_duration();
        for event in shared.input.window_buttons() {
            let pressed = event.state.is_pressed();
            let first_press = pressed && !event.repeat;
            let message = match event.button {
                SomeButton::KeyCode(key @ (KeyY | KeyH)) if first_press => {
                    let link = if key == KeyY {
                        TutorialLink::Video
                    } else {
                        TutorialLink::Website
                    };
                    world.messenger.send_direct_message(
                        world.main_actor_id,
                        Message {
                            from: self.id.expect("settings controller must be active"),
                            remote_sender: false,
                            message: MessageType::SpecificActorMessage(
                                SpecificActorMessage::TutorialLinkRequested(link),
                            ),
                        },
                    );
                    continue;
                }
                SomeButton::KeyCode(Escape) if first_press => QuitApplication,
                SomeButton::MouseButton(MouseButton::Left) if pressed => CaptureCursor,
                SomeButton::KeyCode(Enter) if first_press => CaptureCursor,
                SomeButton::KeyCode(KeyI) if first_press => AdjustOutputScale(-0.05),
                SomeButton::KeyCode(KeyO) if first_press => AdjustOutputScale(0.05),
                SomeButton::KeyCode(KeyP) if first_press => ToggleShadows,
                SomeButton::KeyCode(KeyJ) => AdjustMouseSensitivity(-0.4 * dt),
                SomeButton::KeyCode(KeyK) => AdjustMouseSensitivity(0.4 * dt),
                SomeButton::KeyCode(KeyN) => AdjustMasterVolume(-0.9 * dt),
                SomeButton::KeyCode(KeyM) => AdjustMasterVolume(0.9 * dt),
                _ => continue,
            };
            world.messenger.send_to_outer_world(message);
            if matches!(event.button, SomeButton::KeyCode(KeyI | KeyO | KeyP))
                || (!pressed
                    && matches!(event.button, SomeButton::KeyCode(KeyJ | KeyK | KeyN | KeyM)))
            {
                world.messenger.send_to_outer_world(SaveUserSettings);
            }
        }
    }
}
