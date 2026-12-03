// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::world::audio::WorldAudio;
use crate::engine::shared_systems::resources::{ResourceLoader, Retention};
use fyrox_sound::buffer::SoundBufferResource;
use crate::actor::main_player::constants::*;

use crate::engine::world::WorldContext;
use crate::engine::shared_systems::EngineSharedSystems;
use crate::actor::session_controller::send_to_session_controller;
use crate::engine::shared_systems::net::Reliability;
use crate::engine::world::effects;

use crate::engine::world::audio::SoundHandle;
use glam::{FloatExt, Vec3, Vec4};

use net_protocol::gameplay::{
    NetMessageToPlayer,
    RemoteMessage,
    Team
};

use crate::{
    actor::{main_player, obstaclesgun_shot::ObstaclesGunShot}, engine::{
        world::messenger::{
            Command,
            CommandType,
            Messenger
        }, world::physics::{
            PhysicsSystem, colliders_container::PhysicalElement, dynamic_collider::PlayersDollCollider, kinematic_collider::KinematicCollider
        }, shared_systems::render::VisualElement, world::static_object::{
            SphericalVolumeArea, VisualWave, VolumeArea
        }
    }, engine::transform::{BACKWARD, DOWN, FORWARD, LEFT, RIGHT, Transform, UP, W_DOWN}
};

use super::{
    device::holegun::{HOLE_GUN_BLUE_COLOR, HOLE_GUN_RED_COLOR}, flag::FlagMessage, holegun_miss::HoleGunMiss, holegun_shot::HoleGunShot, machinegun_shot::MachinegunShot, main_player::{ PlayerMessage, BLUE_SCANNER_WAVE_COLOR, PLAYER_MAX_HP, RED_SCANNER_WAVE_COLOR, TIME_TO_DIE_SLOWLY, W_SCANNER_EXPANDING_SPEED, W_SCANNER_MAX_RADIUS
    }, mover_w::MoverWMessage, players_death_explosion::PlayersDeathExplosion, session_controller::SessionControllerMessage, shooting_impact::ShootingImpact, shotgun_shot_source::ShotgunShotSource, Actor, ActorID, ActorWrapper, CommonActorsMessage, Message, MessageType, SpecificActorMessage
};

#[derive(Clone)]
pub struct PlayerDollInputState
{
    pub move_forward: bool,
    pub move_backward: bool,
    pub move_right: bool,
    pub move_left: bool,
    pub will_jump: bool,
    // pub player_moving_state: PlayerMovingState
}


impl PlayerDollInputState {
    pub fn serialize(self) -> (bool,bool,bool,bool,bool)
    {
        (
            self.move_forward,
            self.move_backward,
            self.move_right,
            self.move_left,
            self.will_jump,
        )
    }

    pub fn deserialize(input: (bool,bool,bool,bool,bool)) -> Self
    {
        PlayerDollInputState
        {
            move_forward: input.0,
            move_backward: input.1,
            move_right: input.2,
            move_left: input.3,
            will_jump: input.4,
        }
    }
}


pub struct PlayerDoll {
    anti_projection_mode_enabled_sound: SoundBufferResource,
    holegun_charging_sound: SoundBufferResource,
    holegun_shot_sound: SoundBufferResource,
    machinegun_shot_sound: SoundBufferResource,
    obstacle_gun_shot_sound: SoundBufferResource,
    player_death_signal_sound: SoundBufferResource,
    player_hit_signal_sound: SoundBufferResource,
    player_respawned_sound: SoundBufferResource,
    scanner_sound_sound: SoundBufferResource,
    shotgun_shot_sound: SoundBufferResource,
    shotgun_shot_impact_sound: SoundBufferResource,


    team: Team,
    id: Option<ActorID>,
    transform: Transform,
    target_transform: Transform,
    input_state: PlayerDollInputState,
    peer_id: ActorID,
    weapon_shooting_point: Vec4,
    is_alive: bool,

    volume_area: Vec<VolumeArea>,
    charging_time: f32,

    interpolating_model: Vec<PlayersDollCollider>,
    interpolating_model_target: KinematicCollider,
    prev_interpolating_model_set_target_time: u128,
    is_enable: bool,

    need_to_die_slowly: bool,
    die_slowly_timer: f32,

    holegun_charge_sound: Option<SoundHandle>,
    radius: f32,
    my_color: Vec3,

    on_way_to_next_w_level: bool,

    player_doll_for_2d_3d_example: bool,

    w_scanner_enable: bool,
    w_scanner_radius: f32,
    w_scanner_ring_intensity: f32,
    visual_wave: Vec<VisualWave>,

    anti_projection_mode_enabled_timer: f32, 
}

#[derive(Clone)]
pub enum PlayersDollMessage{
    ScannerTurnedOn,
    SpawnShotgunShot(
        // shot's start position
        Vec4,
        // shot's main direction
        Vec4,
        // random seed
        u64,
        //damage dealer's id
        u128,
        //damage dealer's team
        Team,
    ),
    SetInterploatedModelTargetState(
        // postition
        Transform,
        // player's input state for extrapolation reason
        PlayerDollInputState,
        // force for extrapolation
        Vec4,
        // timestamp in millis
        u128
    ),
    SpawnHoleGunShotActor(
        Vec4,
        f32,
        Vec3,
        f32
    ),
    SpawnObstacleGunShotActor(
        Vec4,
        f32,
        Vec3,
        f32
    ),
    SpawHoleGunMissActor(
        Vec4,
        f32,
        Vec3,
        f32
    ),
    SpawnMachineGunShot(
        Vec4,
        bool
    ),
    HoleGunStartCharging,
    Respawn(
        // postition
        Transform,
        // player's input state for extrapolation reason
        PlayerDollInputState,
        // force for extrapolation
        Vec4,
        // team of respawned player
        Team,
    ),
    #[allow(dead_code)] // game content that is not wired into the current maps/modes; kept for later
    SetNewTeamAndPosition(
        // team player joined to
        Team,
        //is_alive
        bool,
        // postition
        Transform,
        // player's input state for extrapolation reason
        PlayerDollInputState,
        // force for extrapolation
        Vec4,
        // timestamp in millis
        u128,
    ),
    YouHitedMe(
        //damage
        #[allow(dead_code)] // game content that is not wired into the current maps/modes; kept for later
        u32,
        //my position
        Vec4,
        //my radius
        f32,
    ),
}



const VISUAL_BEAM_MULT: f32 = 2.0;
const VISUAL_FIRE_SHPERE_MULT: f32 = 2.4;

impl PlayerDoll {
    pub fn new(
        id: ActorID,
        player_sphere_radius: f32,
        transform: Transform,
        is_alive: bool,
        resources: &mut ResourceLoader,
        team: Team,
        player_doll_for_2d_3d_example: bool,
    ) -> Self {

        let my_color = match team {
            Team::Red =>
            {
                Vec3::new(1.0, 0.0, 0.0)
            }

            Team::Blue =>
            {
                Vec3::new(0.0, 0.0, 1.0)
            }
        };

        let weapon_offset = if player_doll_for_2d_3d_example
        {
            Vec4::new(
                0.0,
                1.0,
                0.0,
                0.0
            ).normalize() * (player_sphere_radius * 1.35)
        }
        else
        {
            Vec4::new(
                1.0,
                0.26,
                0.0,
                0.0
            ).normalize() * (player_sphere_radius * 1.35)
        };

        let interpolated_model = {
            let mut vec = Vec::with_capacity(1);

            vec.push(PlayersDollCollider {
                position: Vec4::ZERO,
                radius: player_sphere_radius,
                actor_id: Some(id),
                weapon_offset,
                actors_team: team,
            });
            vec
        };

        let interpolated_model_target = KinematicCollider::new(
            PLAYER_MAX_SPEED,
            PLAYER_MAX_ACCEL,
            player_sphere_radius,
            FRICTION_ON_AIR
        );

        let weapon_shooting_point = weapon_offset + FORWARD * (player_sphere_radius * 0.49);

        let input_state = PlayerDollInputState {
            move_forward: false,
            move_backward: false,
            move_right: false,
            move_left: false,
            will_jump: false,
            // player_moving_state: PlayerMovingState::MovingPerpendicularW(0.0),
        };

        PlayerDoll {
            anti_projection_mode_enabled_sound: resources.load(
                crate::embedded_asset!("sounds/anti_projection_mode_enabled.wav"), Retention::Session,
            ),
            holegun_charging_sound: resources.load(
                crate::embedded_asset!("sounds/holegun_charging.wav"), Retention::Session,
            ),
            holegun_shot_sound: resources.load(
                crate::embedded_asset!("sounds/holegun_shot.wav"), Retention::Session,
            ),
            machinegun_shot_sound: resources.load(
                crate::embedded_asset!("sounds/machinegun_shot.wav"), Retention::Session,
            ),
            obstacle_gun_shot_sound: resources.load(
                crate::embedded_asset!("sounds/obstacle_gun_shot.wav"), Retention::Session,
            ),
            player_death_signal_sound: resources.load(
                crate::embedded_asset!("sounds/player_death_signal.wav"), Retention::Session,
            ),
            player_hit_signal_sound: resources.load(
                crate::embedded_asset!("sounds/player_hit_signal.wav"), Retention::Session,
            ),
            player_respawned_sound: resources.load(
                crate::embedded_asset!("sounds/player_respawned.wav"), Retention::Session,
            ),
            scanner_sound_sound: resources.load(
                crate::embedded_asset!("sounds/scanner_sound.wav"), Retention::Session,
            ),
            shotgun_shot_sound: resources.load(
                crate::embedded_asset!("sounds/shotgun_shot.wav"), Retention::Session,
            ),
            shotgun_shot_impact_sound: resources.load(
                crate::embedded_asset!("sounds/shotgun_shot_impact.wav"), Retention::Session,
            ),

            input_state,
            weapon_shooting_point,
            id: Some(id),
            peer_id: id,
            target_transform: transform.clone(),
            transform,
            charging_time: 0.0,
            volume_area: Vec::with_capacity(1),
            is_alive,
            is_enable: is_alive,
            interpolating_model: interpolated_model,
            interpolating_model_target: interpolated_model_target,
            prev_interpolating_model_set_target_time: 0u128,
            need_to_die_slowly: false,
            die_slowly_timer: 0.0,
            holegun_charge_sound: None,
            team,
            radius: player_sphere_radius,
            my_color,
            on_way_to_next_w_level: false,
            w_scanner_enable: false,
            w_scanner_radius: 0.0,
            w_scanner_ring_intensity: 0.0,
            visual_wave: Vec::with_capacity(1),
            player_doll_for_2d_3d_example,
            anti_projection_mode_enabled_timer: 0.0,
        }
    }



    fn die_immediately(&mut self, messenger: &mut Messenger, audio_system: Option<&WorldAudio>) {
        if self.is_alive {

            self.w_scanner_enable = false;
            self.visual_wave.clear();

            self.volume_area.clear();

            self.is_alive = false;
            self.is_enable = false;
            self.need_to_die_slowly = false;

            self.play_die_effects(messenger, audio_system);
        }
    }



    fn play_die_effects(&mut self, messenger: &mut Messenger, audio_system: Option<&WorldAudio>) {
        let players_death_explode = PlayersDeathExplosion::new(
            self.get_transform().get_position(),
            self.team
        );
        
        messenger.send_command(
            Command {
                sender: self.get_id().expect("Player have not ActorID"),
                command_type: CommandType::SpawnActor(
                    Box::new(super::ActorWrapper::PlayersDeathExplosion(players_death_explode))
                )
            }
        );

        if let Some(audio) = audio_system {
            audio.spawn_spatial_sound(
                &self.player_death_signal_sound,
                0.8,
                1.5,
                false,
                true,
                fyrox_sound::source::Status::Playing,
                self.transform.get_position(),
                2.0,
                1.0,
                50.0
            );
            audio.spawn_non_spatial_sound(
                &self.player_death_signal_sound,
                1.0,
                1.3,
                false,
                true,
                fyrox_sound::source::Status::Playing,
            );
        }

        if let Some(handle) = self.holegun_charge_sound.take() {
            if let Some(audio) = audio_system {
                audio.remove_sound(Some(handle));
            }
        }
    }



    fn die_slowly(&mut self, _messenger: &mut Messenger) {
        if self.is_alive {

            self.volume_area.clear();

            self.is_alive = false;
            self.is_enable = true;
            self.need_to_die_slowly = true;
            self.die_slowly_timer = 0.0;
        }
    }



    fn respawn(
        &mut self,
        transform: Transform,
        input_state: PlayerDollInputState,
        velocity: Vec4,
        team: Team,
        physics_system: &PhysicsSystem,
        audio_system: Option<&WorldAudio>,
        messenger: &mut Messenger,
    ) {
        if let Some(audio) = audio_system {
            audio.spawn_spatial_sound(
                &self.player_respawned_sound,
                1.0,
                1.0,
                false,
                true,
                fyrox_sound::source::Status::Playing,
                transform.get_position(),
                1.5,
                1.0,
                50.0
            );
        }
        

        let collider_radius = self.interpolating_model[0].radius;

        let hits = physics_system.sphere_cast_on_dynamic_colliders(
            transform.get_position(),
            collider_radius,
            Some(self.get_id().expect("PlayerDoll have not ActorID"))
        );

        for hit in hits {
            messenger.send_direct_message(
                hit.hit_actors_id.expect("In respawn func in death on resapwn hit have not ActorID"),
                Message {
                    from: self.get_id().expect("Player have not ID in respawn func"),
                    remote_sender: false,
                    message: MessageType::SpecificActorMessage(
                        SpecificActorMessage::PlayerMessage(
                            PlayerMessage::Telefrag
                        )
                    )
                }
            )
        }

        // self.current_w_level_prev_frame = input_state.current_w_level;
        self.team = team;
        self.on_way_to_next_w_level = false;
        self.is_alive = true;
        self.is_enable = true;
        self.transform = transform.clone();
        self.target_transform = transform;
        self.input_state = input_state;
        self.interpolating_model_target.current_velocity = velocity;
        self.w_scanner_enable = false;
        self.w_scanner_radius = 0.0;
        self.w_scanner_ring_intensity = 0.0;
        self.visual_wave.clear();
    }


    fn extrapolate_interpolatating_model_target(&mut self, delta: f32, _audio_system: Option<&WorldAudio>)
    {
        let movement_vec = if self.player_doll_for_2d_3d_example
        {
            let mut movement_vec = Vec4::ZERO;

            if self.input_state.move_right {
                movement_vec += FORWARD;
            }
        
            if self.input_state.move_left {
                movement_vec += BACKWARD;
            }
        
            if let Some(vec) = movement_vec.try_normalize() {
                movement_vec = vec;
            }
        
            movement_vec.y = 0.0;
            movement_vec.w = 0.0;
        
            match movement_vec.try_normalize()
            {
                Some(vec) => movement_vec = vec,
                None => movement_vec = Vec4::ZERO,
            }
        
            // lock player on w axis 
            let w_dif = -self.target_transform.get_position().w;
            self.interpolating_model_target.current_velocity.w = (w_dif*1.5).clamp(
                -GRAVITY_W_SPEED*25.0,
                GRAVITY_W_SPEED*25.0
            );
        
            self.interpolating_model_target.add_force(Vec4::NEG_X * GRAVITY_W_SPEED * delta);
        
            self.interpolating_model_target.add_force(DOWN * GRAVITY_Y_SPEED * delta);

            movement_vec
        }
        else
        {
            let mut movement_vec = Vec4::ZERO;
        
            if self.input_state.move_forward { 
                movement_vec += FORWARD;
            }

            if self.input_state.move_backward {
                movement_vec += BACKWARD;
            }

            if self.input_state.move_right {
                movement_vec += RIGHT
            }

            if self.input_state.move_left {
                movement_vec += LEFT;
            }

            if self.input_state.will_jump {

                if self.interpolating_model_target.is_on_y_ground {
                    self.interpolating_model_target.add_force(UP * JUMP_Y_SPEED);

                    self.input_state.will_jump = false;
                }
            }

            movement_vec = self.target_transform.get_rotation() * movement_vec;

            movement_vec.y = 0.0;
            movement_vec.w = 0.0;

            match movement_vec.try_normalize()
            {
                Some(vec) => movement_vec = vec,
                None => movement_vec = Vec4::ZERO,
            }

            self.interpolating_model_target.add_force(DOWN * GRAVITY_Y_SPEED * delta);

            self.interpolating_model_target.add_force(W_DOWN * GRAVITY_W_SPEED * delta);

            movement_vec
        };
        

        if self.interpolating_model_target.is_on_y_ground {
            self.interpolating_model_target.set_wish_direction(
                movement_vec,
                1.0
            );
        } else {
            self.interpolating_model_target.set_wish_direction(
                movement_vec,
                AIR_SPEED_MULT
            );
        }

        self.interpolating_model_target.set_friction_on_air(
            FRICTION_ON_AIR
        );
    }


    fn interpolate_model(&mut self, delta: f32)
    {
        let dist = self.target_transform.get_position() - self.transform.get_position();

        self.transform.set_position(self.transform.get_position() + dist * (18_f32*delta));
        // self.transform.set_position(self.target_transform.get_position());
    }

    fn process_player_doll_w_scanner(
        &mut self,
        delta: f32,
    )
    {   
        if self.w_scanner_enable {
            self.w_scanner_radius += delta * W_SCANNER_EXPANDING_SPEED;

            self.w_scanner_ring_intensity = {
                let mut intensity = W_SCANNER_MAX_RADIUS - self.w_scanner_radius;
        
                intensity /= W_SCANNER_MAX_RADIUS/3.0;
        
                intensity.clamp(0.0, 1.0)
            };
    
            self.visual_wave[0].radius = self.w_scanner_radius;
    
            self.visual_wave[0].color = match self.team
            {
                Team::Blue => {
                    BLUE_SCANNER_WAVE_COLOR * self.w_scanner_ring_intensity
                },
                Team::Red =>
                {
                    RED_SCANNER_WAVE_COLOR * self.w_scanner_ring_intensity
                }
            };
    
            if self.w_scanner_radius >= W_SCANNER_MAX_RADIUS {
    
                self.visual_wave.clear();
    
                self.w_scanner_enable = false;
            }
        }

        self.anti_projection_mode_enabled_timer -= delta;

        self.anti_projection_mode_enabled_timer = {
            self.anti_projection_mode_enabled_timer.max(0.0)
        };
    }
}



impl Actor for PlayerDoll {
    fn on_added_to_world(&mut self, world: &mut WorldContext, _: &mut EngineSharedSystems) {
        let available = FlagMessage::CarrierAvailable(self.peer_id).from_actor(self.id.expect("PlayerDoll has no ActorID"));
        world.messenger.send_broadcast_message(available);
    }

    fn recieve_message(
        &mut self,
        message: &Message,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    ) {
        let physics_system = world.physics;
        let messenger = &mut *world.messenger;
        let audio_system = world.audio.as_deref();

        let from = message.from;

        let message = &message.message;
        
        match message {
            MessageType::CommonActorsMessages(message) => {
                match message {
                    CommonActorsMessage::SetTransform(transform) => {
                        self.transform = transform.clone();
                    },
                    CommonActorsMessage::Enable(switch) => {
                        self.is_enable = *switch;
                    },

                    CommonActorsMessage::IncrementPosition(increment) => {
                        self.transform.increment_position(*increment);
                    },
                    CommonActorsMessage::IWasChangedMyId(_new_id) => {}
                    CommonActorsMessage::ClientDisconnectedFromGameServer =>
                    {
                        messenger.send_command(
                            Command {
                                sender: self.get_id().expect("Player Doll have not ActorID"),
                                command_type: CommandType::RemoveActor(
                                    self.get_id().expect("Player Doll have not ActorID")
                                )
                            }
                        );
                    }
                }
            }
            MessageType::PhysicsMessages(message) => {
                match message {
                    _ => {}
                }
            },
            MessageType::SpecificActorMessage(message) => {
                match message
                {
                    SpecificActorMessage::MoverW(message) =>
                    {
                        match message {
                            MoverWMessage::Rotate(_,_,_) =>
                            {
                                
                            }
                        }
                    }

                    SpecificActorMessage::SessionControllerMessage(message) =>
                    {
                        match message
                        {
                            SessionControllerMessage::JoinedToSession(_,_,_,_,_,_) =>
                            {
                                self.prev_interpolating_model_set_target_time = 0u128;
                            }

                            SessionControllerMessage::NewSessionStarted(_) =>
                            {
                                // self.prev_interpolating_model_set_target_time = 0u128;
                            }

                            SessionControllerMessage::TeamWin(team) =>
                            {
                                if self.team == *team
                                {
                                    match team
                                    {
                                        Team::Red =>
                                        {
                                            effects::spawn_wave(
                                                messenger,
                                                self.transform.get_position(),
                                                vec![
                                                    0.0,
                                                    12.0,
                                                ],
                                                vec![
                                                    self.my_color,
                                                    Vec3::ZERO
                                                ],
                                                vec![
                                                    1.5,
                                                ]
                                            );
                                        }
                                        Team::Blue =>
                                        {
                                            effects::spawn_wave(
                                                messenger,
                                                self.transform.get_position(),
                                                vec![
                                                    0.0,
                                                    12.0,
                                                ],
                                                vec![
                                                    self.my_color,
                                                    Vec3::ZERO
                                                ],
                                                vec![
                                                    1.5,
                                                ]
                                            );
                                        }
                                    }
                                }
                            }

                            _ => {}
                        }
                    }

                    SpecificActorMessage::PlayerMessage(message) => 
                    {
                        match message
                        {
                            PlayerMessage::AntiProjectionModeTurnedOn =>
                            {
                                self.anti_projection_mode_enabled_timer = main_player::ANTI_PROJECTION_MODE_DURATION;

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.anti_projection_mode_enabled_sound,
                                        0.68,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }
                            }

                            PlayerMessage::YouWasScanned => {},

                            PlayerMessage::GiveMeDataForProjection => {
                                messenger.send_direct_message(
                                    from,
                                    Message {
                                        from: self.get_id().expect("Player Doll have not ActorID"),
                                        remote_sender: false,
                                        message: MessageType::SpecificActorMessage(
                                            SpecificActorMessage::PlayerMessage(
                                                PlayerMessage::DataForProjection(
                                                    self.transform.get_position(),
                                                    PLAYER_COLLIDER_RADIUS,
                                                    self.anti_projection_mode_enabled_timer > 0.0,
                                                    self.is_alive,
                                                )
                                            )
                                        )
                                    }
                                );
                            }

                            PlayerMessage::DataForProjection(_,_,_,_) => {}

                            PlayerMessage::Telefrag =>
                            {
                                self.die_immediately(messenger, audio_system);

                                send_to_session_controller(
                                    messenger,
                                    self.id.expect("Player's Doll have not Actor's ID"),
                                    SessionControllerMessage::SendToPlayer(
                                        NetMessageToPlayer::RemoteDirectMessage(
                                            self.id.expect("Player's Doll have not Actor's ID"),
                                            RemoteMessage::DieImmediately
                                        ),
                                        self.id.unwrap(),
                                        Reliability::Reliable,
                                    ),
                                )
                            }

                            PlayerMessage::DieImmediately =>
                            {
                                self.die_immediately(messenger, audio_system);
                            }

                            PlayerMessage::DieSlowly =>
                            {
                                self.die_slowly(messenger);
                            }

                            PlayerMessage::GetDamageAndForce(
                                damage,
                                force,
                                impact_pos,
                                team,
                                damage_dealer_id,
                            ) =>
                            {
                                if *team != self.team && *damage > 0
                                {
                                    send_to_session_controller(
                                        messenger,
                                        self.id.expect("Player's Doll have not Actor's ID"),
                                        SessionControllerMessage::SendToPlayer(
                                            NetMessageToPlayer::RemoteDirectMessage(
                                                self.id.expect("Player's Doll have not Actor's ID"),
                                                RemoteMessage::DealDamageAndForce(
                                                    *damage,
                                                    force.to_array(),
                                                    impact_pos.to_array(),
                                                    *team
                                                )
                                            ),
                                            self.id.unwrap(),
                                            Reliability::Reliable,
                                        ),
                                    );
    
                                    messenger.send_command(Command {
                                        sender: 0u128,
                                        command_type: CommandType::SpawnActor(
                                            Box::new(ActorWrapper::ShootingImpact(
                                                ShootingImpact::new(*impact_pos, *damage)
                                            ))
                                        )
                                    });
    
                                    messenger.send_direct_message(
                                        *damage_dealer_id,
                                        Message {
                                            from: self.get_id().expect("Player Doll have not ActorID"),
                                            remote_sender: false,
                                            message: MessageType::SpecificActorMessage(
                                                SpecificActorMessage::PlayersDollMessage(
                                                    PlayersDollMessage::YouHitedMe(
                                                        *damage,
                                                        self.transform.get_position(),
                                                        self.radius
                                                    )
                                                )
                                            )
                                        }
                                    );
                                    
                                    if let Some(audio) = audio_system {
                                        audio.spawn_non_spatial_sound(
                                            &self.player_hit_signal_sound,
                                            0.14.lerp(0.22, (*damage as f32 / PLAYER_MAX_HP as f32).clamp(0.0, 1.0)),
                                            1.0,
                                            false,
                                            true,
                                            fyrox_sound::source::Status::Playing
                                        );
                                    }
                                }
                            }

                            PlayerMessage::SetNewTeam(team) =>
                            {
                                self.team = *team;
                            }

                            PlayerMessage::ChangeYourId(_) => {}

                            PlayerMessage::NewPeerConnected(_) => {}
                        }
                    },

                    SpecificActorMessage::PlayersDollMessage(message) =>
                    {
                        match message
                        {
                            PlayersDollMessage::ScannerTurnedOn =>
                            {
                                self.w_scanner_enable = true;
                
                                self.w_scanner_radius = PLAYER_COLLIDER_RADIUS + 0.1;

                                self.visual_wave.push(
                                    VisualWave {
                                        translation: Vec4::ZERO,
                                        radius: 0.001,
                                        color: match self.team {
                                            Team::Blue => BLUE_SCANNER_WAVE_COLOR,
                                            Team::Red => RED_SCANNER_WAVE_COLOR,
                                        }
                                    }
                                );

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.scanner_sound_sound,
                                        0.7,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }
                            },

                            PlayersDollMessage::SpawnShotgunShot(
                                start_pos,
                                shot_dir ,
                                rng_seed,
                                damage_dealer_id,
                                damage_dealer_team,
                            ) =>
                            {
                                let shooted_from = self.transform.get_position() + self.transform.get_rotation() * self.weapon_shooting_point;
                        
                                let shotgun_shot_source = ShotgunShotSource::new(
                &self.shotgun_shot_sound,
                &self.shotgun_shot_impact_sound,
                                    *start_pos,
                                    shooted_from,
                                    *shot_dir,
                                    *rng_seed,
                                    true,
                                    *damage_dealer_id,
                                    *damage_dealer_team,
                                    1.25,
                                    false,
                                    messenger,
                                    physics_system,
                                    audio_system,
                                );

                                messenger.send_command(Command {
                                    sender: 0u128,
                                    command_type: CommandType::SpawnActor(
                                        Box::new(ActorWrapper::ShotgunShotSource(shotgun_shot_source))
                                    )
                                })
                            },

                            PlayersDollMessage::YouHitedMe(_,_,_) => {}

                            PlayersDollMessage::SetInterploatedModelTargetState(
                                transform,
                                input,
                                velocity,
                                time,
                            ) =>
                            {
                                if self.prev_interpolating_model_set_target_time < *time
                                {
                                    self.prev_interpolating_model_set_target_time = *time;
                                    self.transform.set_rotation(transform.get_rotation());
                                    self.target_transform = transform.clone();
                                    self.input_state = input.clone();
                                    self.interpolating_model_target.current_velocity = *velocity;
                                    self.interpolating_model_target.forces.clear();
                                }
                            }

                            PlayersDollMessage::HoleGunStartCharging =>
                            {
                                if self.volume_area.is_empty() {

                                    let color = match self.team {
                                        Team::Red => HOLE_GUN_RED_COLOR,
                                        Team::Blue => HOLE_GUN_BLUE_COLOR,
                                    };

                                    let volume_area = VolumeArea::SphericalVolumeArea(
                                        SphericalVolumeArea {
                                            color,
                                            translation: self.transform.get_rotation() * self.weapon_shooting_point,
                                            radius: 0.1 * VISUAL_FIRE_SHPERE_MULT,
                                        }
                                    );
                    
                                    self.volume_area.push(volume_area);

                                    self.holegun_charge_sound = audio_system.and_then(|audio| audio.spawn_spatial_sound(
                                        &self.holegun_charging_sound,
                                        0.08,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    ));

                                }
                            }

                            PlayersDollMessage::Respawn(
                                transform,
                                input_state,
                                velocity,
                                team,
                            ) =>
                            {
                                self.respawn(
                                    *transform,
                                    input_state.clone(),
                                    *velocity,
                                    *team,
                                    physics_system,
                                    audio_system,
                                    messenger
                                );
                            }

                            PlayersDollMessage::SpawnHoleGunShotActor(
                                position,
                                radius,
                                color,
                                charging_volume_area
                            ) =>
                            {
                                self.volume_area.clear();
                                self.charging_time = 0.0;

                                if let Some(handle) = self.holegun_charge_sound.take() {
                                    if let Some(audio) = audio_system {
                                        audio.remove_sound(Some(handle));
                                    }
                                }

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.holegun_shot_sound,
                                        0.08,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }

                                let shooted_from = self.transform.get_position() + self.transform.get_rotation() * self.weapon_shooting_point;

                                let charging_volume_area = VolumeArea::SphericalVolumeArea(
                                    SphericalVolumeArea {
                                        translation: shooted_from,
                                        radius: (charging_volume_area + 0.05) *VISUAL_FIRE_SHPERE_MULT,
                                        color: *color,
                                    }
                                );
    
                                let holegun_shot = HoleGunShot::new(
                                    *position,
                                    shooted_from,
                                    *radius,
                                    *color,
                                    charging_volume_area,
                                    VISUAL_BEAM_MULT,
                                );
    
                                let actor = ActorWrapper::HoleGunShot(holegun_shot);
    
                                messenger.send_command(Command {
                                    sender: 0u128,
                                    command_type: CommandType::SpawnActor(Box::new(actor))
                                })
                            },

                            PlayersDollMessage::SpawnObstacleGunShotActor(
                                position,
                                radius,
                                color,
                                charging_volume_area
                            ) =>
                            {
                                self.volume_area.clear();
                                self.charging_time = 0.0;

                                if let Some(handle) = self.holegun_charge_sound.take() {
                                    if let Some(audio) = audio_system {
                                        audio.remove_sound(Some(handle));
                                    }
                                }

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.obstacle_gun_shot_sound,
                                        0.9,
                                        0.9,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }

                                let shooted_from = self.transform.get_position() + self.transform.get_rotation() * self.weapon_shooting_point;

                                let charging_volume_area = VolumeArea::SphericalVolumeArea(
                                    SphericalVolumeArea {
                                        translation: shooted_from,
                                        radius: (charging_volume_area + 0.05) *VISUAL_FIRE_SHPERE_MULT,
                                        color: *color,
                                    }
                                );
    
                                let obstacle_gun_shot = ObstaclesGunShot::new(
                                    *position,
                                    shooted_from,
                                    *radius,
                                    *color,
                                    charging_volume_area,
                                    VISUAL_BEAM_MULT,
                                );
    
                                let actor = ActorWrapper::ObstaclesGunShot(obstacle_gun_shot);
    
                                messenger.send_command(Command {
                                    sender: 0u128,
                                    command_type: CommandType::SpawnActor(Box::new(actor))
                                })
                            },

                            PlayersDollMessage::SpawHoleGunMissActor(
                                position,
                                radius,
                                color,
                                charging_volume_area
                            ) =>
                            {
                                self.volume_area.clear();
                                self.charging_time = 0.0;

                                if let Some(handle) = self.holegun_charge_sound.take() {
                                    if let Some(audio) = audio_system {
                                        audio.remove_sound(Some(handle));
                                    }
                                }

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.holegun_shot_sound,
                                        0.08,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }

                                let shooted_from = self.transform.get_position() + self.transform.get_rotation() * self.weapon_shooting_point;

                                let charging_volume_area = VolumeArea::SphericalVolumeArea(
                                    SphericalVolumeArea {
                                        translation: shooted_from,
                                        radius: (charging_volume_area + 0.05) *VISUAL_FIRE_SHPERE_MULT,
                                        color: *color,
                                    }
                                );

                                let holegun_miss = HoleGunMiss::new(
                                    *position,
                                    shooted_from,
                                    *radius,
                                    *color,
                                    charging_volume_area,
                                    VISUAL_BEAM_MULT,
                                );

                                let actor = ActorWrapper::HoleGunMiss(holegun_miss);

                                messenger.send_command(Command {
                                    sender: 0u128,
                                    command_type: CommandType::SpawnActor(Box::new(actor))
                                })
                            },

                            PlayersDollMessage::SpawnMachineGunShot(position, it_is_miss) => {
                                let shooted_from = self.transform.get_position() + self.transform.get_rotation() * self.weapon_shooting_point;

                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.machinegun_shot_sound,
                                        0.17,
                                        1.0,
                                        false,
                                        true,
                                        fyrox_sound::source::Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        50.0
                                    );
                                }

                                let machinegun_shot = MachinegunShot::new(
                                    *position,
                                    shooted_from,
                                    7.0,
                                    6.0,
                                    *it_is_miss,
                                );

                                let actor = ActorWrapper::MachinegunShot(machinegun_shot);

                                messenger.send_command(Command {
                                    sender: 0u128,
                                    command_type: CommandType::SpawnActor(Box::new(actor))
                                })
                            }

                            PlayersDollMessage::SetNewTeamAndPosition(
                                team,
                                is_alive,
                                transform,
                                input,
                                velocity,
                                time,
                            ) =>
                            {
                                self.is_enable = *is_alive;
                                self.is_alive = *is_alive;
                                self.team = *team;
                                self.prev_interpolating_model_set_target_time = *time;
                                self.transform = *transform;
                                self.target_transform = *transform;
                                self.input_state = input.clone();
                                self.interpolating_model_target.current_velocity = *velocity;
                                self.interpolating_model_target.forces.clear();
                            }
                        }
                    }

                    SpecificActorMessage::FlagMessage(message) =>
                    {
                        match message
                        {
                            FlagMessage::FindCarrier(peer) if self.peer_id == *peer =>
                            {
                                let available = FlagMessage::CarrierAvailable(*peer).from_actor(self.id.expect("Player has no ActorID"));
                                messenger.send_direct_message(from, available);
                            }
                            FlagMessage::GiveMeTargetPosition =>
                            {
                                messenger.send_direct_message(
                                    from,
                                    Message {
                                        from: self.id.expect("PlayerDoll have not ActorID"),
                                        remote_sender: false,
                                        message: MessageType::SpecificActorMessage(
                                            SpecificActorMessage::FlagMessage(
                                                FlagMessage::SetTargetPosition(
                                                    self.transform.get_position() +
                                                    Vec4::new(0.0, self.radius * 2.0, 0.0, 0.0)
                                                )
                                            )
                                        )
                                    }
                                );
                            }
                            _ => {}
                        }
                    }

                    SpecificActorMessage::FlagBaseMessage(_) => {}

                    SpecificActorMessage::MoveWBonusSpotMessage(_) => {}


                    _ => {}
                }

            }  
        }
    }


    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.transform
    }


    fn get_transform(&self) -> &Transform {
        &self.transform
    }


    fn set_id(&mut self, id: ActorID) {
        self.id = Some(id);
    }


    fn get_id(&self) -> Option<ActorID> {
        self.id
    }

    fn get_physical_element(&mut self) -> Option<PhysicalElement<'_>> {
        if self.is_enable {
            Some(
                PhysicalElement {
                    id: self.get_id().expect("Actor have not ActorID"),
                    transform: &mut self.transform,
                    kinematic_collider: Some((&mut self.interpolating_model_target, Some(&mut self.target_transform))),
                    static_colliders: None,
                    dynamic_colliders: Some((&mut self.interpolating_model, self.team)),
                    static_objects: None,
                    area: None,
                }
            )
        } else {
            None
        }
    }

    fn get_visual_element(&self) -> Option<VisualElement<'_>> {
        if self.is_enable {
            Some(
                VisualElement {
                    transform: &self.transform,
                    static_objects: None,
                    coloring_areas: None,
                    volume_areas: Some(&self.volume_area),
                    waves: Some(&self.visual_wave),
                    player: Some((&self.interpolating_model[0], self.team)),
                    child_visual_elem: None,
                }
            )
        } else {
            None
        }
    }

    fn tick(
        &mut self,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    ) {
        let delta = world.time.delta();
        let messenger = &mut *world.messenger;
        let audio_system = world.audio.as_deref();

        if self.is_alive {

            self.process_player_doll_w_scanner(delta);

            if let Some(handle) = &self.holegun_charge_sound {
                if let Some(audio) = audio_system {
                    audio.sound_set_position(
                        Some(*handle),
                        self.transform.get_position()
                    );
                }
            }
            
            if !self.volume_area.is_empty() {
    
                self.charging_time += delta * 1.6;

                let mut clear = false;

                match &mut self.volume_area[0] {
    
                    VolumeArea::SphericalVolumeArea(area) => {
                        if self.charging_time < 4.4 {
                            area.radius = self.charging_time * 0.07 * VISUAL_FIRE_SHPERE_MULT;
                            area.translation = self.transform.get_rotation() * self.weapon_shooting_point;
                        }
                        else
                        {
                            clear = true;
                        }
                    }
                    _ => {
                        panic!("charging volume area in PlayersDoll is not SphericalVolumeArea")
                    }
                }

                if clear
                {
                    self.volume_area.clear();
                }
            }

            self.extrapolate_interpolatating_model_target(delta, audio_system);

            self.interpolate_model(delta);

        } else {
            if self.need_to_die_slowly {
                self.die_slowly_timer += delta;

                if self.die_slowly_timer >= TIME_TO_DIE_SLOWLY {
                    self.is_enable = false;
                    self.need_to_die_slowly = false;
                    self.play_die_effects(messenger, audio_system);
                }
            }
        }

    }
}


