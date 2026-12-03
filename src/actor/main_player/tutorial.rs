// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::{
    shared_systems::resources::ResourceLoader,
    world::{messenger::Messenger, OuterWorldMessage},
};
use fyrox_core::{
    algebra::Vector2, math::Rect, reflect::prelude::*, type_traits::prelude::*, visitor::prelude::*,
};
use fyrox_ui::{
    image::ImageBuilder,
    message::UiMessage,
    screen::ScreenBuilder,
    texture::TextureResource,
    widget::{Widget, WidgetBuilder, WidgetMessage},
    Control, RcUiNodeHandle, UiNode, UserInterface,
};

/// The original tutorial artwork fills the height and crops equally on narrow displays.
#[derive(Clone, Debug, Visit, Reflect, ComponentProvider, TypeUuidProvider)]
#[type_uuid(id = "18e0a2a1-178e-4ce2-8645-a5b76f8ca990")]
#[reflect(derived_type = "UiNode")]
struct TutorialPanel {
    widget: Widget,
}
fyrox_ui::define_widget_deref!(TutorialPanel);

impl Control for TutorialPanel {
    fn arrange_override(&self, ui: &UserInterface, size: Vector2<f32>) -> Vector2<f32> {
        let width = size.y * (16.0 / 9.0);
        let bounds = Rect::new((size.x - width) * 0.5, 0.0, width, size.y);
        for child in self.children() {
            ui.arrange_node(*child, &bounds);
        }
        size
    }

    fn handle_routed_message(&mut self, ui: &mut UserInterface, message: &mut UiMessage) {
        self.widget.handle_routed_message(ui, message);
    }
}

pub(super) struct Tutorial {
    texture: TextureResource,
    root: Option<RcUiNodeHandle>,
}

impl Tutorial {
    pub fn new(resources: &mut ResourceLoader) -> Self {
        Self {
            texture: resources.load(crate::embedded_asset!("textures/tutorial_window.png"), crate::engine::shared_systems::resources::Retention::WhileUsed),
            root: None,
        }
    }

    pub fn attach(&mut self, ui: &mut UserInterface) {
        let ctx = &mut ui.build_ctx();
        let image = ImageBuilder::new(WidgetBuilder::new().with_hit_test_visibility(false))
            .with_texture(self.texture.clone())
            .with_sync_with_texture_size(false)
            .build(ctx);
        let widget = WidgetBuilder::new().with_hit_test_visibility(false).with_child(image).build(ctx);
        let panel = ctx.add(TutorialPanel { widget });
        let root = ScreenBuilder::new(
            WidgetBuilder::new()
                .with_hit_test_visibility(false).with_name("Tutorial").with_z_index(10)
                .with_visibility(false)
                .with_child(panel),
        )
        .build(ctx);
        self.root = Some(RcUiNodeHandle::new(root, ui.sender()));
    }

    fn root(&self) -> &RcUiNodeHandle {
        self.root
            .as_ref()
            .expect("tutorial is attached before player ticks")
    }

    pub fn toggle(&self, ui: &UserInterface) {
        let root = self.root().handle();
        ui.send(root, WidgetMessage::Visibility(!ui[root].visibility()));
    }

    pub fn open_link(
        &self,
        link: crate::actor::ctf_settings_controller::TutorialLink,
        ui: &UserInterface,
        messenger: &mut Messenger,
    ) {
        use crate::actor::ctf_settings_controller::TutorialLink;
        if ui[self.root().handle()].visibility() {
            let url = match link {
                TutorialLink::Video => "https://youtu.be/Pl355uSTBLc",
                TutorialLink::Website => "https://slice4d.info",
            };
            messenger.send_to_outer_world(OuterWorldMessage::OpenLink(url));
        }
    }
}
