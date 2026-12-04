// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::actor::main_player::input::{PlayerInput, ObserverActions};
use crate::engine::world::input::ActionProfile;
use crate::engine::shared_systems::resources::{ResourceLoader, Retention};
use fyrox_sound::buffer::SoundBufferResource;
use crate::actor::main_player::constants::*;

use crate::engine::world::WorldContext;
use crate::engine::shared_systems::EngineSharedSystems;

use net_protocol::gameplay::Team;
use rand::RngExt;

use crate::{
    actor::{
        main_player::{player_inner_state::PlayerInnerState, PlayerMessage, PlayerScreenEffects, PlayersProjections},
        players_doll::PlayerDollInputState,
        Actor,
        ActorID,
        CommonActorsMessage,
        Message,
        MessageType,
        SpecificActorMessage
    },
    engine::{
        world::physics::{
            colliders_container::PhysicalElement,
            kinematic_collider::KinematicColliderMessage
        }, shared_systems::render::camera::Camera
    },
    engine::transform::{Transform, BACKWARD, FORWARD, LEFT, RIGHT, UP, W_DOWN, W_UP},
};


use glam::Vec4;

use super::{
    main_player::{self, Y_DEATH_PLANE_LEVEL}, move_w_bonus::MoveWBonusSpotMessage, session_controller::SessionControllerMessage, ControlledActor, PhysicsMessages
};


pub struct Observer {
    actions: Option<ObserverActions>,
    player_respawned_sound: SoundBufferResource,


    id: Option<ActorID>,
    inner_state: PlayerInnerState,
    screen_effects: PlayerScreenEffects,

    free_movement_is_enabled: bool,

    red_spawn_points: Vec<Vec4>,
    blue_spawn_points: Vec<Vec4>,
}

impl Actor for Observer {
    fn bind_actions(&mut self, profile: &ActionProfile) -> Result<(), String> {
        self.actions = Some(ObserverActions::bind(profile)?);
        Ok(())
    }

    fn get_actor_as_controlled(&self) -> Option<&dyn ControlledActor> {
        Some(self)
    }

    fn get_actor_as_controlled_mut(&mut self) -> Option<&mut dyn ControlledActor> {
        Some(self)
    }

    fn recieve_message(
        &mut self,
        message: &Message,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    ) {
        let _messenger = &mut *world.messenger;

        let from = message.from;

        let message = &message.message;
        
        match message
        {
            MessageType::CommonActorsMessages(message) =>
            {
                match message
                {
                    CommonActorsMessage::SetTransform(transform) =>
                    {
                        self.inner_state.transform = *transform;
                    },

                    CommonActorsMessage::Enable(switch) =>
                    {
                        self.inner_state.is_enable = *switch;
                    },

                    CommonActorsMessage::IncrementPosition(increment) =>
                    {
                        self.inner_state.transform.increment_position(*increment);
                    },
                    CommonActorsMessage::IWasChangedMyId(_new_id) => {}
                    CommonActorsMessage::ClientDisconnectedFromGameServer => {}
                }
            }

            MessageType::PhysicsMessages(message) =>
            {
                match message {
                    PhysicsMessages::KinematicColliderMessage(message) => {
                        match message {
                            KinematicColliderMessage::ColliderIsStuckInsideObject =>
                            {
                                todo!("must impliment respawn for observer");
                                // messenger.send_command(
                                //     Command {
                                //         sender: self.get_id().expect("Player have not ActorID"),
                                //         command_type: CommandType::RespawnPlayer(
                                //             self.get_id().expect("Player have not ActorID")
                                //         )
                                //     }
                                // );
                            }
                        }
                    }
                    _ => {}
                }
            },

            MessageType::SpecificActorMessage(message) =>
            {
                match message
                {
                    SpecificActorMessage::PlayerMessage(message) =>
                    {
                        match message {

                            PlayerMessage::SetNewTeam(team) =>
                            {
                                self.inner_state.team = *team;
                                self.inner_state.amount_of_move_w_bonuses_do_i_have = 0u32;

                                todo!("must impliment respawn for observer");
                                // messenger.send_command(
                                //     Command {
                                //         sender: self.get_id().expect("Player have not ActorID"),
                                //         command_type: CommandType::RespawnPlayer(
                                //             self.get_id().expect("Player have not ActorID")
                                //         )
                                //     }
                                // );
                            }

                            PlayerMessage::DataForProjection(
                                updated_projection_position,
                                updated_projection_radius,
                                anti_projection_mode_enabled,
                                player_is_alive,
                            ) =>
                            {
                                self.screen_effects.player_projections.update_projection_state(
                                    from,
                                    *updated_projection_position,
                                    *updated_projection_radius,
                                    *anti_projection_mode_enabled,
                                    *player_is_alive,
                                    &self.inner_state
                                );
                            }

                            _ => {}
                        }
                    },
                    SpecificActorMessage::SessionControllerMessage(message) =>
                    {
                        match message
                        {
                            SessionControllerMessage::NewSessionStarted(team) =>
                            {
                                self.inner_state.team = *team;

                                todo!("must impliment respawn for observer");
                                // messenger.send_command(
                                //     Command {
                                //         sender: self.get_id().expect("Player have not ActorID"),
                                //         command_type: CommandType::RespawnPlayer(
                                //             self.get_id().expect("Player have not ActorID")
                                //         )
                                //     }
                                // );

                            }

                            SessionControllerMessage::JoinedToSession(
                                your_team, _, _, _, _, _,
                            ) =>
                            {
                                self.inner_state.team = *your_team;

                                todo!("must impliment respawn for observer");
                                // messenger.send_command(
                                //     Command {
                                //         sender: self.get_id().expect("Player have not ActorID"),
                                //         command_type: CommandType::RespawnPlayer(
                                //             self.get_id().expect("Player have not ActorID")
                                //         )
                                //     }
                                // );
                            }

                            _ => {}
                        }
                    }

                    SpecificActorMessage::FlagMessage(message) =>
                    {
                        match message
                        {
                            _ => {}
                        }
                    }

                    SpecificActorMessage::MoveWBonusSpotMessage(message) =>
                    {
                        match message
                        {
                            MoveWBonusSpotMessage::SetBonusStatus(_, status) =>
                            {
                                match status
                                {
                                    _ => {}
                                }
                            }

                            _ => {}
                        }
                    }

                    SpecificActorMessage::PlayersDollMessage(message) =>
                    {
                        match message
                        {
                            _ => {}
                        }
                    }

                    _ => {}
                }

            }  
        }
    }


    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.inner_state.transform
    }


    fn get_transform(&self) -> &Transform {
        &self.inner_state.transform
    }


    fn set_id(&mut self, id: ActorID) {
        self.id = Some(id);
    }


    fn get_id(&self) -> Option<ActorID> {
        self.id
    }

    fn get_physical_element(&mut self) -> Option<PhysicalElement<'_>> {
        if self.inner_state.is_enable
        {
            let collider_container = PhysicalElement {
                id: self.get_id().expect("Actor have not ActorID"),
                transform: &mut self.inner_state.transform,
                kinematic_collider: Some((&mut self.inner_state.collider, None)),
                static_colliders: None,
                dynamic_colliders: None,
                static_objects: None,
                area: None,
            };
    
            return Some(collider_container);
        }
            None
    }

    fn tick(
        &mut self,
        world: &mut WorldContext,
        shared: &mut EngineSharedSystems,
    ) {
        let input = self.actions.as_ref().expect("attached player actions").read(world);
        let delta = world.time.delta();
        let _messenger = &mut *world.messenger;
        let audio_system = world.audio.as_deref();

        let mut player_doll_input_state = PlayerDollInputState {
            move_forward: false,
            move_backward: false,
            move_right: false,
            move_left: false,
            will_jump: false,
        };

        let _my_id = self.get_id().expect("Player have not ActorID");

        main_player::process_player_rotation(
            &input,
            shared.global_settings.user.mouse_sensitivity,
            &mut self.inner_state,
            &self.screen_effects,
            delta
        );

        if input.w_scanner.just_pressed
        {
            self.free_movement_is_enabled = !self.free_movement_is_enabled; 
        }

        if !self.free_movement_is_enabled {

            main_player::process_player_movement_input(
                &input,
                &mut player_doll_input_state,
                &mut self.inner_state,
                delta,
            );

            main_player::process_player_primary_jump_input(
                &input,
                &mut player_doll_input_state,
                &mut self.inner_state,
            );

            main_player::process_player_second_jump_input(
                &input,
                &mut self.inner_state,
                audio_system,
                true,
                delta,
            );

            // self.screen_effects.player_projections.projections_tick(
            //     my_id,
            //     messenger,
            //     audio_system,
            //     delta
            // );
        }
        else
        {
            process_free_movement_input(
                &input,
                &mut self.inner_state,
                delta
            );
        }
        // main_player::procces_w_rotation_sound(
        //     audio_system,
        //     &mut self.inner_state,
        //     delta,
        // );

        // main_player::procces_w_shift_sound(
        //     audio_system,
        //     &mut self.inner_state,
        // );

        if self.inner_state.get_position().y < Y_DEATH_PLANE_LEVEL
        {
            todo!("must impliment respawn for observer");
            // messenger.send_command(
            //     Command {
            //         sender: self.get_id().expect("Player have not ActorID"),
            //         command_type: CommandType::RespawnPlayer(
            //             self.get_id().expect("Player have not ActorID")
            //         )
            //     }
            // );
        }
        
        main_player::set_audio_listener_position
        (
            audio_system,
            &self.inner_state,
        );
    }
}

fn process_free_movement_input(
    input: &PlayerInput,
    inner_state: &mut PlayerInnerState,
    _delta: f32,
)
{
    let mut movement_vec = Vec4::ZERO;
    
    if input.move_forward.pressed {
        movement_vec += FORWARD;
    }

    if input.move_backward.pressed {
        movement_vec += BACKWARD;
    }

    if input.move_right.pressed {
        movement_vec += RIGHT;
    }

    if input.move_left.pressed {
        movement_vec += LEFT;
    }

    if input.jump.pressed {
        movement_vec += W_DOWN;
    }

    if input.jump_w.pressed {
        movement_vec += W_UP;
    }

    if let Some(vec) = movement_vec.try_normalize() {
        movement_vec = vec;
    }

    movement_vec = inner_state.get_rotation_matrix() * movement_vec;

    match movement_vec.try_normalize()
    {
        Some(vec) => movement_vec = vec,
        None => movement_vec = Vec4::ZERO,
    }

    movement_vec.w *= 0.21;


    inner_state.collider.set_wish_direction(
        movement_vec,
        1.0
    );

    inner_state.collider.set_friction_on_air(
        inner_state.friction_on_air*33.0
    );
}


impl Observer {

    #[allow(dead_code)] // game content that is not wired into the current maps/modes; kept for later
    pub fn new(
        resources: &mut ResourceLoader,
        _blue_base_position: Vec4,
        _red_base_position: Vec4,
        red_spawn_points: Vec<Vec4>,
        blue_spawn_points: Vec<Vec4>,
    ) -> Self {
        
        let screen_effects = PlayerScreenEffects {
            w_scanner_is_active: false,
            w_scanner_radius: 0.0,
            w_scanner_ring_intensity: 0.0,
            w_scanner_enemies_intesity: 0.0,
            death_screen_effect: 0.0,
            getting_damage_screen_effect: 0.0,
            w_shift_coef: 0.0,
            w_shift_intensity: 0.0,
            player_projections: PlayersProjections::new(resources),
            player_projections_is_visible: false
        };
        
        
        Observer {
            actions: None,
            player_respawned_sound: resources.load(
                crate::embedded_asset!("sounds/player_respawned.wav"), Retention::Session,
            ),

            id: None,

            inner_state: PlayerInnerState::new(
                resources,
                Transform::new(),
                false,
                false,
                UP*0.6,
                UP * PLAYER_COLLIDER_RADIUS * 0.2,
                None,
                None,
            ),

            screen_effects,

            free_movement_is_enabled: false,

            red_spawn_points,
            blue_spawn_points,
        }
    }
}

impl ControlledActor for Observer
{
    fn get_camera(&self) -> Camera {
        Camera {
            position: self.inner_state.get_eyes_position()+Vec4::Y*0.28,
            rotation_matrix: self.inner_state.get_rotation_matrix(),
            zw_rotation_matrix: self.inner_state.get_zw_rotation_matrix(),
            zx_rotation_matrix: self.inner_state.get_zx_rotation_matrix(),
            zy_rotation_matrix: self.inner_state.get_zy_rotation_matrix(),
        }
    }

    fn get_screen_effects(&self) -> &PlayerScreenEffects {
        &self.screen_effects
    }

    fn get_team(&self) -> Team {
        self.inner_state.team
    }

    fn spawn(
        &mut self,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    ) {
        let audio_system = world.audio.as_deref();

        let spawns: &Vec<Vec4>;

        match self.get_team()
        {
            Team::Red => 
            {
                spawns = &self.red_spawn_points;
            },
            Team::Blue =>
            {
                spawns = &self.blue_spawn_points;
            },
        }
        let mut rng = rand::rng();

        let rand_index: usize = rng.random_range(0..spawns.len());
        let current_spawn = *spawns.get(rand_index).expect("Main Player haven't spawn points");

        self.inner_state.is_alive = true;
        self.inner_state.is_enable = true;
        self.inner_state.saved_angle_of_rotation = Vec4::ZERO;
        self.inner_state.restore_w_shift_and_rotate_values();

        if let Some(audio) = audio_system {
            audio.spawn_non_spatial_sound(
                &self.player_respawned_sound,
                1.0,
                1.0,
                false,
                true,
                fyrox_sound::source::Status::Playing,
            );
        }

        self.screen_effects.w_scanner_ring_intensity = 0.0;
        self.screen_effects.w_scanner_radius = 0.0;
        self.screen_effects.w_scanner_is_active = false;

        self.inner_state.collider.reset_forces_and_velocity();

        self.inner_state.transform = Transform::from_position(current_spawn);

        self.inner_state.player_previous_w_position = current_spawn.w;
    }
}