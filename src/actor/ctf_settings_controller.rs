// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{Actor, ActorID, Message, MessageType, SpecificActorMessage};
use crate::engine::{
    shared_systems::EngineSharedSystems,
    transform::Transform,
    world::{
        input::{ActionProfile, ButtonAction, ButtonEventKind},
        messenger::{Command, CommandType},
        OuterWorldMessage, WorldContext,
    },
};

#[derive(Clone, Copy)]
pub enum TutorialLink {
    Video,
    Website,
}

struct SettingsActions {
    quit: ButtonAction,
    capture_cursor: ButtonAction,
    decrease_scale: ButtonAction,
    increase_scale: ButtonAction,
    toggle_shadows: ButtonAction,
    tutorial_video: ButtonAction,
    tutorial_website: ButtonAction,
    adjustments: [(ButtonAction, f32, fn(f32) -> OuterWorldMessage); 4],
}

pub struct CtfSettingsController {
    actions: Option<SettingsActions>,
    id: Option<ActorID>,
    transform: Transform,
}

impl CtfSettingsController {
    pub fn new() -> Self {
        Self {
            actions: None,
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

    fn bind_actions(&mut self, profile: &ActionProfile) -> Result<(), String> {
        use OuterWorldMessage::*;
        let button = |name| profile.require_button(name);
        self.actions = Some(SettingsActions {
            quit: button("quit")?,
            capture_cursor: button("capture_cursor")?,
            decrease_scale: button("decrease_scale")?,
            increase_scale: button("increase_scale")?,
            toggle_shadows: button("toggle_shadows")?,
            tutorial_video: button("tutorial_video")?,
            tutorial_website: button("tutorial_website")?,
            adjustments: [
                (
                    button("decrease_sensitivity")?,
                    -0.4,
                    AdjustMouseSensitivity,
                ),
                (button("increase_sensitivity")?, 0.4, AdjustMouseSensitivity),
                (button("decrease_volume")?, -0.9, AdjustMasterVolume),
                (button("increase_volume")?, 0.9, AdjustMasterVolume),
            ],
        });
        Ok(())
    }

    fn tick(&mut self, world: &mut WorldContext, _: &mut EngineSharedSystems) {
        use OuterWorldMessage::*;
        let actions = self.actions.as_ref().expect("attached settings actions");
        let ui = world.graphics.as_deref().map(|g| &g.ui);
        let typing = ui.is_some_and(|ui| ui.has_keyboard_focus());
        for (index, event) in world.input.button_events().iter().enumerate() {
            let id = event.action;
            if let Some(&(_, rate, adjust)) = actions
                .adjustments
                .iter()
                .find(|(action, ..)| *action == id)
            {
                match event.kind {
                    ButtonEventKind::Pressed if !typing => {
                        world.messenger.send_to_outer_world(adjust(rate / 60.0))
                    }
                    ButtonEventKind::Released => {
                        world.messenger.send_to_outer_world(SaveUserSettings)
                    }
                    _ => {}
                }
                continue;
            }
            if event.kind != ButtonEventKind::Pressed || typing {
                continue;
            }
            let message = if id == actions.quit {
                QuitApplication
            } else if id == actions.capture_cursor {
                if world.input.window_focus_changed_after(index)
                    || (world.input.cursor_enabled() && ui.is_some_and(|ui| ui.pointer_over_widget()))
                {
                    continue;
                }
                world.messenger.send_command(Command {
                    sender: self.id.expect("active settings controller"),
                    command_type: CommandType::SetCursorEnabled(false),
                });
                continue;
            } else if id == actions.tutorial_video || id == actions.tutorial_website {
                let link = if id == actions.tutorial_video {
                    TutorialLink::Video
                } else {
                    TutorialLink::Website
                };
                world.messenger.send_direct_message(
                    world.main_actor_id,
                    Message {
                        from: self.id.expect("active settings controller"),
                        remote_sender: false,
                        message: MessageType::SpecificActorMessage(
                            SpecificActorMessage::TutorialLinkRequested(link),
                        ),
                    },
                );
                continue;
            } else if id == actions.decrease_scale {
                AdjustOutputScale(-0.05)
            } else if id == actions.increase_scale {
                AdjustOutputScale(0.05)
            } else if id == actions.toggle_shadows {
                ToggleShadows
            } else {
                continue;
            };
            world.messenger.send_to_outer_world(message);
            if id == actions.decrease_scale
                || id == actions.increase_scale
                || id == actions.toggle_shadows
            {
                world.messenger.send_to_outer_world(SaveUserSettings);
            }
        }
        if !typing {
            for &(id, rate, adjust) in &actions.adjustments {
                if world.input.pressed(id) && !world.input.just_pressed(id) {
                    world
                        .messenger
                        .send_to_outer_world(adjust(rate * world.time.delta()));
                }
            }
        }
    }
}
