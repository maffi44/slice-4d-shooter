// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod input;

#[derive(Default)]
pub struct UISystem {
    widgets: Option<Box<fyrox_ui::UserInterface>>,
    graphical: bool,
    events: Vec<fyrox_ui::message::UiMessage>,
}

impl UISystem {
    pub(super) fn new(graphical: bool) -> Self {
        Self {
            graphical,
            ..Default::default()
        }
    }
    /// Actor-owned subtrees live in this world's Fyrox pool in both execution modes.
    pub fn widgets(&mut self) -> &mut fyrox_ui::UserInterface {
        self.widgets.get_or_insert_with(|| {
            Box::new(if self.graphical {
                let mut ui = fyrox_ui::UserInterface::new(Default::default());
                ui.render_mode = fyrox_ui::RenderMode::OnChanges;
                ui
            } else {
                fyrox_ui::UserInterface::new_headless()
            })
        })
    }

    /// Widget notifications delivered to actors in this tick, in Fyrox queue order.
    #[allow(dead_code)] // Interactive actors inspect messages addressed to their owned handles.
    pub fn events(&self) -> &[fyrox_ui::message::UiMessage] {
        &self.events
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
        render: Option<&mut super::render::WorldRenderSystem>,
        dt: f32,
    ) {
        self.events.clear();
        self.dispatch();
        let Some(ui) = self.widgets.as_deref_mut() else {
            return;
        };
        let size = render
            .as_ref()
            .map_or_else(Default::default, |r| r.ui_size());
        if ui.screen_size() != size {
            ui.invalidate_layout();
            ui.need_render = true;
        }
        ui.update(size, dt, &Default::default());
        if let Some(render) = render {
            if ui.need_render {
                render.publish_hud(ui);
                ui.need_render = false;
            }
        }
    }
}

#[cfg(test)]
mod tests;
