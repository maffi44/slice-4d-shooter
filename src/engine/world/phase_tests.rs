// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use std::sync::{Arc, Mutex};

use glam::Vec4;
use net_protocol::gameplay::{NetMessageToPlayer, RemoteMessage, ServerMessage, Team};

use super::*;
use crate::{
    actor::{CommonActorsMessage, PhysicsMessages},
    engine::transform::Transform,
};
use messenger::{Command, CommandType};
use physics::{
    area::{Area, AreaMessage},
    colliders_container::PhysicalElement,
    physics_system_data::ShapeType,
};

pub(crate) struct PhaseProbe {
    id: ActorID,
    transform: Transform,
    area: Area,
    events: Arc<Mutex<Vec<&'static str>>>,
}

impl PhaseProbe {
    fn record(&self, event: &'static str) {
        self.events.lock().unwrap().push(event);
    }

    fn send_to_self(&self, world: &mut WorldContext, enabled: bool) {
        world.messenger.send_direct_message(
            self.id,
            Message {
                from: self.id,
                remote_sender: false,
                message: MessageType::CommonActorsMessages(CommonActorsMessage::Enable(enabled)),
            },
        );
    }
}

impl Actor for PhaseProbe {
    fn get_id(&self) -> Option<ActorID> {
        Some(self.id)
    }
    fn set_id(&mut self, id: ActorID) {
        self.id = id;
    }
    fn get_transform(&self) -> &Transform {
        &self.transform
    }
    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn on_added_to_world(&mut self, _: &mut WorldContext, _: &mut EngineSharedSystems) {
        self.record("added");
    }

    fn pre_tick(&mut self, _: &mut WorldContext, _: &mut EngineSharedSystems) {
        self.record("pre");
    }

    fn tick(&mut self, world: &mut WorldContext, _: &mut EngineSharedSystems) {
        self.record("tick");
        self.send_to_self(world, true);
    }

    fn get_physical_element(&mut self) -> Option<PhysicalElement<'_>> {
        Some(PhysicalElement {
            id: self.id,
            transform: &mut self.transform,
            area: Some(&mut self.area),
            static_objects: None,
            static_colliders: None,
            kinematic_collider: None,
            dynamic_colliders: None,
        })
    }

    fn recieve_message(
        &mut self,
        message: &Message,
        world: &mut WorldContext,
        _: &mut EngineSharedSystems,
    ) {
        match &message.message {
            MessageType::PhysicsMessages(PhysicsMessages::AreaMessage(
                AreaMessage::ActorEnterArea(id),
            )) if *id == world.main_actor_id => self.record("physics contact"),
            MessageType::CommonActorsMessages(CommonActorsMessage::Enable(true)) => {
                self.record("tick message")
            }
            MessageType::CommonActorsMessages(CommonActorsMessage::Enable(false)) => {
                self.record("late message")
            }
            _ => {}
        }
    }

    fn post_physics_tick(&mut self, world: &mut WorldContext, _: &mut EngineSharedSystems) {
        self.record("post");
        self.send_to_self(world, false);
    }

    fn on_removed_from_world(&mut self, _: &mut WorldContext, _: &mut EngineSharedSystems) {
        self.record("removed");
    }
}

#[test]
fn ready_packet_and_lifecycle_commands_reach_the_correct_actor_phase() {
    let (mut shared, descriptor) = crate::engine::tests::headless_map();
    let mut world = descriptor
        .construct_world(
            WorldConfig {
                graphics: None,
                audio: None,
            },
            &mut shared,
        )
        .unwrap();
    let events = Arc::new(Mutex::new(Vec::new()));
    let probe_id = 42;

    let player_id = world.actors.main_actor_id();
    let attacker_id = 7;
    let hit = RemoteMessage::DealDamageAndForce(1, [0.; 4], [0.; 4], Team::Red);
    let packet = ServerMessage::NetMessageToPlayer(
        attacker_id,
        NetMessageToPlayer::RemoteDirectMessage(player_id, hit),
    );
    let connection = shared.net.connection_with_packet(packet.to_packet().into());
    world
        .actors
        .iter_mut()
        .find_map(|(_, actor)| match actor {
            ActorWrapper::SessionController(session) => Some(session),
            _ => None,
        })
        .unwrap()
        .use_test_connection(connection);

    let probe = PhaseProbe {
        id: probe_id,
        transform: Transform::new(),
        events: events.clone(),
        area: Area::new(Vec4::ZERO, ShapeType::Sphere, Vec4::splat(10000.0)),
    };
    for command_type in [
        CommandType::SpawnControlledActor(player_id),
        CommandType::SpawnActor(Box::new(ActorWrapper::PhaseProbe(probe))),
    ] {
        world.messenger.send_command(Command {
            sender: 0,
            command_type,
        });
    }
    shared.time.start_of_frame();
    world.simulate(&mut shared);

    // The hit creates a projection and sets the damage effect to 1. Only MainPlayer::tick fades it.
    let effects = world
        .actors
        .get(&player_id)
        .unwrap()
        .get_actor_as_controlled()
        .unwrap()
        .get_screen_effects();
    assert!(effects
        .player_projections
        .find_projection(attacker_id)
        .is_some());
    assert!(effects.getting_damage_screen_effect < 1.0);
    assert_eq!(
        *events.lock().unwrap(),
        [
            "added",
            "tick",
            "tick message",
            "physics contact",
            "post",
            "late message",
        ]
    );

    events.lock().unwrap().clear();
    for _ in 0..2 {
        world.messenger.send_command(Command {
            sender: 0,
            command_type: CommandType::RemoveActor(probe_id),
        });
    }
    world.simulate(&mut shared);
    assert_eq!(*events.lock().unwrap(), ["pre", "removed"]);
}
