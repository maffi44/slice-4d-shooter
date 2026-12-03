// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::actor::hud::{HudPart, HudView};
use crate::engine::world::audio::WorldAudio;
use crate::engine::shared_systems::resources::{ResourceLoader, Retention};
use fyrox_sound::buffer::SoundBufferResource;
use crate::actor::session_controller::send_to_session_controller;
use crate::actor::session_controller::SessionControllerMessage;
use crate::engine::shared_systems::net::Reliability;

use crate::engine::world::audio::SoundHandle;
use glam::{Vec3, Vec4};

use crate::{
    actor::{
        device::{
            Device,
            DeviceType,
        },
        holegun_miss::HoleGunMiss,
        holegun_shot::HoleGunShot,
        main_player::{
            player_inner_state::PlayerInnerState,
            PlayerMessage, PlayerScreenEffects,
        },
        ActorID,
        ActorWrapper,
        Message,
        MessageType,
        SpecificActorMessage
    },
    engine::{
        world::messenger::{
            Command,
            CommandType,
            Messenger,
        },
        shared_systems::input::ActionsFrameState,
        world::physics::PhysicsSystem,
        shared_systems::render::ChildVisualElement,

        world::static_object::{
            SphericalVolumeArea,
            VolumeArea
        }
    },
    engine::transform::{Transform, FORWARD}
};

use net_protocol::gameplay::{
    NetMessageToPlayer, RemoteMessage, Team
};

pub struct HoleGun {
    holegun_charging_sound: SoundBufferResource,
    holegun_shot_sound: SoundBufferResource,

    shooted_on_this_charge: bool,
    is_charging: bool,
    // color: Vec3,
    shooted_from_pivot_point_dir: Vec4,
    charging_sound: Option<SoundHandle>,

    energy: f32,
    current_shot_charging_energy: f32,

    energy_gun_hole_size_mult: f32, 
    energy_gun_add_force_mult: f32, 
    energy_gun_damage_mult: f32, 
    energy_gun_restoring_speed: f32,

    visual_element: ChildVisualElement,
}

pub const HOLE_GUN_BLUE_COLOR: Vec3 = Vec3::new(0.05, 0.6, 1.6);
pub const HOLE_GUN_RED_COLOR: Vec3 = Vec3::new(2.1, 0.45, 0.05);
pub const CHARGING_COEF: f32 = 0.7;
pub const MAX_CHARGING_TIME: f32 = 3.4;

pub const MAX_ENERGY: f32 = 60.0;
pub const ENERGY_DECREASING_SPEED: f32 = 20.0;
pub const ENERGY_SHOT_COST: f32 = 9.0;

impl HoleGun {
    pub fn new(
        resources: &mut ResourceLoader,
        energy_gun_hole_size_mult: f32, 
        energy_gun_add_force_mult: f32, 
        energy_gun_damage_mult: f32, 
        energy_gun_restoring_speed: f32,
        shooted_from_pivot_point_dir: Vec4,
    ) -> Self {

        let visual_element = ChildVisualElement
        {
            static_objects: None,
            coloring_areas: None,
            volume_areas: Some(Vec::with_capacity(1)),
            waves: None,
            player: None,
        };

        HoleGun {
            holegun_charging_sound: resources.load(
                crate::embedded_asset!("sounds/holegun_charging.wav"), Retention::Session,
            ),
            holegun_shot_sound: resources.load(
                crate::embedded_asset!("sounds/holegun_shot.wav"), Retention::Session,
            ),

            shooted_on_this_charge: false,
            // color,
            shooted_from_pivot_point_dir,
            is_charging: false,
            charging_sound: None,

            energy: 100.0,
            current_shot_charging_energy: 0.0,

            energy_gun_hole_size_mult, 
            energy_gun_add_force_mult, 
            energy_gun_damage_mult, 
            energy_gun_restoring_speed,

            visual_element,
        }
    }

    fn shoot(
        &mut self,
        player_id: ActorID,
        player: &mut PlayerInnerState,
        physic_system: &PhysicsSystem,
        audio_system: Option<&WorldAudio>,
        messenger: &mut Messenger,
        _screen_effects: &mut PlayerScreenEffects,
        charging_energy: f32,
        color: Vec3,
    ) {
        player.crosshair_target_size += 1.0;

        if let Some(audio) = audio_system {
            audio.remove_sound(
                self.charging_sound.take()
            );
        }

        let volume_area = self
            .visual_element
            .volume_areas
            .as_mut()
            .expect("Hole gun have not bolume areas in visual element")
            .pop().expect("Hole Gun doesn't have volume area on shoot");
        
        if let Some(audio) = audio_system {
            audio.spawn_non_spatial_sound(
                &self.holegun_shot_sound,
                (charging_energy*0.9/ (MAX_CHARGING_TIME*2.0)).powf(1.6).clamp(0.1, 0.44),
            ((MAX_CHARGING_TIME*0.13+1.0) - charging_energy*0.5*0.2) as f64,
                false,
                true,
                fyrox_sound::source::Status::Playing,
            );
        }

        let from = player.get_eyes_position();
                
        let direction = player.transform.get_rotation() * FORWARD;
    
        let weapon_offset = {
            player.get_eyes_offset() +
            (player.transform.get_rotation() *
            (self.shooted_from_pivot_point_dir.normalize() * player.collider.get_collider_radius()))
        };
        
        let volume_area_radius = match &volume_area {
            VolumeArea::SphericalVolumeArea(area) => {
                area.radius
            },
            _ => {panic!("Charging volume area in holegun is not SphericalVolumeArea")}
        };

        let hit = physic_system.ray_cast(from, direction, 700.0, Some(player_id));

        if let Some(hit) = hit {

            let position = hit.hit_point;
            let shooted_from = player.transform.get_position() + weapon_offset;
            let radius = charging_energy*CHARGING_COEF*0.87;

            let hited_players = physic_system.sphere_cast_on_dynamic_colliders(
                position,
                radius,
                None,
            );

            for hit in hited_players {

                if let Some(hited_id) = hit.hit_actors_id
                {
                    if let Some(hited_team) = hit.hit_actors_team
                    {
                        if hited_team != player.team
                        {                            
                            let dist_to_hited_point = {
                                hit.hit_point.distance(position)
                            };
            
                            let damage = ((radius * 54.0) / (1.0 + dist_to_hited_point*0.3)) * 
                                self.energy_gun_damage_mult;
            
                            let force = (hit.hit_normal * damage / -4.5) *
                                self.energy_gun_add_force_mult;
            
                            messenger.send_direct_message(
                                hited_id,
                                Message {
                                    from: player_id,
                                    remote_sender: false,
                                    message: MessageType::SpecificActorMessage(
                                        SpecificActorMessage::PlayerMessage(
                                            PlayerMessage::GetDamageAndForce(
                                                damage as u32,
                                                force,
                                                hit.hit_point,
                                                player.team,
                                                player_id,
                                            )
                                        )
                                    )
                                }
                            );
                        }
                    }
                }
            }

            let hole = HoleGunShot::new(
                position,
                shooted_from,
                radius.abs(),
                color,
                volume_area,
                1.0,
            );
    
            messenger.send_command(
                Command {
                    sender: player_id,
                    command_type: CommandType::SpawnActor(
                        Box::new(ActorWrapper::HoleGunShot(hole))
                    )
                }
            );

            send_to_session_controller(
                messenger,
                player_id,
                SessionControllerMessage::SendToPlayers(
                    NetMessageToPlayer::RemoteDirectMessage(
                        player_id,
                        RemoteMessage::SpawnHoleGunShotActor(
                            position.to_array(),
                            shooted_from.to_array(),
                            radius.abs(),//*base_coef,
                            color.to_array(),
                            volume_area_radius.abs(),
                        )
                    ),
                    Reliability::Reliable,
                ),
            )

        } else {
            let position_local = from + (direction * 17.0);
            let position_remote = from + (direction * 1500.0);
            let shooted_from = player.transform.get_position() + weapon_offset;
            let radius = charging_energy*CHARGING_COEF;

            let miss = HoleGunMiss::new(
                position_local,
                shooted_from,
                radius.abs(),
                color,
                volume_area,
                1.0,
            );

            messenger.send_command(
                Command {
                    sender: player_id,
                    command_type: CommandType::SpawnActor(
                        Box::new(ActorWrapper::HoleGunMiss(miss))
                    )
                }
            );

            send_to_session_controller(
                messenger,
                player_id,
                SessionControllerMessage::SendToPlayers(
                    NetMessageToPlayer::RemoteDirectMessage(
                        player_id,
                        RemoteMessage::SpawHoleGunMissActor(
                            position_remote.to_array(),
                            shooted_from.to_array(),
                            radius.abs(),
                            color.to_array(),
                            volume_area_radius.abs(),
                        )
                    ),
                    Reliability::Reliable,
                ),
            )
        }
    }
}


impl Device for HoleGun {
    fn get_device_type(&self) -> DeviceType {
        DeviceType::Gun
    }

    fn get_visual_element<'a>(&'a self, _transform: &'a Transform) -> Option<&'a ChildVisualElement> {
        Some(
            &self.visual_element
        )
    }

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

    fn process_input(
        &mut self,
        player_id: ActorID,
        player: &mut PlayerInnerState,
        screen_effects: &mut PlayerScreenEffects,
        input: &ActionsFrameState,
        physic_system: &PhysicsSystem,
        audio_system: Option<&WorldAudio>,
        ui_system: &mut Option<HudView>,
        messenger: &mut Messenger,
        delta: f32,
    )
    {
        let color = match player.team {
            Team::Red => HOLE_GUN_RED_COLOR,
            Team::Blue => HOLE_GUN_BLUE_COLOR,
        };

        if input.first_mouse.is_action_pressed() {

            if self.energy < ENERGY_SHOT_COST {

                self.energy += delta*self.energy_gun_restoring_speed;
                self.energy = self.energy.clamp(0.0, MAX_ENERGY);

            } else {

                if !self.is_charging {
                    self.is_charging = true;
                    
                    // start charging

                    self.charging_sound = audio_system.and_then(|audio| audio.spawn_non_spatial_sound(
                        &self.holegun_charging_sound,
                        0.38,
                        1.2,
                        false,
                        true,
                        fyrox_sound::source::Status::Playing
                    ));

    
                    let shooted_from_offset = {
                        (player.get_eyes_offset()) +
                        (player.transform.get_rotation() *
                        (self.shooted_from_pivot_point_dir.normalize() * player.collider.get_collider_radius()))
                    };
    
                    let volume_area = VolumeArea::SphericalVolumeArea(
                        SphericalVolumeArea {
                            color: color,
                            translation: shooted_from_offset,
                            radius: 0.05,
                        }
                    );
    
                    self
                        .visual_element
                        .volume_areas
                        .as_mut()
                        .expect("Hole gun have not bolume areas in visual element")
                        .push(volume_area);

                    send_to_session_controller(
                        messenger,
                        player_id,
                        SessionControllerMessage::SendToPlayers(
                            NetMessageToPlayer::RemoteDirectMessage(
                                player_id,
                                RemoteMessage::HoleGunStartCharging
                            ),
                            Reliability::Reliable,
                        ),
                    )
                }

                self.energy -= delta * ENERGY_DECREASING_SPEED;

                self.energy = self.energy.clamp(0.0, MAX_ENERGY);
                
                self.current_shot_charging_energy += (delta*ENERGY_DECREASING_SPEED).min(self.energy);


                // audio_system.sound_set_pitch_and_gain(
                //     self.charging_sound.expect("Holegun have not charging sound on charging"),
                //     1.3 + (self.charging_time*0.5) as f64,
                //     0.4 + (self.charging_time*0.13),
                // );
                
                match &mut self
                    .visual_element
                    .volume_areas
                    .as_mut()
                    .expect("Hole gun have not bolume areas in visual element")
                    [0]
                {
                    
                    VolumeArea::SphericalVolumeArea(area) => {
                        let shooted_from_offset = {
                            (player.get_eyes_offset()) +
                            (player.transform.get_rotation() *
                            (self.shooted_from_pivot_point_dir.normalize() * player.collider.get_collider_radius()))
                        };

                        area.radius = self.current_shot_charging_energy * 0.003;
                        area.translation = shooted_from_offset;
                    }
                    _ => {
                        panic!("charging volume area in HoleGun is not SphericalVolumeArea")
                    }
                }
    
                if self.energy < ENERGY_SHOT_COST+ENERGY_DECREASING_SPEED*delta &&
                    self.energy > ENERGY_SHOT_COST-ENERGY_DECREASING_SPEED*delta
                {
    
                    self.shooted_on_this_charge = true;
                    
                    self.shoot(
                        player_id,
                        player,
                        physic_system,
                        audio_system,
                        messenger,
                        screen_effects,
                        self.current_shot_charging_energy*self.energy_gun_hole_size_mult+ENERGY_SHOT_COST*0.04,
                        color,
                    );
    
                    self.current_shot_charging_energy = 0.0;
                    self.energy = 0.0;
                    
                    self.is_charging = false;

                }


            }

        } else {

            self.shooted_on_this_charge = false;

            if self.is_charging {

                if self.current_shot_charging_energy > 0.0 && self.energy >= ENERGY_SHOT_COST
                {
                    self.shoot(
                        player_id,
                        player,
                        physic_system,
                        audio_system,
                        messenger,
                        screen_effects,
                        self.current_shot_charging_energy*self.energy_gun_hole_size_mult+ENERGY_SHOT_COST*0.04,
                        color,
                    );
    
                    self.current_shot_charging_energy = 0.0;
                    self.energy -= ENERGY_SHOT_COST;
                    self.energy = self.energy.clamp(0.0, MAX_ENERGY);
                    
                } else {

                    if let Some(audio) = audio_system {
                        audio.remove_sound(
                            self.charging_sound.take()
                        );
                    }
            
                    let _volume_area = self
                        .visual_element
                        .volume_areas
                        .as_mut()
                        .expect("Hole gun have not bolume areas in visual element")
                        .pop()
                        .expect("Hole Gun doesn't have volume area on shoot");

                    self.current_shot_charging_energy = 0.0;

                }

                self.is_charging = false;
            }

            self.energy += delta*self.energy_gun_restoring_speed;

            self.energy = self.energy.clamp(0.0, MAX_ENERGY);
        }

        if let Some(ui_system) = ui_system {
            let bar = match player.team {
                Team::Red => ui_system.part(HudPart::EnergyGunBarRed),
                Team::Blue => ui_system.part(HudPart::EnergyGunBarBlue),
            };

            bar.set_bar_value(self.energy / MAX_ENERGY);
        }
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
            delta: f32,
        ) {
            self.energy += delta*self.energy_gun_restoring_speed;

            self.energy = self.energy.clamp(0.0, MAX_ENERGY);
    }


    fn deactivate(
        &mut self,
        player_id: ActorID,
        player: &mut PlayerInnerState,
        physic_system: &PhysicsSystem,
        audio_system: Option<&WorldAudio>,
        ui_system: &mut Option<HudView>,
        messenger: &mut Messenger,
        screen_effects: &mut PlayerScreenEffects,
    ) {
        let color = match player.team {
            Team::Red => HOLE_GUN_RED_COLOR,
            Team::Blue => HOLE_GUN_BLUE_COLOR,
        };

        self.shooted_on_this_charge = false;
        
        if self.is_charging {
            if self.current_shot_charging_energy > 0.0 {

                self.shoot(
                    player_id,
                    player,
                    physic_system,
                    audio_system,
                    messenger,
                    screen_effects,
                    self.current_shot_charging_energy*self.energy_gun_hole_size_mult+ENERGY_SHOT_COST*0.04,
                    color,
                );

                self.current_shot_charging_energy = 0.0;
                self.energy -= ENERGY_SHOT_COST;
                self.energy = self.energy.clamp(0.0, MAX_ENERGY);
            }
            self.is_charging = false;
        }

        self
            .visual_element
            .volume_areas
            .as_mut()
            .expect("Hole gun have not bolume areas in visual element")
            .clear();


        let Some(ui_system) = ui_system else { return };
        let bar = ui_system.part(HudPart::EnergyGunBarRed);

        bar.set_visibility(false);

        let bar = ui_system.part(HudPart::EnergyGunBarBlue);

        bar.set_visibility(false);

        let img = ui_system.part(HudPart::EnergyGunImage);

        img.set_visibility(false);
    }

    fn activate(
        &mut self,
        _player_id: ActorID,
        player: &mut PlayerInnerState,
        _physic_system: &PhysicsSystem,
        _audio_system: Option<&WorldAudio>,
        ui_system: &mut Option<HudView>,
        _messenger: &mut Messenger,
    ) {
        let Some(ui_system) = ui_system else { return };
        let img = ui_system.part(HudPart::EnergyGunImage);

        img.set_visibility(true);

        match player.team
        {
            Team::Red =>
            {
                let bar = ui_system.part(HudPart::EnergyGunBarRed);

                bar.set_visibility(true);

                let bar = ui_system.part(HudPart::EnergyGunBarBlue);

                bar.set_visibility(false);
            }

            Team::Blue =>
            {
                let bar = ui_system.part(HudPart::EnergyGunBarBlue);

                bar.set_visibility(true);

                let bar = ui_system.part(HudPart::EnergyGunBarRed);

                bar.set_visibility(false);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use winit::event::{ElementState, MouseButton};

    #[test]
    fn releasing_charge_fires_without_audio_or_hud() {
        let (mut shared, descriptor) = crate::engine::tests::headless_map();
        let resources = &mut shared.resources;
        let mut gun = HoleGun::new(resources, 1., 1., 1., 1., Vec4::X);
        let mut player = PlayerInnerState::new(resources, Transform::new(), true, true, Vec4::X, Vec4::Y, None, None);
        let mut effects = PlayerScreenEffects::new(resources);
        let physics = PhysicsSystem::new(&descriptor);
        let mut messenger = Messenger::new();
        for state in [ElementState::Pressed, ElementState::Released] {
            shared.input.set_mouse_button_input(&MouseButton::Left, &state);
            shared.input.update_frame_actions();
            gun.process_input(7, &mut player, &mut effects, shared.input.actions(), &physics, None,
                &mut None, &mut messenger, 0.1);
            assert!(gun.charging_sound.is_none());
            assert_eq!(gun.is_charging, state == ElementState::Pressed);
            shared.input.reset_input();
        }
        assert_eq!(gun.current_shot_charging_energy, 0.);
        assert!(gun.visual_element.volume_areas.as_ref().unwrap().is_empty());
        assert_eq!(messenger.queued_broadcast_messages().filter(|msg| matches!(
            msg.message, MessageType::SpecificActorMessage(SpecificActorMessage::SessionControllerMessage(
                SessionControllerMessage::SendToPlayers(NetMessageToPlayer::RemoteDirectMessage(7,
                    RemoteMessage::SpawnHoleGunShotActor(..) | RemoteMessage::SpawHoleGunMissActor(..)), _)
            )))).count(), 1);
    }
}
