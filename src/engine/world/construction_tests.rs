// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;
use fyrox_ui::image::Image;
use winit::{event::ElementState, keyboard::KeyCode};

use crate::engine::{
    Engine, shared_systems::global_settings::{GlobalSettings, UserSettings}, tests::loaded_headless_map,
};

fn use_temporary_settings(engine: &mut Engine) -> std::path::PathBuf {
    let file = std::env::temp_dir().join(format!("slice-settings-{}.json", fyrox_core::uuid::Uuid::new_v4()));
    let _runtime = engine.shared.runtime.enter();
    engine.shared.global_settings = GlobalSettings::with_user_settings_file(file.clone());
    file
}

fn read_saved_settings(file: std::path::PathBuf) -> UserSettings {
    let saved = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    std::fs::remove_file(file).unwrap();
    saved
}

#[test]
fn failed_root_request_exits_headless_and_flushes_the_last_settings() {
    let mut engine = Engine::new(loaded_headless_map(), None).unwrap();
    let foreign = loaded_headless_map();
    let map = foreign.descriptor.level_key.clone();
    let file = use_temporary_settings(&mut engine);
    let initial_shadows = engine.shared.global_settings.user.shadows_enabled;
    let messenger = &mut engine.root_world.as_mut().unwrap().messenger;
    messenger.send_to_outer_world(OuterWorldMessage::ToggleShadows);
    messenger.send_to_outer_world(OuterWorldMessage::ReplaceRootWorld(foreign.descriptor));
    messenger.send_to_outer_world(OuterWorldMessage::ToggleShadows);
    messenger.send_to_outer_world(OuterWorldMessage::QuitApplication);

    let error = crate::headless_tick_loop::run(engine).unwrap_err();
    assert_eq!(error, format!("Cannot replace root world: {map}: descriptor belongs to a different host"));
    assert_eq!(read_saved_settings(file).shadows_enabled, !initial_shadows);
}

#[test]
fn headless_root_replacement_and_quit_save_the_last_settings() {
    let loaded = loaded_headless_map();
    let destination = loaded.descriptor.clone();
    let mut engine = Engine::new(loaded, None).unwrap();
    let file = use_temporary_settings(&mut engine);
    let initial_shadows = engine.shared.global_settings.user.shadows_enabled;
    let old = &mut engine.root_world.as_mut().unwrap().messenger;
    old.send_to_outer_world(OuterWorldMessage::ReplaceRootWorld(destination));
    old.send_to_outer_world(OuterWorldMessage::QuitApplication);
    engine.tick().unwrap();
    assert!(!engine.quit_requested()); // The old root and its remaining messages were dropped.
    let root = engine.root_world.as_mut().unwrap();
    assert!(root.graphics.is_none() && root.audio.is_none());
    root.messenger.send_to_outer_world(OuterWorldMessage::ToggleShadows);
    root.messenger.send_to_outer_world(OuterWorldMessage::QuitApplication);
    crate::headless_tick_loop::run(engine).unwrap();
    assert_eq!(read_saved_settings(file).shadows_enabled, !initial_shadows);
}

/// Run the same CTF player tick in both instances and inspect its outbound messages before delivery.
pub(in crate::engine) fn compare_scanners(
    silent: &mut World,
    rendered: &mut World,
    shared: &mut EngineSharedSystems,
) {
    use crate::actor::{
        players_doll::PlayerDoll, session_controller::SessionControllerMessage, ActorWrapper,
        SpecificActorMessage,
    };
    use net_protocol::gameplay::{NetMessageToPlayer, RemoteMessage, Team};
    const CONTACT: ActorID = 42;
    shared
        .input
        .keyboard_event(KeyCode::KeyE, ElementState::Pressed, false);
    for world in [silent, rendered] {
        world.input.update_actions_from(shared.input.raw_events());
        world.input.begin_step(None);
        let id = world.actors.main_actor_id();
        world.messenger.send_command(messenger::Command {
            sender: 0,
            command_type: messenger::CommandType::SpawnControlledActor(id),
        });
        world.messenger.process_messages(
            &mut world.actors,
            &world.physics,
            &world.time,
            &mut world.input,
            &mut world.graphics,
            &mut world.audio,
            shared,
        );
        // Settle the spawn against the map before placing the contact just beyond
        // the player surface. Coincident bodies can depenetrate beyond scanner range.
        world.physics.process_physics(&mut world.actors, 0.0, &mut world.messenger);
        let player = world.actors.get(&id).unwrap();
        let enemy = match player.get_actor_as_controlled().unwrap().get_team() {
            Team::Red => Team::Blue,
            Team::Blue => Team::Red,
        };
        let mut contact = player.get_transform().clone();
        contact.increment_position(glam::Vec4::X * (crate::actor::main_player::constants::PLAYER_COLLIDER_RADIUS + 0.3 + 0.05));
        let doll = PlayerDoll::new(
            CONTACT,
            0.3,
            contact,
            true,
            &mut shared.resources,
            enemy,
            false,
        );
        world.messenger.send_command(messenger::Command {
            sender: 0,
            command_type: messenger::CommandType::SpawnActor(Box::new(ActorWrapper::PlayersDoll(
                doll,
            ))),
        });
        world.messenger.process_messages(
            &mut world.actors,
            &world.physics,
            &world.time,
            &mut world.input,
            &mut world.graphics,
            &mut world.audio,
            shared,
        );
        world
            .physics
            .process_physics(&mut world.actors, 0.0, &mut world.messenger);
        let contact_position = world.actors.get(&CONTACT).unwrap().get_transform().get_position();
        let player = world.actors.get_mut(&id).unwrap();
        let mut context = WorldContext {
            main_actor_id: id,
            messenger: &mut world.messenger,
            physics: &world.physics,
            time: &world.time,
            input: &world.input,
            graphics: world.graphics.as_mut(),
            audio: world.audio.as_mut(),
        };
        player.tick(&mut context, shared);
        let effects = player
            .get_actor_as_controlled()
            .unwrap()
            .get_screen_effects();
        assert!(effects.w_scanner_is_active);
        assert!(effects
            .player_projections
            .find_projection(CONTACT)
            .is_some(), "scanner at {:?}, radius {}, contact at {contact_position:?}, dt {}, graphics {}",
            player.get_transform().get_position(), effects.w_scanner_radius, world.time.delta(),world.graphics.is_some());
        let sent = world
            .messenger
            .queued_broadcast_messages()
            .filter_map(|message| {
                let MessageType::SpecificActorMessage(
                    SpecificActorMessage::SessionControllerMessage(request),
                ) = &message.message
                else {
                    return None;
                };
                match request {
                    SessionControllerMessage::SendToPlayers(
                        NetMessageToPlayer::RemoteDirectMessage(_, RemoteMessage::ScannerTurnedOn),
                        _,
                    ) => Some("scan"),
                    SessionControllerMessage::SendToPlayer(
                        NetMessageToPlayer::RemoteDirectMessage(
                            CONTACT,
                            RemoteMessage::YouWasScanned,
                        ),
                        CONTACT,
                        _,
                    ) => Some("contact"),
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(sent, ["scan", "contact"]);
    }
    shared.input.reset_input();
}

pub(in crate::engine) fn check_actor_hud(mut world: World, shared: &mut EngineSharedSystems) {
    let ui = world.graphics.as_mut().unwrap().ui.widgets();
    let (root, _) = ui
        .nodes()
        .pair_iter()
        .find(|(_, node)| node.name() == "Tutorial")
        .unwrap();
    let panel = ui[root].children()[0];
    let image = ui[panel].children()[0];
    assert_eq!(ui[image].parent(), panel);
    assert_eq!(ui[panel].parent(), root);
    assert!(!ui[image].is_globally_visible());
    let texture = ui[image].cast::<Image>().unwrap().texture.as_ref().unwrap();
    assert!(texture.is_ok());
    assert_eq!(
        texture.key(),
        shared
            .resources
            .load::<fyrox_ui::texture::Texture>(
                crate::embedded_asset!("textures/tutorial_window.png"),
                crate::engine::shared_systems::resources::Retention::WhileUsed
            )
            .key()
    );
    assert!(ui.default_font.is_ok());

    let named = |name: &str| {
        ui.nodes()
            .pair_iter()
            .find(|(_, n)| n.name() == name)
            .unwrap()
            .0
    };
    let left_red = named("LeftScannerDisplayRed");
    let left_blue = named("LeftScannerDisplayBlue");
    let right = named("RightScannerDisplayRed");
    let score = named("ThirdScoreMarkRed");
    let session = named("Match HUD");
    let blue_title = named("JoinBlueTeamTitle");
    let source = |node: fyrox_core::pool::Handle<fyrox_ui::UiNode>| {
        ui[node]
            .cast::<crate::actor::hud::HudSprite>()
            .unwrap()
            .image()
            .unwrap()
    };
    assert_eq!(source(left_red).key(), source(left_blue).key());
    assert_ne!(source(left_red).key(), source(right).key());
    assert_eq!(ui[left_red].parent(), named("ScannerFrame"));
    assert!(matches!(
        source(left_red).data_ref().kind(),
        fyrox_ui::texture::TextureKind::Rectangle {
            width: 256,
            height: 256
        }
    ));
    assert!(source(left_red).data_ref().data().is_empty());
    assert!(ui[score].visibility());
    world.messenger.send_direct_message(
        world.actors.main_actor_id(),
        crate::actor::Message {
            from: OUTER_WORLD_SENDER_ID,
            remote_sender: false,
            message: crate::actor::MessageType::SpecificActorMessage(
                crate::actor::SpecificActorMessage::HudScore(2, 0),
            ),
        },
    );
    shared
        .input
        .keyboard_event(KeyCode::KeyT, ElementState::Pressed, false);
    world.input.update_actions_from(shared.input.raw_events());
    world.simulate(shared);
    let ui = world.graphics.as_mut().unwrap().ui.widgets();
    assert!(!ui[score].visibility());
    assert!(ui[root].visibility());
    assert!(ui[image].is_globally_visible());
    assert!(ui[image].actual_local_size().y > 0.0);
    assert!(world.output_info().is_none());

    shared.input.reset_input();
    shared
        .input
        .keyboard_event(KeyCode::KeyH, ElementState::Pressed, false);
    shared
        .input
        .keyboard_event(KeyCode::KeyH, ElementState::Released, false);
    world.input.update_actions_from(shared.input.raw_events());
    world.simulate(shared);
    assert!(world
        .take_outer_world_messages()
        .any(|message| matches!(message, OuterWorldMessage::OpenLink("https://slice4d.info"))));

    // A fresh team assignment must start the blue join animation after previous timers were cleared.
    let (&session_id, _) = world
        .actors
        .iter()
        .find(|(_, actor)| matches!(actor, crate::actor::ActorWrapper::SessionController(_)))
        .unwrap();
    world.send_direct_message(
        session_id,
        MessageType::CommonActorsMessages(
            crate::actor::CommonActorsMessage::ClientDisconnectedFromGameServer,
        ),
    );
    world.send_direct_message(
        session_id,
        MessageType::SpecificActorMessage(crate::actor::SpecificActorMessage::PlayerMessage(
            crate::actor::main_player::PlayerMessage::SetNewTeam(
                net_protocol::gameplay::Team::Blue,
            ),
        )),
    );
    shared.input.reset_input();
    world.input.update_actions_from(shared.input.raw_events());
    world.simulate(shared);
    let title = world.graphics.as_mut().unwrap().ui.widgets()[blue_title]
        .cast_mut::<crate::actor::hud::HudSprite>()
        .unwrap();
    title.set_alpha(0.0);
    shared.time.start_of_frame();
    world.simulate(shared);
    let title = world.graphics.as_mut().unwrap().ui.widgets()[blue_title]
        .cast::<crate::actor::hud::HudSprite>()
        .unwrap();
    assert!(title.visibility() && title.alpha() > 0.0);

    world.messenger.send_command(messenger::Command {
        sender: OUTER_WORLD_SENDER_ID,
        command_type: messenger::CommandType::RemoveActor(world.actors.main_actor_id()),
    });
    shared.input.reset_input();
    // Drop the player through Messenger, then dispatch subtree removal without rendering a camera-less world.
    world.messenger.process_messages(
        &mut world.actors,
        &world.physics,
        &world.time,
        &mut world.input,
        &mut world.graphics,
        &mut world.audio,
        shared,
    );
    world.graphics.as_mut().unwrap().ui.dispatch();
    assert!(world
        .graphics
        .as_mut()
        .unwrap()
        .ui
        .widgets()
        .nodes()
        .is_valid_handle(session));
    for handle in [root, panel, image, left_red, left_blue, right, score] {
        assert!(!world
            .graphics
            .as_mut()
            .unwrap()
            .ui
            .widgets()
            .nodes()
            .is_valid_handle(handle));
    }
}

/// Exercise the same callback contract as an actor storing its own child. The parent supplies
/// shared host facilities even though both systems in its own WorldContext are absent.
pub(in crate::engine) fn nested_view(
    parent: &mut World,
    view: WorldRenderConfig,
    shared: &mut EngineSharedSystems,
) -> World {
    use crate::engine::{
        shared_systems::resources::{ResourceRead, Retention, WorldResource},
        transform::Transform,
    };

    struct Owner {
        transform: Transform,
        view: WorldRenderConfig,
        child: Option<World>,
    }
    impl Actor for Owner {
        fn get_transform(&self) -> &Transform {
            &self.transform
        }
        fn get_mut_transform(&mut self) -> &mut Transform {
            &mut self.transform
        }
        fn get_id(&self) -> Option<ActorID> {
            Some(42)
        }
        fn set_id(&mut self, _: ActorID) {}
        fn on_added_to_world(
            &mut self,
            parent: &mut WorldContext,
            shared: &mut EngineSharedSystems,
        ) {
            assert!(parent.graphics.is_none() && parent.audio.is_none());
            let map = shared
                .resources
                .load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
            let std::task::Poll::Ready(Ok(descriptor)) = map.try_read(|r| r.0.clone().unwrap())
            else {
                panic!("The owner requested the same prepared map");
            };
            self.child = Some(
                descriptor
                    .construct_world(
                        WorldConfig {
                            graphics: Some(self.view),
                            audio: None,
                        },
                        shared,
                    )
                    .unwrap(),
            );
        }
        fn tick(&mut self, _: &mut WorldContext, shared: &mut EngineSharedSystems) {
            self.child.as_mut().unwrap().simulate(shared);
        }
    }
    fn can_store_in_prepared_actor<T: Send>(_: &T) {}
    let mut owner = Owner {
        transform: Transform::new(),
        view,
        child: None,
    };
    can_store_in_prepared_actor(&owner);
    let mut context = WorldContext {
        main_actor_id: parent.actors.main_actor_id(),
        messenger: &mut parent.messenger,
        physics: &parent.physics,
        time: &parent.time,
        input: &parent.input,
        graphics: parent.graphics.as_mut(),
        audio: parent.audio.as_mut(),
    };
    owner.on_added_to_world(&mut context, shared);
    owner.tick(&mut context, shared);
    owner.child.take().unwrap()
}

/// The synthetic hit and image crop stand in for the presenting actor's screen geometry.
pub(in crate::engine) fn tick_screen_owner(
    parent: &mut World,
    screen: World,
    displayed: crate::engine::shared_systems::render::WorldOutputInfo,
    shared: &mut EngineSharedSystems,
) -> World {
    use crate::engine::transform::Transform;
    use input::{ButtonAction, ButtonEventKind, UiInput};
    use winit::event::MouseButton;

    struct ScreenOwner {
        transform: Transform,
        screen: World,
        fire: ButtonAction,
        displayed: crate::engine::shared_systems::render::WorldOutputInfo,
    }
    impl Actor for ScreenOwner {
        fn get_transform(&self) -> &Transform { &self.transform }
        fn get_mut_transform(&mut self) -> &mut Transform { &mut self.transform }
        fn get_id(&self) -> Option<ActorID> { Some(42) }
        fn set_id(&mut self, _: ActorID) {}
        fn tick(&mut self, world: &mut WorldContext, shared: &mut EngineSharedSystems) {
            let origin = glam::Vec2::new(100.,50.);
            let size = glam::Vec2::new(240.,90.);
            let hit = glam::Vec2::new(160.,95.);
            let local = (hit - origin) / size;
            let uv = glam::Vec2::new(0.625,0.25) + local * glam::Vec2::new(-0.5,0.5);
            let input = self.screen.input_mut();
            input.set_cursor_enabled(true);
            input.set_cursor_position_on_output(uv, self.displayed);
            for event in world.input.button_events().iter().filter(|e| e.action == self.fire) {
                let state = match event.kind {
                    ButtonEventKind::Pressed => ElementState::Pressed,
                    ButtonEventKind::Released => ElementState::Released,
                };
                input.cursor_button(MouseButton::Left,state);
            }
            input.feed_ui(shared.input.raw_events(), UiInput::WithoutPointer);
            self.screen.simulate(shared);
            if self.screen.has_keyboard_focus() {
                shared.input.request_window_ime();
            }
        }
    }
    let fire = parent.input.actions().require_button("fire").unwrap();
    parent.input.press(fire);
    parent.input.release(fire);
    parent.simulate(shared);
    let mut owner = ScreenOwner { transform: Transform::new(), screen, fire, displayed };
    let mut context = WorldContext {
        main_actor_id: parent.actors.main_actor_id(), messenger: &mut parent.messenger,
        physics: &parent.physics, time: &parent.time, input: &parent.input,
        graphics: parent.graphics.as_mut(), audio: parent.audio.as_mut(),
    };
    owner.tick(&mut context,shared);
    owner.screen
}

#[test]
fn retained_alternative_camera_actors_activate_and_step_without_outputs() {
    let mut loaded = crate::engine::tests::loaded_headless_map();
    check_alternative_cameras(
        &loaded.descriptor,
        None,
        &loaded.resource_system,
        &mut loaded.shared,
    );
}

pub(in crate::engine) fn check_alternative_cameras(
    map: &WorldDescriptor,
    graphics: Option<WorldRenderConfig>,
    system: &Arc<crate::engine::shared_systems::resources::ResourceSystem>,
    shared: &mut EngineSharedSystems,
) {
    use crate::actor::{
        hud::HudSprite, observer::Observer,
        obstacle_course_free_movement_player::ObstacleCourseFreeMovementPlayer,
        player_for_2d_3d_example::PlayerFor2d3dExample, ActorWrapper,
    };
    use glam::Vec4;
    let spawn = Vec4::ZERO;
    let mut dependencies = Vec::new();
    let resources = &mut system.loader_with_dependencies(&mut dependencies);
    let cameras = [
        ActorWrapper::ObstacleCourseFreeMovementPlayer(ObstacleCourseFreeMovementPlayer::new(
            resources, spawn, true,
        )),
        ActorWrapper::PlayerFor2d3dExample(PlayerFor2d3dExample::new(
            resources,
            spawn,
            spawn,
            vec![spawn],
            vec![spawn],
        )),
        ActorWrapper::Observer(Observer::new(
            resources,
            spawn,
            spawn,
            vec![spawn],
            vec![spawn],
        )),
    ];
    for dependency in dependencies {
        shared.runtime.block_on(dependency).unwrap();
    }
    for (mut camera, display) in cameras.into_iter().zip([
        Some(("XwzMinimap", 512)),
        Some(("LeftScannerDisplayRed", 256)),
        None,
    ]) {
        camera.bind_actions(&map.actions).unwrap();
        let mut world = World::activate(
            map,
            camera,
            vec![],
            WorldConfig {
                graphics,
                audio: None,
            },
            shared,
        );
        world.simulate(shared);
        assert!(world.audio.is_none());
        assert_eq!(world.graphics.is_some(), graphics.is_some());
        if let (Some(graphics), Some((name, size))) = (&mut world.graphics, display) {
            let (_, sprite) = graphics
                .ui
                .widgets()
                .nodes()
                .pair_iter()
                .find(|(_, node)| node.name() == name)
                .unwrap();
            let image = sprite.cast::<HudSprite>().unwrap().image().unwrap();
            assert!(
                matches!(image.data_ref().kind(), fyrox_ui::texture::TextureKind::Rectangle { width, height } if width == size && height == size)
            );
            assert!(image.data_ref().data().is_empty());
        }
    }
}
