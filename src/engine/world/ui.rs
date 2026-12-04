// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod input;

#[derive(Default)]
pub struct UISystem {
    widgets: Option<Box<fyrox_ui::UserInterface>>,
    pointer_device: Option<winit::event::DeviceId>,
    pointer_buttons: Vec<winit::event::MouseButton>,
    keyboards: Vec<winit::event::DeviceId>,
    keys: Vec<(winit::event::DeviceId, winit::keyboard::PhysicalKey)>,
    touches: Vec<(winit::event::DeviceId, u64)>,
    completed_events: Option<usize>,
    events: Vec<fyrox_ui::message::UiMessage>,
}

impl UISystem {
    /// Allocate the native tree on the first graphical caller's request.
    pub fn widgets(&mut self) -> &mut fyrox_ui::UserInterface {
        self.widgets.get_or_insert_with(|| {
            let mut ui = fyrox_ui::UserInterface::new(Default::default());
            ui.render_mode = fyrox_ui::RenderMode::OnChanges;
            Box::new(ui)
        })
    }

    /// Widget notifications delivered to actors in this tick, in Fyrox queue order.
    #[allow(dead_code)] // Interactive actors inspect messages addressed to their owned handles.
    pub fn events(&self) -> &[fyrox_ui::message::UiMessage] {
        &self.events[..self.completed_events.unwrap_or(self.events.len())]
    }

    /// Retain notifications produced after the previous actor phase for the next one.
    pub(super) fn begin_input(&mut self) {
        if let Some(delivered) = self.completed_events.take() {
            self.events.drain(..delivered);
        }
        self.dispatch();
    }

    pub(super) fn dispatch(&mut self) {
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        loop {
            let result = ui.poll_message_queue();
            if let Some(message) = result.message {
                if message.direction() == fyrox_ui::message::MessageDirection::FromWidget {
                    self.events.push(message);
                }
            }
            if result.processed_messages == 0 {
                break;
            }
        }
    }

    pub(crate) fn update_widgets(
        &mut self,
        render: &mut super::render::WorldRenderSystem,
        dt: f32,
    ) {
        self.completed_events = Some(self.events.len());
        self.dispatch();
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        let size = render.ui_size();
        if ui.screen_size() != size {
            ui.invalidate_layout();
            ui.need_render = true;
        }
        ui.update(size, dt, &Default::default());
        if ui.need_render {
            render.publish_hud(ui);
            ui.need_render = false;
        }
    }
}

#[cfg(test)]
mod tests;
