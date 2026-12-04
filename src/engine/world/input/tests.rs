// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;
use crate::engine::{
    shared_systems::resources::{Retention, WorldResource},
    world::{world_descriptor::WorldDescriptor, WorldConfig},
};
use winit::{
    event::{DeviceId, ElementState::*},
    keyboard::KeyCode,
};

fn key(key: KeyCode, state: ElementState, repeat: bool) -> RawEvent {
    RawEvent::Key {
        device: DeviceId::dummy(),
        key: PhysicalKey::Code(key),
        state,
        repeat,
        text: None,
    }
}

#[test]
fn sources_preserve_order_edges_and_absolute_values() {
    let profile = Arc::new(
        ActionProfile::parse(
            br#"{"actions":[
        {"name":"jump","type":"button","bindings":["key.Space","pad.South"]},
        {"name":"next","type":"button","bindings":["key.Space"]},
        {"name":"turn","type":"delta2","bindings":["mouse.motion"]},
        {"name":"walk","type":"axis2","bindings":["pad.LeftStick"]}
    ]}"#,
        )
        .unwrap(),
    );
    let jump = profile.require_button("jump").unwrap();
    let next = profile.require_button("next").unwrap();
    let turn = profile.require_delta2("turn").unwrap();
    let walk = profile.require_axis2("walk").unwrap();
    let mut input = WorldInput::new(profile, "test".into(), false);
    let press = key(KeyCode::Space, Pressed, false);
    let release = key(KeyCode::Space, Released, false);
    input.update_actions_from(&[
        press.clone(),
        key(KeyCode::Space, Pressed, true),
        release.clone(),
        press.clone(),
        release.clone(),
    ]);
    input.begin_step(None);
    use ButtonEventKind as Edge;
    let edges: Vec<_> = input
        .button_events()
        .iter()
        .map(|e| (e.action, e.kind))
        .collect();
    assert_eq!(
        edges,
        [
            (jump, Edge::Pressed),
            (next, Edge::Pressed),
            (jump, Edge::Released),
            (next, Edge::Released)
        ]
        .repeat(2)
    );
    assert!(!input.pressed(jump) && input.just_pressed(jump) && input.just_released(jump));
    input.update_actions_from(&[
        press.clone(),
        press,
        RawEvent::PadButton {
            device: 1,
            button: gilrs::Button::South,
            state: Pressed,
        },
        RawEvent::PadButton {
            device: 2,
            button: gilrs::Button::South,
            state: Pressed,
        },
        RawEvent::Motion {
            device: DeviceId::dummy(),
            delta: Vec2::new(3., 4.),
        },
        RawEvent::PadAxis {
            device: 2,
            axis: gilrs::Axis::LeftStickY,
            value: 0.5,
        },
        RawEvent::Focus(false),
        release,
    ]);
    input.press(jump);
    input.add_delta2(turn, Vec2::ONE);
    input.begin_step(None);
    assert_eq!(input.delta2(turn), Vec2::ONE + Vec2::new(3., 4.) * -0.003);
    assert_eq!(input.axis2(walk), Vec2::new(0., 0.5));
    assert!(input.pressed(jump) && !input.just_released(jump) && input.just_released(next));
    input.update_actions_from(&[RawEvent::Disconnected(InputDevice::Gamepad(1))]);
    input.begin_step(None);
    assert!(input.pressed(jump) && input.button_events().is_empty());
    assert_eq!(input.delta2(turn), Vec2::ZERO);
    assert_eq!(input.axis2(walk), Vec2::new(0., 0.5));
    input.update_actions_from(&[RawEvent::Disconnected(InputDevice::Gamepad(2))]);
    input.begin_step(None);
    assert!(input.pressed(jump) && input.button_events().is_empty());
    assert_eq!(input.axis2(walk), Vec2::ZERO);
    input.release(jump);
    input.set_axis2(walk, Vec2::X);
    input.begin_step(None);
    assert_eq!(
        input.button_events(),
        &[ButtonEvent {
            action: jump,
            kind: Edge::Released
        }]
    );
    assert_eq!(input.axis2(walk), Vec2::X);
    input.reset_actions();
    input.set_cursor_enabled(true);
    input.set_cursor_position(Vec2::splat(0.5));
    input.cursor_button(winit::event::MouseButton::Left, Pressed);
    input.cursor_button(winit::event::MouseButton::Left, Released);
    input.begin_step(None);
    assert_eq!(input.cursor_position(), Vec2::splat(0.5));
    assert_eq!(
        input.cursor_button_events(),
        &[
            (winit::event::MouseButton::Left, Pressed),
            (winit::event::MouseButton::Left, Released)
        ]
    );
    assert_eq!(input.axis2(walk), Vec2::ZERO);
}

#[test]
fn owners_feed_independent_worlds_through_loaded_map_profiles() {
    use crate::actor::{ctf_settings_controller::CtfSettingsController, ActorWrapper};
    use crate::engine::world::messenger::{Command, CommandType};
    let (mut shared, ctf) = crate::engine::tests::headless_map();
    let dir = std::env::temp_dir().join(fyrox_core::uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&dir).unwrap();
    let mut level: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../assets/maps/capture_the_flag_map.json"
    ))
    .unwrap();
    let profile = dir.join("tutorial.input");
    std::fs::write(
        &profile,
        br#"{"actions":[
        {"name":"tutorial.next","type":"button","bindings":["key.Space"]},
        {"name":"tutorial.finish","type":"button","bindings":[]}
    ]}"#,
    )
    .unwrap();
    let mut load =
        |name: &str, level: &serde_json::Value| -> Result<Arc<WorldDescriptor>, String> {
            let path = dir.join(format!("{name}.json"));
            std::fs::write(&path, serde_json::to_vec(level).unwrap()).unwrap();
            let map = shared
                .resources
                .load::<WorldResource>(path.to_str().unwrap(), Retention::WhileUsed);
            let map = shared.runtime.block_on(map).map_err(|e| format!("{e:?}"))?;
            let descriptor = map.data_ref().0.clone().unwrap();
            Ok(descriptor)
        };
    level["input_profile"] = profile.to_str().unwrap().into();
    let err = load("missing", &level).err().unwrap();
    for term in [
        "missing.json",
        "tutorial.input",
        "MainPlayer",
        "move_forward",
    ] {
        assert!(err.contains(term), "{err}");
    }
    let wrong = dir.join("wrong.input");
    std::fs::write(
        &wrong,
        br#"{"actions":[{"name":"move_forward","type":"axis2","bindings":[]}]}"#,
    )
    .unwrap();
    level["input_profile"] = wrong.to_str().unwrap().into();
    let err = load("wrong_type", &level).err().unwrap();
    for term in [
        "wrong_type.json",
        "wrong.input",
        "MainPlayer",
        "move_forward",
        "Axis2",
        "Button",
    ] {
        assert!(err.contains(term), "{err}");
    }
    level["main_actor"] = serde_json::json!({"fixed_camera":{}});
    level["actors"] = serde_json::json!([]);
    level.as_object_mut().unwrap().remove("input_profile");
    let empty = load("screen", &level).unwrap();
    level["input_profile"] = profile.to_str().unwrap().into();
    let tutorial = load("tutorial", &level).unwrap();
    let config = || WorldConfig {
        graphics: None,
        audio: None,
    };
    let mut left = ctf.construct_world(config(), &mut shared).unwrap();
    let mut right = tutorial.construct_world(config(), &mut shared).unwrap();
    let mut paused = tutorial.construct_world(config(), &mut shared).unwrap();
    let mut neutral = ctf.construct_world(config(), &mut shared).unwrap();
    let mut screen = empty.construct_world(config(), &mut shared).unwrap();
    assert!(!screen.input.cursor_enabled());
    for enabled in [true, false, true] {
        screen.messenger.send_command(Command {
            sender: screen.actors.main_actor_id(),
            command_type: CommandType::SetCursorEnabled(enabled),
        });
    }
    screen.simulate(&mut shared);
    assert!(!screen.input.cursor_enabled());
    assert_eq!(screen.input.pending_cursor_mode(), Some(true));
    screen.simulate(&mut shared);
    assert!(screen.input.cursor_enabled());
    assert!(!left.input.cursor_enabled() && !right.input.cursor_enabled());

    assert!(screen.input.actions().require_button("fire").is_err());
    // Runtime validation leaves both the conflicting ID and its old actor in place.
    let mut invalid = ActorWrapper::CtfSettingsController(CtfSettingsController::new());
    use crate::actor::Actor;
    let camera = screen.actors.main_actor_id();
    invalid.set_id(camera);
    screen.messenger.send_command(Command {
        sender: 0,
        command_type: CommandType::SpawnActor(Box::new(invalid)),
    });
    screen.simulate(&mut shared);
    assert!(matches!(
        screen.actors.get(&camera),
        Some(ActorWrapper::FixedCamera(_))
    ));
    let jump = left.input.actions().require_button("jump").unwrap();
    let next = right
        .input
        .actions()
        .require_button("tutorial.next")
        .unwrap();
    let finish = right
        .input
        .actions()
        .require_button("tutorial.finish")
        .unwrap();
    shared.input.keyboard_event(KeyCode::Space, Pressed, false);
    let raw = shared.input.raw_events();
    for world in [&mut left, &mut right, &mut paused] {
        world.input_mut().update_actions_from(raw);
    }
    left.simulate(&mut shared);
    right.simulate(&mut shared);
    neutral.simulate(&mut shared);
    assert!(left.input.just_pressed(jump) && right.input.just_pressed(next));
    assert!(!neutral.input.pressed(jump));
    shared.input.reset_input();
    shared.input.keyboard_event(KeyCode::Space, Released, false);
    left.input_mut()
        .update_actions_from(shared.input.raw_events());
    left.simulate(&mut shared);
    right.input_mut().press(finish);
    right.simulate(&mut shared);
    assert!(
        left.input.just_released(jump)
            && right.input.pressed(next)
            && right.input.just_pressed(finish)
    );
    right.simulate(&mut shared);
    assert!(right.input.button_events().is_empty() && right.input.pressed(finish));
    paused.simulate(&mut shared);
    assert!(paused.input.just_pressed(next) && !paused.input.pressed(finish));
    let mut replacement = ctf.construct_world(config(), &mut shared).unwrap();
    replacement
        .input_mut()
        .update_actions_from(shared.input.raw_events());
    replacement.simulate(&mut shared);
    assert!(replacement.input.button_events().is_empty() && !replacement.input.pressed(jump));
    std::fs::remove_dir_all(dir).unwrap();
}
