// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;
use fyrox_ui::{
    image::ImageBuilder,
    texture::{Texture, TextureKind, TexturePixelKind},
    widget::WidgetBuilder,
};

pub(in crate::engine::shared_systems::render) fn check_packet_replacement(gpu: &GpuContext) {
    let size = Vector2::new(64., 64.);
    let texture = TextureResource::new_embedded(
        Texture::from_bytes(
            TextureKind::Rectangle {
                width: 1,
                height: 1,
            },
            TexturePixelKind::RGBA8,
            vec![255; 4],
        )
        .unwrap(),
    );
    let mut ui = UserInterface::new(size);
    let ctx = &mut ui.build_ctx();
    let mut add = || {
        ImageBuilder::new(WidgetBuilder::new().with_width(20.).with_height(20.))
            .with_texture(texture.clone())
            .with_sync_with_texture_size(false)
            .build(ctx)
    };
    let first = add();
    add();
    let mailbox = HudMailbox::default();
    let mut staging = HudPacket::default();
    let mut renderer = WorldHudRenderer::default();
    let mut pipeline = HudPipeline::new(gpu);
    ui.update(size, 0., &Default::default());
    mailbox.publish(&mut ui, &mut staging);
    assert!(mailbox.receive(&mut renderer.packet));
    renderer.prepare(gpu, &mut pipeline);
    let buffer = renderer.buffer.clone().unwrap();
    let unchanged_image = match &renderer.draws.last().unwrap().source {
        ImageSource::Static(group) => group.clone(),
        _ => panic!("expected a static image"),
    };

    // No render-thread read between these simulation updates.
    for alpha in [0.25, 0.75] {
        ui[first].set_opacity(Some(alpha));
        ui[first].invalidate_visual();
        ui.update(size, 0., &Default::default());
        mailbox.publish(&mut ui, &mut staging);
    }
    assert!(mailbox.receive(&mut renderer.packet));
    assert!(!mailbox.receive(&mut staging));
    renderer.prepare(gpu, &mut pipeline);
    assert_eq!(renderer.buffer.as_ref(), Some(&buffer));
    assert!(
        matches!(&renderer.draws.last().unwrap().source,ImageSource::Static(group) if group==&unchanged_image)
    );
    assert!(renderer.vertices.iter().any(|v| v.color[3] == 0.75));
    assert!(renderer.vertices.iter().all(|v| v.color[3] != 0.25));
}
