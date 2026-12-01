// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::UISystem;
use fyrox_core::algebra::Vector2;
use fyrox_ui::message::{self, OsEvent};
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::{self, WindowEvent},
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

impl UISystem {
    pub(crate) fn window_event(&mut self, event: &WindowEvent, window: PhysicalSize<u32>) -> bool {
        let Some(ui) = self.widgets.as_deref_mut() else {
            return false;
        };
        let scale = ui.screen_size().component_div(&Vector2::new(
            window.width.max(1) as f32,
            window.height.max(1) as f32,
        ));
        let position =
            |p: PhysicalPosition<f64>| Vector2::new(p.x as f32, p.y as f32).component_mul(&scale);
        let state = |s: event::ElementState| {
            if s.is_pressed() {
                message::ButtonState::Pressed
            } else {
                message::ButtonState::Released
            }
        };
        let translated = match event {
            WindowEvent::Focused(false) => {
                ui.window_focus_lost();
                return false;
            }
            WindowEvent::MouseInput {
                button, state: s, ..
            } => OsEvent::MouseInput {
                button: match button {
                    event::MouseButton::Left => message::MouseButton::Left,
                    event::MouseButton::Right => message::MouseButton::Right,
                    event::MouseButton::Middle => message::MouseButton::Middle,
                    event::MouseButton::Back => message::MouseButton::Back,
                    event::MouseButton::Forward => message::MouseButton::Forward,
                    event::MouseButton::Other(n) => message::MouseButton::Other(*n),
                },
                state: state(*s),
            },
            WindowEvent::CursorMoved { position: p, .. } => OsEvent::CursorMoved {
                position: position(*p),
            },
            WindowEvent::ModifiersChanged(mods) => {
                let mods = mods.state();
                OsEvent::KeyboardModifiers(message::KeyboardModifiers {
                    alt: mods.alt_key(),
                    shift: mods.shift_key(),
                    control: mods.control_key(),
                    system: mods.super_key(),
                })
            }
            WindowEvent::KeyboardInput { event, .. } => OsEvent::KeyboardInput {
                button: key(event.physical_key),
                state: state(event.state),
                text: event.text.as_deref().unwrap_or_default().to_owned(),
            },
            WindowEvent::MouseWheel { delta, .. } => match delta {
                event::MouseScrollDelta::LineDelta(x, y) => OsEvent::MouseWheel(*x, *y),
                event::MouseScrollDelta::PixelDelta(p) => {
                    let p = position(*p);
                    OsEvent::MouseWheel(p.x, p.y)
                }
            },
            WindowEvent::Touch(touch) => OsEvent::Touch {
                id: touch.id,
                location: position(touch.location),
                phase: match touch.phase {
                    event::TouchPhase::Started => message::TouchPhase::Started,
                    event::TouchPhase::Moved => message::TouchPhase::Moved,
                    event::TouchPhase::Ended => message::TouchPhase::Ended,
                    event::TouchPhase::Cancelled => message::TouchPhase::Cancelled,
                },
                force: touch
                    .force
                    .map(|f| message::Force::Normalized(f.normalized().to_be_bytes())),
            },
            _ => return false,
        };
        let target = match &translated {
            OsEvent::KeyboardInput { .. } => ui.keyboard_focus(),
            OsEvent::KeyboardModifiers(_) => ui.root(),
            OsEvent::CursorMoved { position } => ui.hit_test(*position),
            OsEvent::Touch { location, .. } => ui.hit_test(*location),
            _ => ui.hit_test(ui.cursor_position()),
        };
        let has_target = target.is_some() && target != ui.root();
        if !has_target {
            if let OsEvent::MouseInput {
                state: message::ButtonState::Pressed,
                button,
            } = translated
            {
                ui.process_background_mouse_press(button);
                return false;
            }
        }
        ui.process_os_event(&translated) && has_target
    }
}
