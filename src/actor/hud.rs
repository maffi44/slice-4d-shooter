// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

//! Game artwork and viewport-relative placement shared by the playable actors.
mod artwork;
use crate::engine::shared_systems::resources::{ResourceLoader, Retention};
pub use artwork::HudPart;
use fyrox_core::{
    algebra::{Vector2, Vector4},
    color::Color,
    math::Rect,
    pool::Handle,
    reflect::prelude::*,
    type_traits::prelude::*,
    visitor::prelude::*,
};
use fyrox_material::{Material, MaterialResource};
use fyrox_ui::{
    brush::Brush,
    draw::{CommandTexture, Draw, DrawingContext},
    message::UiMessage,
    screen::ScreenBuilder,
    texture::TextureResource,
    widget::{Widget, WidgetBuilder, WidgetMaterial},
    Control, RcUiNodeHandle, UiNode, UserInterface,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Reflect, Visit)]
enum Anchor {
    CenterCenter,
    CenterTop,
    CenterDown,
    TopLeft,
    TopRight,
    DownLeft,
    DownRight,
}
#[derive(Clone, Copy, Debug, Reflect, Visit, PartialEq)]
enum Extent {
    Both(f32, f32),
    Width(f32),
    Height(f32),
}
#[derive(Clone, Copy, Debug, Reflect, Visit)]
struct Placement {
    anchor: Anchor,
    position: [f32; 2],
    extent: Extent,
}
impl Placement {
    const fn new(anchor: Anchor, position: [f32; 2], extent: Extent) -> Self {
        Self {
            anchor,
            position,
            extent,
        }
    }
    fn bounds(&self, parent: Vector2<f32>, aspect: f32) -> Rect<f32> {
        let (w, h) = match self.extent {
            Extent::Both(x, y) => (parent.x * x, parent.y * y),
            Extent::Width(x) => (parent.x * x, parent.x * x / aspect),
            Extent::Height(y) => (parent.y * y * aspect, parent.y * y),
        };
        use Anchor::*;
        let dx = match self.anchor {
            TopLeft | DownLeft => 0.,
            TopRight | DownRight => 1.,
            _ => 0.5,
        };
        let dy = match self.anchor {
            TopLeft | TopRight | CenterTop => 0.,
            DownLeft | DownRight | CenterDown => 1.,
            _ => 0.5,
        };
        Rect::new(
            (self.position[0] + 1.) * 0.5 * parent.x - dx * w,
            (1. - self.position[1]) * 0.5 * parent.y - dy * h,
            w,
            h,
        )
    }
}

struct SpriteSpec {
    part: HudPart,
    image: Option<&'static str>,
    placement: Placement,
    aspect: f32,
    parent: Option<HudPart>,
    mask: Option<(&'static str, [f32; 3])>,
    visible: bool,
    layer: usize,
}
impl SpriteSpec {
    const fn new(
        part: HudPart,
        image: Option<&'static str>,
        placement: Placement,
        aspect: f32,
    ) -> Self {
        Self {
            part,
            image,
            placement,
            aspect,
            parent: None,
            mask: None,
            visible: false,
            layer: 0,
        }
    }
    const fn child_of(mut self, parent: HudPart) -> Self {
        self.parent = Some(parent);
        self
    }
    const fn masked(mut self, mask: &'static str, range: [f32; 3]) -> Self {
        self.mask = Some((mask, range));
        self
    }
    const fn visible(mut self) -> Self {
        self.visible = true;
        self
    }
    const fn layer(mut self, z: usize) -> Self {
        self.layer = z;
        self
    }
}

/// Native Fyrox control for proportionally placed game art and its child controls.
#[derive(Clone, Debug, Visit, Reflect, ComponentProvider, TypeUuidProvider)]
#[type_uuid(id = "c986b1cf-b950-4dd7-aacf-04788235fc8b")]
#[reflect(derived_type = "UiNode")]
pub struct HudSprite {
    widget: Widget,
    placement: Placement,
    aspect: f32,
    rotation: f32,
    image: Option<TextureResource>,
    fill: Vector4<f32>,
}
fyrox_ui::define_widget_deref!(HudSprite);
impl Control for HudSprite {
    fn arrange_override(&self, ui: &UserInterface, size: Vector2<f32>) -> Vector2<f32> {
        for &child in self.children() {
            let bounds = ui[child]
                .cast::<HudSprite>()
                .map_or(Rect::new(0., 0., size.x, size.y), |c| {
                    c.placement.bounds(size, c.aspect)
                });
            ui.arrange_node(child, &bounds);
        }
        size
    }
    fn draw(&self, ctx: &mut DrawingContext) {
        let Some(image) = self.image() else { return };
        let size = self.bounding_rect().size;
        let start = ctx.last_vertex_index();
        let (sin, cos) = self.rotation.sin_cos();
        for [u, v] in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] {
            let (x, y) = (u - 0.5, v - 0.5);
            ctx.push_vertex(
                Vector2::new(
                    (0.5 + x * cos + y * sin) * size.x,
                    (0.5 - x * sin + y * cos) * size.y,
                ),
                Vector2::new(u, v),
            );
        }
        ctx.push_triangle(start, start + 1, start + 2);
        ctx.push_triangle(start, start + 2, start + 3);
        ctx.commit(
            self.clip_bounds(),
            Brush::Solid(Color::WHITE),
            CommandTexture::Texture(image.clone()),
            &self.material,
            None,
        );
    }
    fn handle_routed_message(&mut self, ui: &mut UserInterface, msg: &mut UiMessage) {
        self.widget.handle_routed_message(ui, msg);
    }
}
impl HudSprite {
    pub fn alpha(&self) -> f32 {
        self.opacity().unwrap_or(1.)
    }
    pub fn set_alpha(&mut self, alpha: f32) {
        let alpha = alpha.clamp(0., 1.);
        if self.alpha() != alpha {
            self.set_opacity(Some(alpha));
        }
    }
    pub fn set_bar_value(&mut self, value: f32) {
        if self.fill.x != value {
            self.fill.x = value;
            self.material.data_ref().set_property("maskFill", self.fill);
            self.invalidate_visual();
        }
    }
    pub fn set_rotation_around_rect_center(&mut self, angle: f32) {
        if self.rotation != angle {
            self.rotation = angle;
            self.invalidate_visual();
        }
    }
    pub fn set_position(&mut self, pos: glam::Vec2) {
        if self.placement.position != pos.to_array() {
            self.placement.position = pos.to_array();
            self.invalidate_layout();
        }
    }
    pub fn set_relative_height(&mut self, height: f32) {
        if self.placement.extent != Extent::Height(height) {
            self.placement.extent = Extent::Height(height);
            self.invalidate_layout();
        }
    }
    pub fn image(&self) -> Option<&TextureResource> {
        self.image.as_ref()
    }
    pub fn set_image(&mut self, image: TextureResource) {
        self.image = Some(image);
        self.invalidate_visual();
    }
}

struct PreparedSprite {
    spec: &'static SpriteSpec,
    image: Option<TextureResource>,
    mask: Option<TextureResource>,
}
pub struct ActorHud {
    prepared: Vec<PreparedSprite>,
    handles: Arc<[Handle<HudSprite>]>,
    root: Option<RcUiNodeHandle>,
}
impl ActorHud {
    fn prepare(resources: &mut ResourceLoader, groups: &[&'static [SpriteSpec]]) -> Self {
        let prepared = groups
            .iter()
            .flat_map(|group| group.iter())
            .map(|spec| PreparedSprite {
                spec,
                image: spec.image.map(|key| resources.load(key, Retention::WhileUsed)),
                mask: spec.mask.map(|(key, _)| resources.load(key, Retention::WhileUsed)),
            })
            .collect();
        Self {
            prepared,
            handles: Arc::from([]),
            root: None,
        }
    }
    pub fn player(resources: &mut ResourceLoader) -> Self {
        Self::prepare(resources, &[artwork::PLAYER])
    }
    pub fn example(resources: &mut ResourceLoader) -> Self {
        Self::prepare(resources, &[artwork::PLAYER, artwork::EXAMPLE])
    }
    pub fn obstacle(resources: &mut ResourceLoader) -> Self {
        Self::prepare(resources, &[artwork::PLAYER, artwork::OBSTACLE])
    }
    pub fn session(resources: &mut ResourceLoader) -> Self {
        Self::prepare(resources, &[artwork::SESSION])
    }

    pub fn attach(&mut self, ui: Option<&mut UserInterface>, name: &str, layer: usize) {
        let prepared = std::mem::take(&mut self.prepared);
        let Some(ui) = ui else { return };
        let ctx = &mut ui.build_ctx();
        let count = prepared
            .iter()
            .map(|sprite| sprite.spec.part as usize + 1)
            .max()
            .unwrap_or(0);
        let mut handles = vec![Handle::NONE; count];
        let mut roots = Vec::new();
        for PreparedSprite { spec, image, mask } in prepared {
            let mut widget = WidgetBuilder::new()
                .with_name(&format!("{:?}", spec.part))
                .with_visibility(spec.visible)
                .with_z_index(spec.layer)
                .with_clip_to_bounds(false)
                .with_hit_test_visibility(false)
                .build(ctx);
            widget.ignore_layout_rounding = true;
            let mut fill = Vector4::zeros();
            if let (Some(mask), Some((_, [from, to, direction]))) = (mask, spec.mask) {
                let mut material = Material::standard_widget();
                fill = Vector4::new(1., from, to, direction);
                material.bind("fillMask", mask);
                material.set_property("maskFill", fill);
                *widget.material = WidgetMaterial(MaterialResource::new_embedded(material));
            }
            let handle = ctx.add(HudSprite {
                widget,
                placement: spec.placement,
                aspect: spec.aspect,
                rotation: 0.,
                image,
                fill,
            });
            handles[spec.part as usize] = handle;
            if let Some(parent) = spec.parent {
                ctx.link(handle, handles[parent as usize]);
            } else {
                roots.push(handle.to_base());
            }
        }
        let widget = WidgetBuilder::new()
            .with_children(roots)
            .with_hit_test_visibility(false)
            .build(ctx);
        let layout = ctx.add(HudSprite {
            widget,
            placement: Placement::new(Anchor::CenterCenter, [0.; 2], Extent::Both(1., 1.)),
            aspect: 1.,
            rotation: 0.,
            image: None,
            fill: Vector4::zeros(),
        });
        let root = ScreenBuilder::new(
            WidgetBuilder::new()
                .with_name(name)
                .with_z_index(layer)
                .with_child(layout)
                .with_hit_test_visibility(false),
        )
        .build(ctx);
        self.root = Some(RcUiNodeHandle::new(root, ui.sender()));
        self.handles = handles.into();
    }
    pub fn attach_player(
        &mut self,
        id: super::ActorID,
        world: &mut crate::engine::world::WorldContext,
    ) {
        self.attach(world.graphics.as_deref_mut().map(|g| g.ui.widgets()), "Player HUD", 0);
        if self.root.is_none() { return; }
        world.messenger.send_broadcast_message(super::Message {
            from: id,
            remote_sender: false,
            message: super::MessageType::SpecificActorMessage(
                super::SpecificActorMessage::RequestHudState,
            ),
        });
    }

    pub fn handle_message(&self, message: &super::MessageType, ui: &mut UserInterface) -> bool {
        use super::{MessageType, SpecificActorMessage, Team};
        match message {
            MessageType::SpecificActorMessage(SpecificActorMessage::HudScore(red, blue)) => {
                self.view(ui).score(*red, *blue)
            }
            MessageType::SpecificActorMessage(SpecificActorMessage::FlagMarkVisible(
                team,
                visible,
            )) => {
                let part = match team {
                    Team::Red => HudPart::RedFlagMark,
                    Team::Blue => HudPart::BlueFlagMark,
                };
                self.view(ui).part(part).set_visibility(*visible);
            }
            _ => return false,
        }
        true
    }
    pub fn world_view<'a>(&self, graphics: Option<&'a mut crate::engine::world::WorldGraphics>) -> Option<HudView<'a>> {
        graphics.map(|graphics| self.view(graphics.ui.widgets()))
    }

    pub fn view<'a>(&self, ui: &'a mut UserInterface) -> HudView<'a> {
        HudView {
            handles: self.handles.clone(),
            ui,
        }
    }
}

/// The owner can pass a view of its live nodes to a weapon or a gameplay helper.
pub struct HudView<'a> {
    handles: Arc<[Handle<HudSprite>]>,
    pub ui: &'a mut UserInterface,
}
impl HudView<'_> {
    pub fn score(&mut self, red: u32, blue: u32) {
        use HudPart::*;
        for (score, marks) in [
            (
                red,
                [
                    FirstScoreMarkRed,
                    SecondScoreMarkRed,
                    ThirdScoreMarkRed,
                    FinalScoreMarkRed,
                ],
            ),
            (
                blue,
                [
                    FirstScoreMarkBlue,
                    SecondScoreMarkBlue,
                    ThirdScoreMarkBlue,
                    FinalScoreMarkBlue,
                ],
            ),
        ] {
            for (i, mark) in marks.into_iter().enumerate() {
                self.part(mark).set_visibility(i < score as usize);
            }
        }
    }
    pub fn part(&mut self, part: HudPart) -> &mut HudSprite {
        &mut self.ui[self.handles[part as usize]]
    }
}
