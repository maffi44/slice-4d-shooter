// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{RawEvent, WorldInput};
use crate::engine::shared_systems::input::InputDevice;
use crate::engine::{shared_systems::render::WorldOutputInfo, world::ui::UISystem};
use glam::Vec2;
use winit::event::{DeviceId, ElementState, MouseButton};

#[derive(Clone, Copy)]
pub enum UiInput {
    All,
    #[allow(dead_code)] // Embedded screen receiving a synthetic pointer.
    WithoutPointer,
    #[allow(dead_code)] // A separate keyboard recipient.
    OnlyPointer,
}

enum Entry {
    Mode(bool),
    Position(Vec2, Option<WorldOutputInfo>),
    Button(Option<DeviceId>, MouseButton, ElementState),
    Raw(RawEvent),
    KeyboardFocusLost,
}

pub(super) struct WorldPointer {
    graphical: bool,
    enabled: bool,
    requested_mode: Option<bool>,
    displayed: Option<WorldOutputInfo>,
    buttons: CursorButtons,
    position: Vec2,
    pending: Vec<Entry>,
}

#[derive(Default)]
struct CursorButtons {
    held: Vec<(Option<DeviceId>, MouseButton)>,
    events: Vec<(MouseButton, ElementState)>,
}

impl CursorButtons {
    fn change(
        &mut self,
        device: Option<DeviceId>,
        button: MouseButton,
        state: ElementState,
    ) -> bool {
        let was_pressed = self.held.iter().any(|&(_, b)| b == button);
        let source = (device, button);
        match (state, self.held.iter().position(|s| *s == source)) {
            (ElementState::Pressed, None) => self.held.push(source),
            (ElementState::Released, Some(i)) => {
                self.held.remove(i);
            }
            _ => return false,
        }
        if was_pressed != self.held.iter().any(|&(_, b)| b == button) {
            self.events.push((button, state));
            return true;
        }
        false
    }

    fn cancel(&mut self, device: Option<DeviceId>) -> bool {
        let before = self.events.len();
        while let Some(&(source, button)) = self
            .held
            .iter()
            .find(|(id, _)| device.is_none() || *id == device)
        {
            self.change(source, button, ElementState::Released);
        }
        self.events.len() != before
    }
}

impl WorldPointer {
    pub(super) fn new(graphical: bool) -> Self {
        Self {
            graphical,
            enabled: false,
            requested_mode: None,
            displayed: None,
            buttons: Default::default(),
            position: Vec2::ZERO,
            pending: Vec::new(),
        }
    }

    pub(super) fn begin_step(&mut self, mut ui: Option<&mut UISystem>) {
        self.requested_mode = None;
        self.buttons.events.clear();
        if let Some(ui) = &mut ui {
            ui.begin_input();
        }
        for entry in self.pending.drain(..) {
            match entry {
                Entry::Mode(enabled) => {
                    if self.enabled && !enabled {
                        self.buttons.cancel(None);
                        if let Some(ui) = &mut ui {
                            ui.cancel_pointer();
                        }
                    }
                    self.enabled = enabled;
                    if enabled {
                        if let Some(ui) = &mut ui {
                            ui.restore_cursor_position(self.position, self.displayed);
                        }
                    }
                }
                Entry::Position(uv, image) => {
                    self.position = uv;
                    self.displayed = image;
                    if self.enabled {
                        if let Some(ui) = &mut ui {
                            ui.cursor_position(uv, image, None);
                        }
                    }
                }
                Entry::Button(device, button, state)
                    if self.enabled && self.buttons.change(device, button, state) =>
                {
                    if let Some(ui) = &mut ui {
                        ui.restore_cursor_position(self.position, self.displayed);
                        ui.cursor_button(button, state);
                    }
                }
                Entry::KeyboardFocusLost => {
                    if let Some(ui) = &mut ui {
                        ui.release_keyboard_focus();
                    }
                }
                Entry::Raw(event) => {
                    match event {
                        RawEvent::Focus(false) => {
                            self.buttons.cancel(None);
                        }
                        RawEvent::Disconnected(InputDevice::Window(device)) => {
                            if self.buttons.cancel(Some(device)) {
                                if let Some(ui) = &mut ui {
                                    ui.cancel_pointer();
                                }
                            }
                        }
                        _ => {}
                    }
                    if let RawEvent::Cursor { uv, .. } | RawEvent::Touch { uv, .. } = event {
                        self.position = uv;
                        self.displayed = None;
                    }
                    if let Some(ui) = &mut ui {
                        ui.raw_event(&event, self.enabled);
                    }
                }
                _ => {}
            }
            if let Some(ui) = &mut ui {
                ui.dispatch();
            }
        }
    }
}

impl WorldInput {
    pub fn cursor_enabled(&self) -> bool {
        self.pointer.enabled
    }

    /// Last request queued for the next step, including an explicit retry of the current mode.
    pub(in crate::engine) fn pending_cursor_mode(&self) -> Option<bool> {
        self.pointer.requested_mode
    }
    #[allow(dead_code)] // Logical position is available even without graphics.
    pub fn cursor_position(&self) -> Vec2 {
        self.pointer.position
    }
    pub fn set_cursor_enabled(&mut self, enabled: bool) {
        if self.pointer.requested_mode.unwrap_or(self.pointer.enabled) != enabled {
            self.pointer.pending.push(Entry::Mode(enabled));
        }
        self.pointer.requested_mode = Some(enabled);
    }
    #[allow(dead_code)] // Direct pointer for an embedded UI.
    pub fn set_cursor_position(&mut self, uv: Vec2) {
        self.pointer.pending.push(Entry::Position(uv, None));
    }
    /// Use the actual displayed image extent for picking across a pending resize.
    #[allow(dead_code)] // Owner of a rendered screen retains the output info alongside its UV crop.
    pub fn set_cursor_position_on_output(&mut self, uv: Vec2, displayed: WorldOutputInfo) {
        self.pointer
            .pending
            .push(Entry::Position(uv, Some(displayed)));
    }
    #[allow(dead_code)] // Direct pointer for an embedded UI.
    pub fn cursor_button(&mut self, button: MouseButton, state: ElementState) {
        self.pointer
            .pending
            .push(Entry::Button(None, button, state));
    }

    #[allow(dead_code)] // Consumers of a logical pointer in a world with or without a widget tree.
    pub fn cursor_button_events(&self) -> &[(MouseButton, ElementState)] {
        &self.pointer.buttons.events
    }

    #[allow(dead_code)] // Transfer keyboard routing independently of pointer capture.
    pub fn release_keyboard_focus(&mut self) {
        if self.pointer.graphical {
            self.pointer.pending.push(Entry::KeyboardFocusLost);
        }
    }

    pub fn feed_ui(&mut self, raw: &[RawEvent], selection: UiInput) {
        for event in raw {
            let pointer = match event {
                RawEvent::Mouse { .. }
                | RawEvent::Cursor { .. }
                | RawEvent::Touch { .. }
                | RawEvent::Wheel { .. } => true,
                RawEvent::Key { .. } | RawEvent::Text(_) | RawEvent::Modifiers(_) => false,
                RawEvent::Focus(_) | RawEvent::Disconnected(_) => {
                    self.pointer.pending.push(Entry::Raw(event.clone()));
                    continue;
                }
                _ => continue,
            };
            if matches!(
                (selection, pointer),
                (UiInput::OnlyPointer, false) | (UiInput::WithoutPointer, true)
            ) {
                continue;
            }
            if let RawEvent::Mouse {
                device,
                button,
                state,
            } = *event
            {
                self.pointer
                    .pending
                    .push(Entry::Button(Some(device), button, state));
                continue;
            }
            if self.pointer.graphical
                || matches!(event, RawEvent::Cursor { .. } | RawEvent::Touch { .. })
            {
                self.pointer.pending.push(Entry::Raw(event.clone()));
            }
        }
    }
}
