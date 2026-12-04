// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use fyrox_core::{
    algebra::Vector2, reflect::prelude::*, type_traits::prelude::*, visitor::prelude::*,
};
use fyrox_ui::{
    canvas::CanvasBuilder,
    image::ImageBuilder,
    message::UiMessage,
    widget::{Widget, WidgetBuilder, WidgetMessage},
    Control, RcUiNodeHandle, UiNode, UserInterface,
};

#[derive(Clone, Debug, Visit, Reflect, ComponentProvider, TypeUuidProvider)]
#[type_uuid(id = "941f9f0c-1945-443a-8086-378e124ff4c8")]
#[reflect(derived_type = "UiNode")]
struct Probe {
    widget: Widget,
    updates: usize,
    changes: Vec<bool>,
}
fyrox_ui::define_widget_deref!(Probe);

impl Control for Probe {
    fn update(&mut self, _: f32, _: &mut UserInterface) {
        self.updates += 1;
    }
    fn handle_routed_message(&mut self, ui: &mut UserInterface, message: &mut UiMessage) {
        self.widget.handle_routed_message(ui, message);
        if message.direction() == fyrox_ui::message::MessageDirection::ToWidget {
            if let Some(WidgetMessage::Visibility(visible)) = message.data() {
                self.changes.push(*visible);
            }
        }
    }
}

#[test]
fn graphical_widgets_dispatch_changes_update_controls_and_retire_handles() {
    let size = Vector2::new(320.0, 200.0);
    let mut ui = UserInterface::new(size);
    let ctx = &mut ui.build_ctx();
    let image =
        ImageBuilder::new(WidgetBuilder::new().with_width(20.0).with_height(10.0)).build(ctx);
    let higher = CanvasBuilder::new(WidgetBuilder::new()).build(ctx);
    let widget = WidgetBuilder::new()
        .with_need_update(true)
        .with_children([higher.to_base::<UiNode>(), image.to_base::<UiNode>()])
        .build(ctx);
    let probe = ctx.add(Probe {
        widget,
        changes: Vec::new(),
        updates: 0,
    });
    let owner = RcUiNodeHandle::new(probe, ui.sender());
    ui.send(image, WidgetMessage::ZIndex(1));
    ui.send(higher, WidgetMessage::ZIndex(2));
    ui.send(image, WidgetMessage::Visibility(false));
    ui.send(image, WidgetMessage::Visibility(true));
    while ui.poll_message_queue().processed_messages != 0 {}
    ui.update(size, 0.0, &Default::default());
    assert_eq!(
        ui[probe].children(),
        &[image.to_base::<UiNode>(), higher.to_base::<UiNode>()]
    );
    assert_eq!(ui[probe].changes, [false, true]);
    assert_eq!(ui[probe].updates, 1);
    assert!(!ui.drawing_context.render_data.command_buffer.is_empty());
    drop(owner);
    while ui.poll_message_queue().processed_messages != 0 {}
    assert!(!ui.nodes().is_valid_handle(image.to_base::<UiNode>()));
}

#[test]
fn scaled_window_input_delivers_button_click_and_releases_focus() {
    use fyrox_ui::{
        button::{ButtonBuilder, ButtonMessage},
        popup::{PopupBuilder, PopupMessage},
    };
    use winit::{
        dpi::{PhysicalPosition, PhysicalSize},
        event::{DeviceId, ElementState, MouseButton, WindowEvent},
    };
    let mut system = super::UISystem::default();
    let ui = system.widgets();
    let button = ButtonBuilder::new(
        WidgetBuilder::new()
            .with_width(20.)
            .with_height(16.)
            .with_desired_position(Vector2::new(10., 8.)),
    )
    .build(&mut ui.build_ctx());
    let popup = PopupBuilder::new(WidgetBuilder::new().with_width(8.).with_height(8.))
        .build(&mut ui.build_ctx());
    ui.send(popup, PopupMessage::Open);
    while ui.poll_message_queue().processed_messages != 0 {}
    ui.update(Vector2::new(80., 60.), 0., &Default::default());
    assert!(*ui[popup].is_open);
    let device_id = DeviceId::dummy();
    let size = PhysicalSize::new(160, 120);
    let mouse = |state| WindowEvent::MouseInput {
        device_id,
        button: MouseButton::Left,
        state,
    };
    let cursor = |x, y| WindowEvent::CursorMoved {
        device_id,
        position: PhysicalPosition::new(x, y),
    };
    let mut gameplay = crate::engine::shared_systems::input::InputSystem::new();
    use crate::engine::world::input::{WorldInput, UiInput, ActionProfile};
    let profile = ActionProfile::parse(br#"{"actions":[{"name":"fire","type":"button","bindings":["mouse.Left"]}]}"#).unwrap();
    let fire = profile.require_button("fire").unwrap();
    let mut input = WorldInput::new(profile.into(), "test".into(), true);
    input.set_cursor_enabled(true);
    let mut route = |event: WindowEvent, system: &mut super::UISystem| {
        gameplay.reset_input();
        gameplay.window_event(&event, size);
        input.update_actions_from(gameplay.raw_events());
        input.feed_ui(gameplay.raw_events(), UiInput::All);
        input.begin_step(Some(system));
        if let WindowEvent::MouseInput { state: ElementState::Pressed, .. } = event {
            assert!(input.just_pressed(fire));
        }
    };
    let clicked = |system: &super::UISystem| {
        system
            .events()
            .iter()
            .filter(|m| {
                m.destination() == button.to_base::<UiNode>()
                    && matches!(m.data(), Some(ButtonMessage::Click))
            })
            .count()
    };

    route(cursor(120., 90.), &mut system);
    route(mouse(ElementState::Pressed), &mut system);
    assert!(!*system.widgets()[popup].is_open);
    route(cursor(40., 32.), &mut system);
    route(mouse(ElementState::Released), &mut system);
    assert_eq!(clicked(&system), 0);
    route(mouse(ElementState::Pressed), &mut system);
    route(mouse(ElementState::Released), &mut system);
    assert_eq!(clicked(&system), 1);
    route(mouse(ElementState::Pressed), &mut system);
    route(WindowEvent::Focused(false), &mut system);
    route(cursor(40., 32.), &mut system);
    // A late release from before focus loss has no owner.
    route(mouse(ElementState::Released), &mut system);
    assert_eq!(clicked(&system), 1);
    assert!(!input.pressed(fire));
    let ui = system.widgets();
    assert_eq!(ui.keyboard_focus(), ui.root());
    assert!(ui.captured_node().is_none());
}

#[test]
fn textbox_edits_preserve_unicode_character_order_and_caret() {
    use fyrox_ui::{
        formatted_text::WrapMode,
        message::{KeyCode, KeyboardModifiers, OsEvent},
        text_box::TextBoxBuilder,
    };
    let size = Vector2::new(200., 80.);
    let mut ui = UserInterface::new(size);
    for wrap in [WrapMode::NoWrap, WrapMode::Letter, WrapMode::Word] {
        let field =
            TextBoxBuilder::new(WidgetBuilder::new().with_width(size.x).with_height(size.y))
                .with_wrap(wrap)
                .with_multiline(true)
                .build(&mut ui.build_ctx());
        ui.update(size, 0., &Default::default());
        let send = |ui: &mut UserInterface, message| {
            ui.send(field, message);
            while ui.poll_message_queue().processed_messages != 0 {}
        };
        send(&mut ui, WidgetMessage::Text("abc".into()));
        assert_eq!(ui[field].text(), "abc");
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowLeft));
        send(&mut ui, WidgetMessage::Text("ёж".into()));
        assert_eq!(ui[field].text(), "abёжc");
        ui.process_os_event(&OsEvent::KeyboardModifiers(KeyboardModifiers {
            shift: true,
            ..Default::default()
        }));
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowLeft));
        ui.process_os_event(&OsEvent::KeyboardModifiers(Default::default()));
        send(&mut ui, WidgetMessage::Text("λ".into()));
        assert_eq!(ui[field].text(), "abёλc");
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::Backspace));
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::Enter));
        send(&mut ui, WidgetMessage::Text("猫".into()));
        assert_eq!(ui[field].text(), "abё\n猫c");
        assert_eq!(
            ui[field].position_to_char_index_unclamped(*ui[field].caret_position),
            Some(5)
        );
        for _ in 0..2 {
            send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowLeft));
        }
        assert_eq!(
            ui[field].position_to_char_index_unclamped(*ui[field].caret_position),
            Some(3)
        );
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowRight));
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::Backspace));
        assert_eq!(ui[field].text(), "abё猫c");
        send(&mut ui, WidgetMessage::KeyDown(KeyCode::End));
        for _ in 0..5 {
            send(&mut ui, WidgetMessage::KeyDown(KeyCode::Backspace));
        }
        assert!(ui[field].text().is_empty());
    }
}

#[test]
fn textbox_preserves_edits_and_selection_when_pending_font_wraps_the_text() {
    use fyrox_ui::{
        font::FontResource, formatted_text::WrapMode, message::{KeyCode, KeyboardModifiers, OsEvent},
        text_box::TextBoxBuilder,
    };
    let size = Vector2::new(100., 100.);
    let mut ui = UserInterface::new(size);
    ui.render_mode = fyrox_ui::RenderMode::OnChanges;
    let font = FontResource::new_pending(Default::default(), Default::default());
    let field = TextBoxBuilder::new(WidgetBuilder::new().with_width(24.).with_height(100.))
        .with_font(font.clone()).with_wrap(WrapMode::Letter).with_multiline(true)
        .build(&mut ui.build_ctx());
    let send = |ui: &mut UserInterface, message| {
        ui.send(field, message);
        while ui.poll_message_queue().processed_messages != 0 {}
    };
    ui.update(size, 0., &Default::default());
    send(&mut ui, WidgetMessage::Text("абв".into()));
    assert_eq!(ui[field].text(), "абв");
    send(&mut ui, WidgetMessage::KeyDown(KeyCode::Enter));
    send(&mut ui, WidgetMessage::Text("кошки".into()));
    ui.process_os_event(&OsEvent::KeyboardModifiers(KeyboardModifiers { shift: true, ..Default::default() }));
    send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowLeft));
    send(&mut ui, WidgetMessage::KeyDown(KeyCode::ArrowLeft));
    ui.process_os_event(&OsEvent::KeyboardModifiers(Default::default()));
    ui.update(size, 0., &Default::default());
    assert_eq!(ui[field].text(), "абв\nкошки");
    assert_eq!(ui[field].position_to_char_index_unclamped(*ui[field].caret_position), Some(7));

    font.into_untyped().commit_ok(ui.default_font.data_ref().clone());
    ui.update(size, 0., &Default::default());
    ui.update(size, 0., &Default::default());
    assert!(ui[field].formatted_text.borrow().get_lines().len() > 2);
    assert!(!ui[field].formatted_text.borrow().get_glyphs().is_empty());
    assert_eq!(ui[field].position_to_char_index_unclamped(*ui[field].caret_position), Some(7));
    send(&mut ui, WidgetMessage::Text("ка".into()));
    assert_eq!(ui[field].text(), "абв\nкошка");
}

#[test]
fn cached_image_commands_follow_inherited_opacity() {
    let size = Vector2::new(80., 60.);
    let mut ui = UserInterface::new(size);
    ui.render_mode = fyrox_ui::RenderMode::OnChanges;
    let ctx = &mut ui.build_ctx();
    let image = ImageBuilder::new(WidgetBuilder::new().with_width(12.).with_height(12.)).build(ctx);
    let inner = CanvasBuilder::new(WidgetBuilder::new().with_child(image)).build(ctx);
    let panel = CanvasBuilder::new(WidgetBuilder::new().with_child(inner)).build(ctx);
    let opacity = |ui: &mut UserInterface| {
        while ui.poll_message_queue().processed_messages != 0 {}
        ui.update(size, 0., &Default::default());
        ui[image]
            .render_data_set
            .borrow()
            .draw_result
            .command_buffer[0]
            .opacity
    };
    assert_eq!(opacity(&mut ui), 1.);
    ui.send(panel, WidgetMessage::Opacity(Some(0.25)));
    assert_eq!(opacity(&mut ui), 0.25);
    ui[inner].set_opacity(Some(0.75));
    assert_eq!(opacity(&mut ui), 0.75);
    ui[panel].set_opacity(None);
    assert_eq!(opacity(&mut ui), 0.75);
    ui[panel].set_enabled(false);
    assert_eq!(opacity(&mut ui), 0.4);
    ui[panel].set_enabled(true);
    ui[inner].set_opacity(None);
    assert_eq!(opacity(&mut ui), 1.);
}

#[test]
fn stationary_pointer_reacquires_scroll_thumb_after_cancellation() {
    use super::super::input::WorldInput;
    use fyrox_ui::scroll_bar::ScrollBarBuilder;
    use winit::event::{ElementState, MouseButton};

    let size = Vector2::new(240., 60.);
    let mut system = super::UISystem::default();
    let ui = system.widgets();
    let bar = ScrollBarBuilder::new(WidgetBuilder::new().with_width(220.).with_height(30.))
        .with_value(45.)
        .build(&mut ui.build_ctx());
    ui.update(size, 0., &Default::default());
    while ui.poll_message_queue().processed_messages != 0 {}
    ui.update(size, 0., &Default::default());
    let thumb = *ui[bar].indicator;
    let center = ui[thumb].screen_bounds().center();
    let uv = glam::Vec2::new(center.x / size.x, center.y / size.y);
    let mut input = WorldInput::new(Default::default(), "scroll".into(), true);
    input.set_cursor_enabled(true);
    input.set_cursor_position(uv);
    input.cursor_button(MouseButton::Left, ElementState::Pressed);
    input.begin_step(Some(&mut system));
    assert!(system.widgets()[bar].is_dragging);
    assert_eq!(system.widgets().captured_node(), thumb);
    let value = *system.widgets()[bar].value;

    input.set_cursor_enabled(false);
    input.begin_step(Some(&mut system));
    assert!(!system.widgets()[bar].is_dragging);
    assert!(!system.pointer_over_widget());
    input.set_cursor_enabled(true);
    input.begin_step(Some(&mut system));
    assert!(system.pointer_over_widget());
    assert_eq!(system.widgets().picked_node(), thumb);
    assert!(system.widgets().captured_node().is_none());
    input.set_cursor_position(uv + glam::Vec2::new(2. / size.x, 0.));
    input.begin_step(Some(&mut system));
    assert_eq!(*system.widgets()[bar].value, value);
}

#[test]
fn disabling_pointer_removes_drag_preview_and_its_children() {
    use super::super::input::WorldInput;
    use winit::event::{ElementState, MouseButton};
    let size = Vector2::new(80., 60.);
    let mut system = super::UISystem::default();
    let ui = system.widgets();
    let ctx = &mut ui.build_ctx();
    let child = ImageBuilder::new(WidgetBuilder::new().with_width(8.).with_height(8.)).build(ctx);
    let source = ImageBuilder::new(
        WidgetBuilder::new()
            .with_width(40.)
            .with_height(30.)
            .with_allow_drag(true)
            .with_child(child),
    )
    .build(ctx);
    ui.update(size, 0., &Default::default());
    let initial = ui.nodes().pair_iter().count();
    let mut input = WorldInput::new(Default::default(), "drag".into(), true);
    let uv = |x, y| glam::Vec2::new(x / size.x, y / size.y);
    input.set_cursor_enabled(true);
    input.set_cursor_position(uv(4., 4.));
    input.cursor_button(MouseButton::Left, ElementState::Pressed);
    input.set_cursor_position(uv(16., 8.));
    input.begin_step(Some(&mut system));
    assert_eq!(system.widgets().nodes().pair_iter().count(), initial + 2);
    input.set_cursor_enabled(false);
    input.begin_step(Some(&mut system));
    assert!(!system
        .events()
        .iter()
        .any(|msg| matches!(msg.data(), Some(WidgetMessage::Drop(_)))));
    let ui = system.widgets();
    assert_eq!(ui.nodes().pair_iter().count(), initial);
    assert_eq!(ui[source].children(), &[child.to_base::<UiNode>()]);
}

#[test]
fn mixed_pointer_and_window_text_resolve_focus_in_submission_order() {
    use super::super::input::{UiInput::*, WorldInput};
    use crate::engine::shared_systems::input::RawEvent;
    use fyrox_ui::{
        button::{ButtonBuilder, ButtonMessage},
        text_box::TextBoxBuilder,
    };
    use glam::Vec2;
    use winit::{
        event::{DeviceId, ElementState::*, MouseButton::Left},
        keyboard::{KeyCode, ModifiersState, PhysicalKey},
    };
    let mut system = super::UISystem::default();
    let ui = system.widgets();
    let ctx = &mut ui.build_ctx();
    let field = |x| {
        WidgetBuilder::new()
            .with_width(72.)
            .with_height(40.)
            .with_desired_position(Vector2::new(x, 0.))
    };
    let a = TextBoxBuilder::new(field(0.)).build(ctx);
    let b = TextBoxBuilder::new(field(80.)).build(ctx);
    let button = ButtonBuilder::new(field(160.)).build(ctx);
    ui.update(Vector2::new(240., 60.), 0., &Default::default());
    let mut input = WorldInput::new(Default::default(), "UI".into(), true);
    let device = DeviceId::dummy();
    let cursor = |x| RawEvent::Cursor {
        device,
        uv: Vec2::new(x, 0.25),
    };
    let mouse = |state| RawEvent::Mouse {
        device,
        button: Left,
        state,
    };
    let key = |code, text: &str, state, repeat| RawEvent::Key {
        device,
        key: PhysicalKey::Code(code),
        state,
        repeat,
        text: Some(text.into()),
    };
    input.set_cursor_enabled(true);
    input.feed_ui(&[cursor(0.1), mouse(Pressed), mouse(Released)], OnlyPointer);
    input.begin_step(Some(&mut system));
    let packet = [
        key(KeyCode::KeyA, "А", Pressed, false),
        key(KeyCode::KeyA, "", Released, false),
        cursor(0.45),
        mouse(Pressed),
        mouse(Released),
        key(KeyCode::KeyB, "Б", Pressed, false),
        key(KeyCode::KeyB, "Б", Pressed, true),
        key(KeyCode::KeyB, "", Released, false),
    ];
    input.feed_ui(&packet, All);
    input.begin_step(Some(&mut system));
    assert_eq!(system.widgets()[a].text(), "А");
    assert_eq!(system.widgets()[b].text(), "ББ");

    input.set_cursor_position(Vec2::new(0.25, 0.25));
    input.cursor_button(Left, Pressed);
    input.cursor_button(Left, Released);
    input.feed_ui(&packet, WithoutPointer);
    input.begin_step(Some(&mut system));
    assert_eq!(system.widgets()[a].text(), "ААББ");
    assert_eq!(system.widgets()[b].text(), "ББ");
    input.feed_ui(
        &[
            RawEvent::Modifiers(ModifiersState::SHIFT),
            key(KeyCode::ArrowLeft, "", Pressed, false),
            key(KeyCode::ArrowLeft, "", Released, false),
            RawEvent::Modifiers(ModifiersState::empty()),
            RawEvent::Text("猫".into()),
        ],
        WithoutPointer,
    );
    input.begin_step(Some(&mut system));
    assert_eq!(system.widgets()[a].text(), "ААБ猫");

    // Cancelling a textbox drag leaves the caret usable for editing.
    input.cursor_button(Left, Pressed);
    input.set_cursor_enabled(false);
    input.feed_ui(&[RawEvent::Text("!".into())], WithoutPointer);
    input.begin_step(Some(&mut system));
    assert_eq!(system.widgets().keyboard_focus(), a.to_base::<UiNode>());
    assert!(!system.widgets()[a].selecting && system.widgets().captured_node().is_none());
    assert!(system.widgets()[a].text().contains('!'));
    input.set_cursor_enabled(true);
    input.feed_ui(&[cursor(0.8), mouse(Pressed)], OnlyPointer);
    input.set_cursor_enabled(false);
    input.set_cursor_enabled(true);
    input.feed_ui(&[mouse(Released)], OnlyPointer);
    input.begin_step(Some(&mut system));
    let clicks = |ui: &super::UISystem| {
        ui.events()
            .iter()
            .filter(|m| {
                m.destination() == button.to_base::<UiNode>()
                    && matches!(m.data(), Some(ButtonMessage::Click))
            })
            .count()
    };
    assert_eq!(clicks(&system), 0);
    input.cursor_button(Left, Pressed);
    input.cursor_button(Left, Released);
    input.begin_step(Some(&mut system));
    assert_eq!(clicks(&system), 1);
    system.events.clear();
    input.begin_step(Some(&mut system));
    assert_eq!(clicks(&system), 0);
    input.set_cursor_position(Vec2::new(0.25, 0.25));
    input.cursor_button(Left, Pressed);
    input.cursor_button(Left, Released);
    input.begin_step(Some(&mut system));
    assert!(system.has_keyboard_focus());
    let unplug = RawEvent::Disconnected(crate::engine::shared_systems::input::InputDevice::Window(
        device,
    ));
    input.feed_ui(&[unplug], OnlyPointer);
    input.begin_step(Some(&mut system));
    assert!(!system.has_keyboard_focus());
    assert!(system.pointer_over_widget());
    input.cursor_button(Left, Pressed);
    input.cursor_button(Left, Released);
    input.begin_step(Some(&mut system));
    assert!(system.has_keyboard_focus());
    input.release_keyboard_focus();
    input.begin_step(Some(&mut system));
    assert!(!system.has_keyboard_focus());
}
