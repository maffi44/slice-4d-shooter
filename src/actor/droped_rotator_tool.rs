// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::shared_systems::resources::{ResourceLoader, Retention};
use fyrox_sound::buffer::SoundBufferResource;
use crate::engine::world::WorldContext;
use crate::engine::shared_systems::EngineSharedSystems;

use std::f32::consts::PI;

use fyrox_sound::source::Status;
use glam::{Vec3, Vec4};

use crate::{
    engine::{
        world::messenger::{Command, CommandType}, world::physics::{area::{Area, AreaMessage}, colliders_container::PhysicalElement, physics_system_data::ShapeType, static_collider::StaticCollider}, shared_systems::render::VisualElement, world::static_object::{ColoringArea, SphericalVolumeArea, StaticObject, VolumeArea}
    }, engine::transform::Transform
};

use super::{
     Actor, ActorID, CommonActorsMessage, Message, MessageType, PhysicsMessages, SpecificActorMessage
};

#[derive(Clone)]
pub enum DropedRotatorToolMessage
{
    DropedRotatorToolCapturedByPlayer,
    YouInteractingWithDropedRotatorTool,
}


pub struct DropedRotatorTool
{
    get_score_sound: SoundBufferResource,


    transform: Transform,
    id: Option<ActorID>,
    area: Area,
    _static_objects: Vec<StaticObject>,
    _coloring_areas: Vec<ColoringArea>,
    volume_areas: Vec<VolumeArea>,
    pulse_timer: f32,
}

impl DropedRotatorTool
{
    pub fn new(
        resources: &mut ResourceLoader,
        transform: Transform,
    ) -> Self
    {

        let area: Area = Area::new(
            Vec4::ZERO,
            ShapeType::Sphere,
            Vec4::new(
                0.5,
                0.0, 0.0, 0.0
            )
        );

        let sphere = StaticObject {
                collider: StaticCollider {
                position: Vec4::ZERO,
                size: Vec4::ONE,
                is_positive: true,
                roundness: 0.0,
                stickiness: false,
                friction: 0.0,
                bounce_rate: 0.0,
                shape_type: ShapeType::Sphere,
                undestroyable: true,
                actor_id: None,
            },
            material_index: 3,
        };

        let static_objects = vec![sphere];

        let coloring_area =  ColoringArea {
            radius: 1.8,
            translation: Vec4::ZERO,
            color: Vec3::Y,
        };

        let coloring_areas = vec![coloring_area];

        
        let volume_area = VolumeArea::SphericalVolumeArea(
            SphericalVolumeArea {
                translation: Vec4::ZERO,
                radius: 0.5,
                color:Vec3::Y,
            }
        );
        
        let volume_areas = vec![volume_area];


        DropedRotatorTool {
            get_score_sound: resources.load(
                crate::embedded_asset!("sounds/get_score.wav"), Retention::Session,
            ),

            transform,
            id: None,
            area,
            _static_objects: static_objects,
            _coloring_areas: coloring_areas,
            pulse_timer: 0.0,
            volume_areas,
        }
    }
}

impl Actor for DropedRotatorTool
{
    fn tick(
        &mut self,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    )
    {
        let delta = world.time.delta();

        self.pulse_timer += delta*2.0; 
        if self.pulse_timer >= PI*2.0 {self.pulse_timer -= PI*2.0}
        let pulse = f32::sin(self.pulse_timer);
        self.transform.increment_position(Vec4::Y*pulse*0.5*delta);
    }

    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn get_physical_element(&mut self) -> Option<PhysicalElement<'_>>
    {
        Some(
            PhysicalElement
            {
                id: self.get_id().expect("Actor have not ActorID"),
                transform: &mut self.transform,
                kinematic_collider: None,
                dynamic_colliders: None,
                static_colliders: None,
                static_objects: None,
                area: Some(&mut self.area)
            }
        )
    }


    fn get_visual_element(&self) -> Option<VisualElement<'_>>
    {
        Some(
            VisualElement
            {
                transform: &self.transform,
                static_objects: None,//Some(&self.static_objects),
                coloring_areas: None,//Some(&self.coloring_areas),
                volume_areas: Some(&self.volume_areas),
                waves: None,
                player: None,
                child_visual_elem: None,
            }
        )
    }

    fn get_transform(&self) -> &Transform {
        &self.transform
    }

    fn get_id(&self) -> Option<ActorID> {
        self.id
    }

    fn set_id(&mut self, id: ActorID) {
        self.id = Some(id);
    }

    fn recieve_message(
        &mut self,
        message: &Message,
        world: &mut WorldContext,
        _shared: &mut EngineSharedSystems,
    ) {
        let messenger = &mut *world.messenger;
        let audio_system = world.audio.as_deref();

        
        let _from = message.from;

        match &message.message
        {
            MessageType::SpecificActorMessage(message) =>
            {
                match message {
                    SpecificActorMessage::DropedRotatorToolMessage(message) =>
                    {
                        match message
                        {
                            DropedRotatorToolMessage::DropedRotatorToolCapturedByPlayer =>
                            {
                                if let Some(audio) = audio_system {
                                    audio.spawn_spatial_sound(
                                        &self.get_score_sound,
                                        1.0,
                                        1.0,
                                        false,
                                        true,
                                        Status::Playing,
                                        self.transform.get_position(),
                                        1.0,
                                        1.0,
                                        15.0
                                    );
                                }

                                messenger.send_command(
                                    Command {
                                        sender: self.get_id().expect("Droped Rotator Tool havn't ActorID"),
                                        command_type: CommandType::RemoveActor(
                                            self.get_id().expect("Droped Rotator Tool havn't ActorID")
                                        )
                                    }
                                );
                            }
                            
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            MessageType::CommonActorsMessages(message) =>
            {
                match message {
                    CommonActorsMessage::SetTransform(tr) =>
                    {
                        self.transform = *tr;
                    }
                    CommonActorsMessage::ClientDisconnectedFromGameServer =>
                    {
                        // self.set_flag_on_base_status(effects_system, audio_system, messenger);
                    }
                    _ => {}
                }
            }
            MessageType::PhysicsMessages(message) =>
            {
                match message {
                    PhysicsMessages::AreaMessage(message) =>
                    {
                        match message
                        {
                            AreaMessage::ActorEnterArea(id) =>
                            {
                                messenger.send_direct_message(
                                    *id,
                                    Message {
                                        from: self.get_id().expect("Droped Rotator Tool havn't ActorID"),
                                        remote_sender: false,
                                        message: MessageType::SpecificActorMessage(
                                            SpecificActorMessage::DropedRotatorToolMessage(
                                                DropedRotatorToolMessage::YouInteractingWithDropedRotatorTool
                                            )
                                        )
                                    }
                                );
                            }
                            AreaMessage::ActorIsContainedInsideArea(_id) =>
                            {

                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        
    }
}

