// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::UISystem;
use crate::engine::shared_systems::{
    input::{InputDevice, RawEvent},
    render::WorldOutputInfo,
};
use fyrox_core::algebra::Vector2;
use fyrox_ui::message::{self, OsEvent};
use glam::Vec2;
use winit::{
    event::{self, ElementState, MouseButton},
    keyboard::PhysicalKey,
};

fn key(code: PhysicalKey) -> message::KeyCode {
    use winit::keyboard::KeyCode;
    macro_rules! translate {
        ($($key:ident),*) => { match code {
            $(PhysicalKey::Code(KeyCode::$key) => message::KeyCode::$key,)*
            _ => message::KeyCode::Unknown,
        }};
    }
    translate!(
        Backquote,
        Backslash,
        BracketLeft,
        BracketRight,
        Comma,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Equal,
        IntlBackslash,
        IntlRo,
        IntlYen,
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Minus,
        Period,
        Quote,
        Semicolon,
        Slash,
        AltLeft,
        AltRight,
        Backspace,
        CapsLock,
        ContextMenu,
        ControlLeft,
        ControlRight,
        Enter,
        SuperLeft,
        SuperRight,
        ShiftLeft,
        ShiftRight,
        Space,
        Tab,
        Convert,
        KanaMode,
        Lang1,
        Lang2,
        Lang3,
        Lang4,
        Lang5,
        NonConvert,
        Delete,
        End,
        Help,
        Home,
        Insert,
        PageDown,
        PageUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ArrowUp,
        NumLock,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadAdd,
        NumpadBackspace,
        NumpadClear,
        NumpadClearEntry,
        NumpadComma,
        NumpadDecimal,
        NumpadDivide,
        NumpadEnter,
        NumpadEqual,
        NumpadHash,
        NumpadMemoryAdd,
        NumpadMemoryClear,
        NumpadMemoryRecall,
        NumpadMemoryStore,
        NumpadMemorySubtract,
        NumpadMultiply,
        NumpadParenLeft,
        NumpadParenRight,
        NumpadStar,
        NumpadSubtract,
        Escape,
        Fn,
        FnLock,
        PrintScreen,
        ScrollLock,
        Pause,
        BrowserBack,
        BrowserFavorites,
        BrowserForward,
        BrowserHome,
        BrowserRefresh,
        BrowserSearch,
        BrowserStop,
        Eject,
        LaunchApp1,
        LaunchApp2,
        LaunchMail,
        MediaPlayPause,
        MediaSelect,
        MediaStop,
        MediaTrackNext,
        MediaTrackPrevious,
        Power,
        Sleep,
        AudioVolumeDown,
        AudioVolumeMute,
        AudioVolumeUp,
        WakeUp,
        Meta,
        Hyper,
        Turbo,
        Abort,
        Resume,
        Suspend,
        Again,
        Copy,
        Cut,
        Find,
        Open,
        Paste,
        Props,
        Select,
        Undo,
        Hiragana,
        Katakana,
        F1,
        F2,
        F3,
        F4,
        F5,
        F6,
        F7,
        F8,
        F9,
        F10,
        F11,
        F12,
        F13,
        F14,
        F15,
        F16,
        F17,
        F18,
        F19,
        F20,
        F21,
        F22,
        F23,
        F24,
        F25,
        F26,
        F27,
        F28,
        F29,
        F30,
        F31,
        F32,
        F33,
        F34,
        F35
    )
}

fn button_state(s: ElementState) -> message::ButtonState {
    if s.is_pressed() {
        message::ButtonState::Pressed
    } else {
        message::ButtonState::Released
    }
}

impl UISystem {
    pub fn has_keyboard_focus(&self) -> bool {
        self.widgets
            .as_deref()
            .is_some_and(|ui| ui.keyboard_focus().is_some() && ui.keyboard_focus() != ui.root())
    }

    pub fn pointer_over_widget(&self) -> bool {
        self.widgets.as_deref().is_some_and(|ui| {
            let target = ui.picked_node();
            ui.captured_node().is_some() || (target.is_some() && target != ui.root())
        })
    }

    pub(in crate::engine::world) fn cancel_pointer(&mut self) {
        self.pointer_device = None;
        self.pointer_buttons.clear();
        self.touches.clear();
        if let Some(ui) = self.widgets.as_deref_mut() {
            ui.cancel_pointer();
        }
    }

    pub(in crate::engine::world) fn release_keyboard_focus(&mut self) {
        self.keyboards.clear();
        self.keys.clear();
        if let Some(ui) = self.widgets.as_deref_mut() {
            ui.keyboard_focus_lost();
        }
    }

    pub(in crate::engine::world) fn restore_cursor_position(
        &mut self,
        uv: Vec2,
        displayed: Option<WorldOutputInfo>,
    ) {
        let Some(ui) = self.widgets.as_deref() else {
            return;
        };
        let size = displayed.map_or(ui.screen_size(), |i| {
            Vector2::new(i.size.x as f32, i.size.y as f32)
        });
        if size != ui.screen_size()
            || ui.picked_node().is_none()
            || ui.cursor_position() != Vector2::new(uv.x, uv.y).component_mul(&size)
        {
            self.cursor_position(uv, displayed, self.pointer_device);
        }
    }

    pub(in crate::engine::world) fn cursor_position(
        &mut self,
        uv: Vec2,
        displayed: Option<WorldOutputInfo>,
        device: Option<event::DeviceId>,
    ) {
        self.pointer_device = device;
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        if let Some(info) = displayed {
            let size = Vector2::new(info.size.x as f32, info.size.y as f32);
            if size != ui.screen_size() {
                ui.invalidate_layout();
                ui.update_layout(size);
                ui.refresh_hit_geometry();
            }
        }
        let position = Vector2::new(uv.x, uv.y).component_mul(&ui.screen_size());
        ui.process_os_event(&OsEvent::CursorMoved { position });
    }

    pub(in crate::engine::world) fn cursor_button(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) {
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        let fyrox_button = match button {
            MouseButton::Left => message::MouseButton::Left,
            MouseButton::Right => message::MouseButton::Right,
            MouseButton::Middle => message::MouseButton::Middle,
            MouseButton::Back => message::MouseButton::Back,
            MouseButton::Forward => message::MouseButton::Forward,
            MouseButton::Other(n) => message::MouseButton::Other(n),
        };
        if state.is_pressed() {
            let target = ui.hit_test(ui.cursor_position());
            if target.is_none() || target == ui.root() {
                ui.process_background_mouse_press(fyrox_button);
                return;
            }
            self.pointer_buttons.push(button);
        } else {
            let Some(i) = self.pointer_buttons.iter().position(|b| *b == button) else {
                return;
            };
            self.pointer_buttons.swap_remove(i);
        }
        ui.process_os_event(&OsEvent::MouseInput {
            button: fyrox_button,
            state: button_state(state),
        });
    }

    pub(in crate::engine::world) fn raw_event(&mut self, event: &RawEvent, pointer_enabled: bool) {
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        let translated = match event {
            RawEvent::Focus(false) => {
                self.pointer_device = None;
                self.pointer_buttons.clear();
                self.touches.clear();
                self.keyboards.clear();
                self.keys.clear();
                ui.window_focus_lost();
                return;
            }
            RawEvent::Disconnected(InputDevice::Window(device)) => {
                let lost_touch = self.touches.iter().any(|(id, _)| id == device);
                self.touches.retain(|(id, _)| id != device);
                if self.pointer_device == Some(*device) || lost_touch {
                    self.pointer_device = None;
                    if self.pointer_buttons.is_empty() && self.touches.is_empty() {
                        ui.cancel_pointer();
                    }
                }
                if let Some(i) = self.keyboards.iter().position(|id| id == device) {
                    self.keyboards.swap_remove(i);
                    while let Some(i) = self.keys.iter().position(|(id, _)| id == device) {
                        let (_, physical) = self.keys.remove(i);
                        if !self.keyboards.is_empty()
                            && !self.keys.iter().any(|(_, k)| *k == physical)
                        {
                            ui.process_os_event(&OsEvent::KeyboardInput {
                                button: key(physical),
                                state: message::ButtonState::Released,
                                text: Default::default(),
                            });
                        }
                    }
                    if self.keyboards.is_empty() {
                        ui.keyboard_focus_lost();
                    }
                }
                return;
            }
            RawEvent::Cursor { device, uv } if pointer_enabled => {
                self.cursor_position(*uv, None, Some(*device));
                return;
            }
            RawEvent::Modifiers(mods) => OsEvent::KeyboardModifiers(message::KeyboardModifiers {
                alt: mods.alt_key(),
                shift: mods.shift_key(),
                control: mods.control_key(),
                system: mods.super_key(),
            }),
            RawEvent::Key {
                device,
                key: physical,
                state,
                text,
                repeat,
            } => {
                let source = (*device, *physical);
                if state.is_pressed() {
                    if !self.keys.contains(&source) {
                        if *repeat {
                            return;
                        }
                        if !self.keyboards.contains(device) {
                            self.keyboards.push(*device);
                        }
                        self.keys.push(source);
                    }
                } else {
                    let Some(i) = self.keys.iter().position(|s| *s == source) else {
                        return;
                    };
                    self.keys.swap_remove(i);
                    if self.keys.iter().any(|(_, k)| k == physical) {
                        return;
                    }
                }
                OsEvent::KeyboardInput {
                    button: key(*physical),
                    state: button_state(*state),
                    text: text.as_deref().unwrap_or_default().into(),
                }
            }
            RawEvent::Text(text) => {
                let focus = ui.keyboard_focus();
                if focus.is_some() && focus != ui.root() {
                    ui.post(
                        focus,
                        fyrox_ui::widget::WidgetMessage::Text(text.to_string()),
                    );
                }
                return;
            }
            RawEvent::Wheel {
                delta, window_size, ..
            } if pointer_enabled => match delta {
                event::MouseScrollDelta::LineDelta(x, y) => OsEvent::MouseWheel(*x, *y),
                event::MouseScrollDelta::PixelDelta(p) => OsEvent::MouseWheel(
                    p.x as f32 * ui.screen_size().x / window_size.x,
                    p.y as f32 * ui.screen_size().y / window_size.y,
                ),
            },
            RawEvent::Touch { touch, uv } if pointer_enabled => {
                let source = (touch.device_id, touch.id);
                let existing = self.touches.iter().position(|s| *s == source);
                let phase = match (touch.phase, existing) {
                    (event::TouchPhase::Started, None) => {
                        self.touches.push(source);
                        message::TouchPhase::Started
                    }
                    (event::TouchPhase::Moved, Some(_)) => message::TouchPhase::Moved,
                    (event::TouchPhase::Ended, Some(i)) => {
                        self.touches.swap_remove(i);
                        message::TouchPhase::Ended
                    }
                    (event::TouchPhase::Cancelled, Some(i)) => {
                        self.touches.swap_remove(i);
                        message::TouchPhase::Cancelled
                    }
                    _ => return,
                };
                OsEvent::Touch {
                    id: touch.id,
                    location: Vector2::new(uv.x, uv.y).component_mul(&ui.screen_size()),
                    phase,
                    force: touch
                        .force
                        .map(|f| message::Force::Normalized(f.normalized().to_be_bytes())),
                }
            }
            _ => return,
        };
        ui.process_os_event(&translated);
    }
}
