// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use glam::Vec2;
use winit::{
    dpi::PhysicalSize,
    event::{
        DeviceEvent, DeviceId, ElementState, Ime, MouseButton, MouseScrollDelta, Touch, WindowEvent,
    },
    keyboard::{ModifiersState, PhysicalKey, SmolStr},
};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum InputDevice {
    Window(DeviceId),
    Gamepad(usize),
}

#[derive(Clone, Debug)]
pub enum RawEvent {
    Key {
        device: DeviceId,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
        text: Option<SmolStr>,
    },
    Text(SmolStr),
    Modifiers(ModifiersState),
    Cursor {
        device: DeviceId,
        uv: Vec2,
    },
    Mouse {
        device: DeviceId,
        button: MouseButton,
        state: ElementState,
    },
    Motion {
        device: DeviceId,
        delta: Vec2,
    },
    Wheel {
        device: DeviceId,
        delta: MouseScrollDelta,
        window_size: Vec2,
    },
    Touch {
        touch: Touch,
        uv: Vec2,
    },
    Focus(bool),
    PadButton {
        device: usize,
        button: gilrs::Button,
        state: ElementState,
    },
    PadAxis {
        device: usize,
        axis: gilrs::Axis,
        value: f32,
    },
    Disconnected(InputDevice),
}

pub struct InputSystem {
    events: Vec<RawEvent>,
    pub(in crate::engine) window_ime_requested: bool,
    modifiers: ModifiersState,
    initial_modifiers: ModifiersState,
    gilrs: gilrs::Gilrs,
}

impl InputSystem {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            window_ime_requested: false,
            modifiers: Default::default(),
            initial_modifiers: Default::default(),
            gilrs: gilrs::Gilrs::new().unwrap(),
        }
    }

    pub fn raw_events(&self) -> &[RawEvent] {
        &self.events
    }

    /// The owner routing window text requests composition while its recipient has focus.
    #[allow(dead_code)] // Embedded-screen owner API, exercised by the Vulkan regression.
    pub fn request_window_ime(&mut self) {
        self.window_ime_requested = true;
    }

    /// Seed a newly acquired keyboard route before feeding its first batch.
    #[allow(dead_code)] // Screen owners that transfer routing while a modifier is held.
    pub fn initial_modifiers(&self) -> ModifiersState {
        self.initial_modifiers
    }

    pub(in crate::engine) fn reset_input(&mut self) {
        self.events.clear();
        self.window_ime_requested = false;
        self.initial_modifiers = self.modifiers;
    }

    pub(in crate::engine) fn window_event(&mut self, event: &WindowEvent, size: PhysicalSize<u32>) {
        let window_size = Vec2::new(size.width.max(1) as f32, size.height.max(1) as f32);
        let uv =
            |p: winit::dpi::PhysicalPosition<f64>| Vec2::new(p.x as f32, p.y as f32) / window_size;
        self.events.push(match event {
            WindowEvent::KeyboardInput {
                device_id, event, ..
            } => RawEvent::Key {
                device: *device_id,
                key: event.physical_key,
                state: event.state,
                repeat: event.repeat,
                text: event.text.clone(),
            },
            WindowEvent::Ime(Ime::Commit(text)) => RawEvent::Text(text.as_str().into()),
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
                RawEvent::Modifiers(self.modifiers)
            }
            WindowEvent::MouseInput {
                device_id,
                button,
                state,
            } => RawEvent::Mouse {
                device: *device_id,
                button: *button,
                state: *state,
            },
            WindowEvent::CursorMoved {
                device_id,
                position,
            } => RawEvent::Cursor {
                device: *device_id,
                uv: uv(*position),
            },
            WindowEvent::MouseWheel {
                device_id, delta, ..
            } => RawEvent::Wheel {
                device: *device_id,
                delta: *delta,
                window_size,
            },
            WindowEvent::Touch(touch) => RawEvent::Touch {
                touch: *touch,
                uv: uv(touch.location),
            },
            WindowEvent::Focused(focus) => {
                if !focus {
                    self.modifiers = ModifiersState::empty();
                }
                RawEvent::Focus(*focus)
            }
            _ => return,
        });
    }

    pub(in crate::engine) fn device_event(&mut self, device: DeviceId, event: DeviceEvent) {
        self.events.push(match event {
            DeviceEvent::MouseMotion { delta: (x, y) } => RawEvent::Motion {
                device,
                delta: Vec2::new(x as f32, y as f32),
            },
            DeviceEvent::Removed => RawEvent::Disconnected(InputDevice::Window(device)),
            _ => return,
        });
    }

    pub(super) fn collect_gamepad_input(&mut self) {
        use gilrs::EventType::*;
        use ElementState::{Pressed, Released};
        while let Some(event) = self.gilrs.next_event() {
            let device = usize::from(event.id);
            self.events.push(match event.event {
                ButtonPressed(button, _) => RawEvent::PadButton {
                    device,
                    button,
                    state: Pressed,
                },
                ButtonReleased(button, _) => RawEvent::PadButton {
                    device,
                    button,
                    state: Released,
                },
                AxisChanged(axis, value, _) => RawEvent::PadAxis {
                    device,
                    axis,
                    value,
                },
                Disconnected => RawEvent::Disconnected(InputDevice::Gamepad(device)),
                _ => continue,
            });
        }
    }

    #[cfg(test)]
    pub(crate) fn keyboard_event(
        &mut self,
        key: winit::keyboard::KeyCode,
        state: ElementState,
        repeat: bool,
    ) {
        self.events.push(RawEvent::Key {
            device: DeviceId::dummy(),
            key: PhysicalKey::Code(key),
            state,
            repeat,
            text: None,
        });
    }
}
