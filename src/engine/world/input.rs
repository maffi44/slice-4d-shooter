// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod pointer;
mod profile;
use crate::engine::shared_systems::input::{InputDevice, RawEvent};
use glam::Vec2;
pub use pointer::UiInput;
use pointer::WorldPointer;
pub use profile::{ActionProfile, Axis2Action, ButtonAction, Delta2Action};
use profile::{Binding, Index};
use std::sync::Arc;
use winit::{
    event::{ElementState, MouseScrollDelta},
    keyboard::PhysicalKey,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonEventKind {
    Pressed,
    Released,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonEvent {
    pub action: ButtonAction,
    pub kind: ButtonEventKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Owner,
    Device(InputDevice, Binding),
}

#[derive(Clone, Copy)]
enum Reset {
    Window,
    Device(InputDevice),
    All,
}
impl Reset {
    fn matches(self, source: Source) -> bool {
        match (self, source) {
            (Self::All, _) | (Self::Window, Source::Device(InputDevice::Window(_), _)) => true,
            (Self::Device(id), Source::Device(device, _)) => id == device,
            _ => false,
        }
    }
}

enum Change {
    Button(ButtonAction, Source, bool),
    Axis(Axis2Action, Source, Vec2),
    AxisComponent(Axis2Action, Source, usize, f32),
    Delta(Delta2Action, Vec2),
    Reset(Reset),
    WindowFocusChanged,
}

#[derive(Default, Clone)]
struct ButtonState {
    holds: usize,
    pressed_edge: bool,
    released_edge: bool,
}

impl ButtonState {
    fn change(&mut self, action: ButtonAction, pressed: bool, events: &mut Vec<ButtonEvent>) {
        if pressed {
            self.holds += 1;
            if self.holds != 1 {
                return;
            }
            self.pressed_edge = true;
        } else {
            self.holds -= 1;
            if self.holds != 0 {
                return;
            }
            self.released_edge = true;
        }
        events.push(ButtonEvent {
            action,
            kind: if pressed {
                ButtonEventKind::Pressed
            } else {
                ButtonEventKind::Released
            },
        });
    }
}

/// An owner writes the next step; actors borrow the completed step including during message delivery.
pub struct WorldInput {
    profile: Arc<ActionProfile>,
    pub(super) origin: Arc<str>,
    pending: Vec<Change>,
    holds: Vec<(ButtonAction, Source)>,
    buttons: Vec<ButtonState>,
    events: Vec<ButtonEvent>,
    window_focus_boundary: usize,
    axes: Vec<(Vec2, Source)>,
    sticks: Vec<(Source, Vec2)>,
    deltas: Vec<Vec2>,
    pointer: WorldPointer,
}

impl WorldInput {
    pub(crate) fn new(profile: Arc<ActionProfile>, origin: Arc<str>, graphics: bool) -> Self {
        Self {
            origin,
            pending: Vec::new(),
            holds: Vec::new(),
            buttons: vec![Default::default(); profile.buttons],
            events: Vec::new(),
            window_focus_boundary: 0,
            sticks: Vec::new(),
            axes: vec![(Vec2::ZERO, Source::Owner); profile.axes],
            deltas: vec![Vec2::ZERO; profile.deltas],
            profile,
            pointer: WorldPointer::new(graphics),
        }
    }
    pub fn actions(&self) -> &ActionProfile {
        &self.profile
    }

    fn slot(&self, id: Index) -> usize {
        assert_eq!(
            id.schema, self.profile.id,
            "action belongs to another profile"
        );
        id.slot as usize
    }

    pub fn pressed(&self, id: ButtonAction) -> bool {
        self.buttons[self.slot(id.0)].holds != 0
    }
    pub fn just_pressed(&self, id: ButtonAction) -> bool {
        self.buttons[self.slot(id.0)].pressed_edge
    }
    #[allow(dead_code)] // Release-triggered gameplay and nested-world API.
    pub fn just_released(&self, id: ButtonAction) -> bool {
        self.buttons[self.slot(id.0)].released_edge
    }
    pub fn button_events(&self) -> &[ButtonEvent] {
        &self.events
    }
    /// Whether the OS window changed focus after this event in the submitted input.
    pub fn window_focus_changed_after(&self, button_event_index: usize) -> bool {
        button_event_index < self.window_focus_boundary
    }
    pub fn delta2(&self, id: Delta2Action) -> Vec2 {
        self.deltas[self.slot(id.0)]
    }
    pub fn axis2(&self, id: Axis2Action) -> Vec2 {
        self.axes[self.slot(id.0)].0
    }

    #[allow(dead_code)] // Direct input for a world owner.
    pub fn press(&mut self, id: ButtonAction) {
        self.slot(id.0);
        self.pending.push(Change::Button(id, Source::Owner, true));
    }
    #[allow(dead_code)] // Direct input for a world owner.
    pub fn release(&mut self, id: ButtonAction) {
        self.slot(id.0);
        self.pending.push(Change::Button(id, Source::Owner, false));
    }
    #[allow(dead_code)] // Direct input for a world owner.
    pub fn set_axis2(&mut self, id: Axis2Action, value: Vec2) {
        self.slot(id.0);
        self.pending.push(Change::Axis(id, Source::Owner, value));
    }
    #[allow(dead_code)] // Direct input for a world owner.
    pub fn add_delta2(&mut self, id: Delta2Action, value: Vec2) {
        self.slot(id.0);
        self.pending.push(Change::Delta(id, value));
    }
    #[allow(dead_code)] // An owner disconnecting the entire action route.
    pub fn reset_actions(&mut self) {
        self.pending.push(Change::Reset(Reset::All));
    }

    pub fn update_actions_from(&mut self, raw: &[RawEvent]) {
        for event in raw {
            use RawEvent::*;
            let (binding, device) = match *event {
                Key {
                    device,
                    key: PhysicalKey::Code(code),
                    repeat: false,
                    ..
                } => (Binding::Key(code), InputDevice::Window(device)),
                Mouse { device, button, .. } => {
                    (Binding::Mouse(button), InputDevice::Window(device))
                }
                Motion { device, .. } => (Binding::Motion, InputDevice::Window(device)),
                Wheel { device, delta, .. } => {
                    let binding = match delta {
                        MouseScrollDelta::LineDelta(..) => Binding::WheelLines,
                        MouseScrollDelta::PixelDelta(_) => Binding::WheelPixels,
                    };
                    (binding, InputDevice::Window(device))
                }
                PadButton { device, button, .. } => {
                    (Binding::Pad(button), InputDevice::Gamepad(device))
                }
                PadAxis { device, axis, .. } => {
                    let binding = match axis {
                        gilrs::Axis::LeftStickX | gilrs::Axis::LeftStickY => Binding::LeftStick,
                        gilrs::Axis::RightStickX | gilrs::Axis::RightStickY => Binding::RightStick,
                        _ => continue,
                    };
                    (binding, InputDevice::Gamepad(device))
                }
                Focus(focused) => {
                    if !focused {
                        self.pending.push(Change::Reset(Reset::Window));
                    }
                    self.pending.push(Change::WindowFocusChanged);
                    continue;
                }
                Disconnected(device) => {
                    self.pending.push(Change::Reset(Reset::Device(device)));
                    continue;
                }
                _ => continue,
            };
            let Some(targets) = self.profile.bindings.get(&binding) else {
                continue;
            };
            let source = Source::Device(device, binding);
            for &index in targets {
                self.pending.push(match *event {
                    Key { state, .. } | Mouse { state, .. } | PadButton { state, .. } => {
                        Change::Button(ButtonAction(index), source, state == ElementState::Pressed)
                    }
                    Motion { delta, .. } => Change::Delta(Delta2Action(index), delta * -0.003),
                    Wheel { delta, .. } => {
                        let value = match delta {
                            MouseScrollDelta::LineDelta(x, y) => Vec2::new(x, y),
                            MouseScrollDelta::PixelDelta(p) => Vec2::new(p.x as f32, p.y as f32),
                        };
                        Change::Delta(Delta2Action(index), value)
                    }
                    PadAxis { axis, value, .. } => Change::AxisComponent(
                        Axis2Action(index),
                        source,
                        usize::from(matches!(
                            axis,
                            gilrs::Axis::LeftStickY | gilrs::Axis::RightStickY
                        )),
                        value,
                    ),
                    _ => unreachable!(),
                });
            }
        }
    }

    pub(crate) fn begin_step(&mut self, ui: Option<&mut super::ui::UISystem>) {
        self.window_focus_boundary = 0;
        for event in self.events.drain(..) {
            let button = &mut self.buttons[event.action.0.slot as usize];
            button.pressed_edge = false;
            button.released_edge = false;
        }
        self.deltas.fill(Vec2::ZERO);
        for change in self.pending.drain(..) {
            match change {
                Change::WindowFocusChanged => self.window_focus_boundary = self.events.len(),
                Change::Button(action, source, pressed) => {
                    let held = self.holds.iter().position(|&pair| pair == (action, source));
                    match (pressed, held) {
                        (true, None) => self.holds.push((action, source)),
                        (false, Some(i)) => {
                            self.holds.remove(i);
                        }
                        _ => continue,
                    }
                    self.buttons[action.0.slot as usize].change(action, pressed, &mut self.events);
                }
                Change::Axis(id, source, value) => self.axes[id.0.slot as usize] = (value, source),
                Change::AxisComponent(id, source, component, value) => {
                    let stick = match self.sticks.iter().position(|(device, _)| *device == source) {
                        Some(i) => &mut self.sticks[i].1,
                        None => {
                            self.sticks.push((source, Vec2::ZERO));
                            &mut self.sticks.last_mut().unwrap().1
                        }
                    };
                    stick[component] = value;
                    self.axes[id.0.slot as usize] = (*stick, source);
                }
                Change::Delta(id, value) => self.deltas[id.0.slot as usize] += value,
                Change::Reset(reset) => {
                    self.sticks.retain(|(source, _)| !reset.matches(*source));
                    self.holds.retain(|&(action, source)| {
                        if !reset.matches(source) {
                            return true;
                        }
                        self.buttons[action.0.slot as usize].change(
                            action,
                            false,
                            &mut self.events,
                        );
                        false
                    });
                    for (axis, source) in &mut self.axes {
                        if reset.matches(*source) {
                            *axis = Vec2::ZERO;
                        }
                    }
                }
            }
        }
        self.pointer.begin_step(ui);
    }
}

#[cfg(test)]
mod tests;
