// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;
use crate::engine::{
    shared_systems::{
        resources::{
            graphics::{
                BuiltinPipelineType, CubemapTexture, LevelResource, RenderPipelineResource,
            },
            ResourceSystem, Retention, WorldResource,
        },
        EngineSharedSystems,
    },
    world::{
        render::{DynamicTextureType, ScannerPlane, WorldRenderSystem},
        world_descriptor::{WorldDescriptor, WorldDescriptorGpu},
        WorldConfig, WorldAudioOutput,
    },
};

/// Use the real resource loaders, actor activation, plan publication and frame encoder without a window.
#[test]
#[ignore = "requires a native graphics adapter, including software Vulkan"]
fn offscreen_worlds_and_dynamic_images() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let instance = GpuContext::create_instance(None);
    let adapter = runtime
        .block_on(instance.request_adapter(&Default::default()))
        .unwrap();
    eprintln!("GPU: {}", adapter.get_info().name);
    let (device, queue) = runtime
        .block_on(adapter.request_device(&Default::default()))
        .unwrap();
    let gpu = GpuContext::from_device(device, queue);
    let (_sender, device_rx) = tokio::sync::watch::channel(Some(gpu.clone()));
    let system = ResourceSystem::new(runtime.handle().clone(), Some(device_rx));
    let mut loader = system.loader();
    let level_key = "capture_the_flag_map";
    let world = loader.load::<WorldResource>(level_key, Retention::Session);
    let ready = runtime.block_on(world).unwrap();
    let descriptor = ready.data_ref().0.as_ref().unwrap().clone();
    let mut shared = EngineSharedSystems::new(Some(crate::engine::shared_systems::audio::AudioSystem::new(
        fyrox_sound::engine::SoundEngine::without_device(),
    )), runtime, Default::default(), loader);
    shared.gpu = Some(gpu.clone());
    let (sender, inbox) = mpsc::channel();
    shared.render = Some(RenderScheduler {
        to_render_loop: sender,
        render_thread: None,
        scheduler_id: NEXT_SCHEDULER.fetch_add(1, Ordering::Relaxed),
        next_texture_id: 1,
    });
    let upscale = create_upscale_pipeline(&gpu, gpu.output_format, "fs_main");
    let config = WorldRenderConfig {
        resolution: UVec2::new(32, 24),
        scale: 0.5,
        render_rate: 1,
        with_upscale: Some(true),
    };
    let mut simulation = descriptor.construct_world(WorldConfig { graphics: None, audio: None }, &mut shared).unwrap();
    let audible = descriptor.construct_world(WorldConfig { graphics: None, audio: Some(WorldAudioOutput::Direct) }, &mut shared).unwrap();
    assert!(simulation.graphics.is_none() && audible.graphics.is_none());
    assert!(inbox.try_recv().is_err());
    assert_eq!(shared.audio.as_ref().unwrap().engine.state().contexts().len(), 1);
    drop(audible);
    let mut parent = descriptor.construct_world(
        WorldConfig {
            graphics: Some(config),
            audio: Some(WorldAudioOutput::Direct),
        },
        &mut shared,
    ).unwrap();
    // A different sky uses the original BSP specialization but binds a different cube.
    let fixture = std::env::temp_dir().join(fyrox_core::uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&fixture).unwrap();
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 128, 0, 255]))
        .save(fixture.join("face.png"))
        .unwrap();
    let path = fixture.join("test.cubemap");
    let faces = [
        "positive_x",
        "negative_x",
        "positive_y",
        "negative_y",
        "positive_z",
        "negative_z",
    ];
    let description: std::collections::BTreeMap<_, _> = faces.map(|face| (face, "face.png")).into();
    std::fs::write(&path, serde_json::to_vec(&description).unwrap()).unwrap();
    let sky = shared
        .resources
        .load::<CubemapTexture>(path.to_str().unwrap(), Retention::WhileUsed);
    let level = shared
        .resources
        .load::<LevelResource>(level_key, Retention::WhileUsed);
    let main = RenderPipelineResource::request(
        &mut shared.resources,
        BuiltinPipelineType::Slice,
        Some(level_key),
    );
    assert_eq!(main.key(), descriptor.gpu.as_ref().unwrap().main.key());
    let variant = shared
        .runtime
        .block_on(WorldDescriptor::prepare(
            descriptor.level_key.clone(),
            level,
            WorldDescriptorGpu { main, sky },
            system.clone(),
        ))
        .unwrap();
    assert!(Arc::ptr_eq(&variant.level, &descriptor.level));
    assert_ne!(
        variant.gpu.as_ref().unwrap().sky.key(),
        descriptor.gpu.as_ref().unwrap().sky.key()
    );
    // The same missing face is skipped without a device and fails the required sky on this host.
    let broken = fixture.join("broken.cubemap");
    let faces: std::collections::BTreeMap<_, _> = faces.map(|face| (face, "absent.png")).into();
    std::fs::write(&broken, serde_json::to_vec(&faces).unwrap()).unwrap();
    let cpu = ResourceSystem::new(shared.runtime.handle().clone(), None);
    let sky_key = broken.to_str().unwrap();
    let skipped = shared.runtime.block_on(cpu.loader().load::<CubemapTexture>(sky_key, Retention::WhileUsed)).unwrap();
    assert!(skipped.data_ref().value().is_err());
    let mut json: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../assets/maps/capture_the_flag_map.json")).unwrap();
    json["visual_settings_of_environment"]["sky_box"] = sky_key.into();
    let bad_map = fixture.join("broken-level.json");
    std::fs::write(&bad_map, serde_json::to_vec(&json).unwrap()).unwrap();
    let failure = shared.runtime.block_on(shared.resources.load::<WorldResource>(bad_map.to_str().unwrap(), Retention::WhileUsed)).unwrap_err();
    assert!(format!("{failure:?}").contains("absent.png"));
    json["visual_settings_of_environment"]["sky_box"] = descriptor.skybox.path.clone().into();
    json["main_actor"] = serde_json::json!({"fixed_camera": {}});
    json["actors"] = serde_json::json!([]);
    json.as_object_mut().unwrap().remove("input_profile");
    let screen_map = fixture.join("screen.json");
    std::fs::write(&screen_map,serde_json::to_vec(&json).unwrap()).unwrap();
    let screen_resource = shared.runtime.block_on(shared.resources.load::<WorldResource>(
        screen_map.to_str().unwrap(), Retention::WhileUsed)).unwrap();
    let screen_descriptor = screen_resource.data_ref().0.clone().unwrap();
    std::fs::remove_dir_all(fixture).unwrap();

    let child = variant.construct_world(
        WorldConfig {
            audio: None,
            graphics: Some(WorldRenderConfig {
                render_rate: 2,
                with_upscale: Some(false),
                ..config
            }),
        },
        &mut shared,
    ).unwrap();
    // An ordinary Fyrox image can sample the child without readback or pixel uploads.
    use fyrox_ui::{image::ImageBuilder, widget::WidgetBuilder};
    let ctx = &mut parent.graphics.as_mut().unwrap().ui.widgets().build_ctx();
    ImageBuilder::new(
        WidgetBuilder::new()
            .with_z_index(5)
            .with_width(12.)
            .with_height(10.)
            .with_desired_position(fyrox_core::algebra::Vector2::new(18., 14.)),
    )
    .with_texture(child.output_image().unwrap())
    .with_sync_with_texture_size(false)
    .build(ctx);

    // This image is laid out from the last completed child extent (requested height stays fixed).
    let intrinsic = ImageBuilder::new(
        WidgetBuilder::new()
            .with_height(6.)
            .with_desired_position(fyrox_core::algebra::Vector2::new(3., 12.)),
    )
    .with_texture(child.output_image().unwrap())
    .build(ctx);
    let p1 =
        RenderPipelineResource::request(&mut shared.resources, BuiltinPipelineType::Scanner, None);
    let p2 =
        RenderPipelineResource::request(&mut shared.resources, BuiltinPipelineType::Scanner, None);
    assert_eq!(p1.key(), p2.key());
    shared.runtime.block_on(p1).unwrap();
    let mut texture_world = WorldRenderSystem::new(&descriptor, config, &mut shared);
    let minimap = texture_world.create_dynamic_texture(
        &mut shared.resources,
        DynamicTextureType::XwzMinimap,
        UVec2::splat(8),
    );
    shared.runtime.block_on(minimap.ready()).unwrap();
    assert_eq!(minimap.try_ready(), Some(Ok(())));
    let (device_sender, pending_device) = tokio::sync::watch::channel(None);
    let waiting_system = ResourceSystem::new(shared.runtime.handle().clone(), Some(pending_device));
    let mut pending_loader = waiting_system.loader();
    // Invalid instance inputs must finish validation even while the pipeline waits for a device.
    let mut cpu_loader = ResourceSystem::new(shared.runtime.handle().clone(), None).loader();
    let unavailable = texture_world.create_dynamic_texture(
        &mut cpu_loader, DynamicTextureType::Scanner(ScannerPlane::Zx), UVec2::ONE,
    );
    let error = shared.runtime.block_on(unavailable.ready()).unwrap_err();
    assert!(error.contains("requires a GPU"));
    assert_eq!(unavailable.try_ready(), Some(Err(error)));
    let bad_size = texture_world.create_dynamic_texture(
        &mut pending_loader,
        DynamicTextureType::Scanner(ScannerPlane::Zx),
        UVec2::ZERO,
    );
    let size_error = shared
        .runtime
        .block_on(async {
            tokio::time::timeout(Duration::from_secs(5), bad_size.ready())
                .await
                .unwrap()
        })
        .unwrap_err();
    assert!(size_error.contains("Invalid texture size"));
    let cancelled = texture_world.create_dynamic_texture(
        &mut pending_loader,
        DynamicTextureType::Scanner(ScannerPlane::Zw),
        UVec2::ONE,
    );
    assert!(cancelled.try_ready().is_none());
    drop(texture_world);
    drop(device_sender);
    assert!(shared.runtime.block_on(cancelled.ready()).is_err());
    let mut slots: Vec<WorldSlot> = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        parent.simulate(&mut shared);
        for message in inbox.try_iter() {
            match message {
                RenderLoopMessage::RegisterWorld(slot) => slots.push(slot),
                RenderLoopMessage::Publish(id, plan) => {
                    slots.iter_mut().find(|s| s.id == id).unwrap().plan = Some(plan);
                }
                _ => unreachable!(),
            }
        }
        if slots[0]
            .plan
            .as_ref()
            .is_some_and(|plan| plan.textures.len() == 2)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "scanner producers were not published"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    slots.retain(|slot| slot.shared.strong_count() > 0);
    assert_eq!(slots.len(), 2);
    assert_eq!(slots[0].plan.as_ref().unwrap().textures.len(), 2);
    // An unavailable replacement must not publish a new draw over the working scene.
    let replacement = RenderPipelineResource::request(&mut cpu_loader, BuiltinPipelineType::Obstacle, Some(level_key));
    shared.runtime.block_on(replacement).unwrap();
    parent.graphics.as_mut().unwrap().render.set_scene(&mut cpu_loader, BuiltinPipelineType::Obstacle).unwrap();
    parent.simulate(&mut shared);
    assert!(inbox.try_recv().is_err());
    // Solid scene inputs make the producer's first visible pixel and stale-image removal observable.
    let present = create_upscale_pipeline(&gpu, gpu.output_format, "fs_present");
    let mut setup = gpu.device.create_command_encoder(&Default::default());
    for (slot, color) in slots
        .iter_mut()
        .zip([wgpu::Color::BLUE, wgpu::Color::GREEN])
    {
        let marker = texture_view(&gpu, UVec2::ONE, "test scene marker");
        drop(super::super::passes::begin_pass(
            &mut setup,
            &marker,
            wgpu::LoadOp::Clear(color),
            "marker color",
        ));
        let plan = Arc::get_mut(slot.plan.as_mut().unwrap()).unwrap();
        plan.scene = super::super::passes::Draw {
            pipeline: present.clone(),
            groups: vec![gpu.create_upscale_bind_group(&marker)],
        };
    }
    gpu.queue.submit([setup.finish()]);
    let mut hud_pipeline = HudPipeline::new(&gpu);
    let mut frame = |slots: &mut Vec<WorldSlot>| {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let mut new_outputs = Vec::new();
        encode_worlds(
            slots,
            &gpu,
            &mut hud_pipeline,
            &upscale,
            &mut encoder,
            &mut new_outputs,
        );
        gpu.queue.submit([encoder.finish()]);
        publish_submitted_outputs(&mut new_outputs);
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
    };
    frame(&mut slots);
    assert!(slots[1].targets.is_none());
    assert_eq!(child.output_info(), None);
    assert_eq!(widget_pixel(&gpu, &present, &slots[0]), [0, 0, 255, 255]);
    frame(&mut slots);
    let first_output = Some(WorldOutputInfo {
        generation: 1,
        size: UVec2::new(16, 12),
    });
    assert_eq!(child.output_info(), first_output);
    assert_eq!(
        slots[0].targets.as_ref().unwrap().output.texture().width(),
        32
    );
    assert_eq!(
        slots[1].targets.as_ref().unwrap().output.texture().width(),
        16
    );
    assert_eq!(widget_pixel(&gpu, &present, &slots[0]), [0, 255, 0, 255]);
    for _ in 0..2 {
        parent.simulate(&mut shared);
    }
    assert_eq!(
        parent.graphics.as_mut().unwrap().ui.widgets()[intrinsic].desired_size(),
        fyrox_core::algebra::Vector2::new(8., 6.)
    );
    frame(&mut slots);
    child.set_render_rate(0);
    child.set_output_resolution(UVec2::new(48, 32));
    frame(&mut slots);
    assert_eq!(child.output_info(), first_output);
    assert_eq!(
        slots[1].targets.as_ref().unwrap().output.texture().width(),
        16
    );
    child.set_render_rate(1);
    frame(&mut slots);
    assert_eq!(
        child.output_info(),
        Some(WorldOutputInfo {
            generation: 2,
            size: UVec2::new(24, 16)
        })
    );
    assert_eq!(
        slots[1].targets.as_ref().unwrap().output.texture().width(),
        24
    );
    // The old layout can still draw its retained view while simulation observes the new aspect.
    assert_eq!(parent.graphics.as_mut().unwrap().ui.widgets()[intrinsic].desired_size().x, 8.);
    assert_eq!(
        read_frame(&gpu, &present, &slots[0]).get_pixel(10, 15).0,
        [0, 255, 0, 255]
    );
    for _ in 0..2 {
        parent.simulate(&mut shared);
    }
    assert_eq!(
        parent.graphics.as_mut().unwrap().ui.widgets()[intrinsic].desired_size(),
        fyrox_core::algebra::Vector2::new(9., 6.)
    );
    frame(&mut slots);
    assert_eq!(
        read_frame(&gpu, &present, &slots[0]).get_pixel(11, 15).0,
        [0, 255, 0, 255]
    );
    drop(child);
    slots.retain(|slot| slot.shared.strong_count() > 0);
    frame(&mut slots);
    assert_eq!(widget_pixel(&gpu, &present, &slots[0]), [0, 0, 255, 255]);

    use winit::{event::ElementState, keyboard::KeyCode};
    let mut toggle_tutorial = || {
        shared
            .input
            .keyboard_event(KeyCode::KeyT, ElementState::Pressed, false);
        parent.input_mut().update_actions_from(shared.input.raw_events());
        parent.simulate(&mut shared);
        shared.input.reset_input();
        shared
            .input
            .keyboard_event(KeyCode::KeyT, ElementState::Released, false);
    };
    toggle_tutorial();
    frame(&mut slots);
    let pixel = widget_pixel(&gpu, &present, &slots[0]);
    // Linear sampling of the opaque tutorial artwork at (24.5, 18.5) in the
    // 32x24 target. Allow a small difference in sampler precision across adapters.
    for (actual, expected) in pixel.into_iter().zip([197, 183, 158, 255]) {
        assert!(
            actual.abs_diff(expected) <= 3,
            "unexpected tutorial sample {pixel:?}"
        );
    }
    toggle_tutorial();
    frame(&mut slots);
    assert_eq!(widget_pixel(&gpu, &present, &slots[0]), [0, 0, 255, 255]);
    // A standard text widget produces the real font atlas. Add a clipped gradient
    // to the same packet and verify both the covered and excluded triangles.
    use fyrox_core::{algebra::Vector2, color::Color, math::Rect};
    use fyrox_ui::{
        brush::{Brush, GradientPoint},
        draw::{ClippingGeometry, CommandTexture, Draw},
        text::TextBuilder,
        widget::WidgetMaterial,
    };
    let mut ui = fyrox_ui::UserInterface::new(Vector2::new(32., 24.));
    TextBuilder::new(WidgetBuilder::new().with_foreground(Brush::Solid(Color::WHITE).into()))
        .with_font_size(12f32.into())
        .with_text("A")
        .build(&mut ui.build_ctx());
    ui.update(Vector2::new(32., 24.), 0., &Default::default());
    let mut clip = ClippingGeometry {
        vertex_buffer: vec![],
        triangle_buffer: vec![],
        transform_stack: Default::default(),
    };
    clip.push_triangle_filled([
        Vector2::new(0., 14.),
        Vector2::new(32., 14.),
        Vector2::new(0., 24.),
    ]);
    let rect = Rect::new(0., 14., 32., 10.);
    ui.drawing_context.push_rect_filled(&rect, None);
    ui.drawing_context.commit(
        rect,
        Brush::LinearGradient {
            from: Vector2::zeros(),
            to: Vector2::x(),
            stops: vec![
                GradientPoint {
                    stop: 0.,
                    color: Color::RED,
                },
                GradientPoint {
                    stop: 1.,
                    color: Color::GREEN,
                },
            ],
        },
        CommandTexture::None,
        &WidgetMaterial::default(),
        Some(clip),
    );
    slots[0]
        .shared
        .upgrade()
        .unwrap()
        .hud
        .publish(&mut ui, &mut Default::default());
    frame(&mut slots);
    let image = read_frame(&gpu, &present, &slots[0]);
    let colored = image.get_pixel(8, 15).0;
    assert!(
        colored[0] > colored[1] && colored[1] > 80 && colored[2] == 0,
        "gradient {colored:?}"
    );
    assert_eq!(image.get_pixel(27, 22).0, [0, 0, 255, 255]);
    assert!(
        image
            .rows()
            .take(14)
            .flatten()
            .filter(|p| p.0[0] > 50 && p.0[1] > 50)
            .count()
            > 6,
        "font atlas did not draw"
    );
    super::super::fyrox_hud::tests::check_packet_replacement(&gpu);
    check_scanner_fade(&gpu, &mut slots, &mut frame, &present);
    shared.input.reset_input();
    let graphical_child = crate::engine::world::construction_tests::nested_view(
        &mut simulation, config, &mut shared,
    );
    crate::engine::world::construction_tests::check_actor_hud(graphical_child, &mut shared);
    crate::engine::world::construction_tests::compare_scanners(&mut simulation, &mut parent, &mut shared);

    crate::engine::world::construction_tests::check_alternative_cameras(&descriptor, Some(config), &system, &mut shared);

    // Present a UI-only child, then route a synthetic screen hit against the displayed
    // generation while the child has already laid out the newly requested resolution.
    inbox.try_iter().for_each(drop);
    let mut screen = screen_descriptor.construct_world(WorldConfig {
        graphics: Some(WorldRenderConfig { resolution: UVec2::new(640,360), scale: 1., ..config }),
        audio: None,
    }, &mut shared).unwrap();
    let field = fyrox_ui::text_box::TextBoxBuilder::new(WidgetBuilder::new()
        .with_width(48.).with_height(24.).with_desired_position(fyrox_core::algebra::Vector2::new(300.,170.)))
        .build(&mut screen.ui_mut().unwrap().widgets().build_ctx());
    let button = fyrox_ui::button::ButtonBuilder::new(WidgetBuilder::new()
        .with_width(40.).with_height(30.).with_desired_position(fyrox_core::algebra::Vector2::new(20.,20.)))
        .build(&mut screen.ui_mut().unwrap().widgets().build_ctx());
    screen.simulate(&mut shared);
    let mut screen_slots = Vec::new();
    for message in inbox.try_iter() {
        match message {
            RenderLoopMessage::RegisterWorld(slot) => screen_slots.push(slot),
            RenderLoopMessage::Publish(_, plan) => screen_slots[0].plan = Some(plan),
            _ => unreachable!(),
        }
    }
    // The test exercises the output target and UI picking; reuse the flat scene draw
    // from the pixel comparison so the software adapter can render 640 x 360 cheaply.
    Arc::get_mut(screen_slots[0].plan.as_mut().unwrap()).unwrap().scene =
        slots[0].plan.as_ref().unwrap().scene.clone();
    frame(&mut screen_slots);
    let displayed = screen.output_info().unwrap();
    assert_eq!(displayed.size, UVec2::new(640,360));
    screen.set_render_rate(0);
    screen.set_output_resolution(UVec2::new(320,180));
    screen.simulate(&mut shared);
    frame(&mut screen_slots);
    assert_eq!(screen.output_info(),Some(displayed));
    use winit::{dpi::PhysicalSize, event::{Ime,MouseButton,WindowEvent}};
    let size = PhysicalSize::new(800,600);
    shared.input.reset_input();
    shared.input.window_event(&WindowEvent::Ime(Ime::Commit("А".into())), size);
    shared.input.window_event(&WindowEvent::CursorMoved {
        device_id: winit::event::DeviceId::dummy(), position: winit::dpi::PhysicalPosition::new(1.,1.),
    }, size);
    shared.input.window_event(&WindowEvent::Ime(Ime::Commit("Б".into())), size);
    let mut screen = crate::engine::world::construction_tests::tick_screen_owner(
        &mut simulation, screen, displayed, &mut shared,
    );
    assert!(screen.has_keyboard_focus());
    assert!(shared.input.window_ime_requested);
    let ui = screen.ui_mut().unwrap().widgets();
    assert_eq!(ui.cursor_position(), fyrox_core::algebra::Vector2::new(320.,180.));
    assert_eq!(ui[field].text(),"АБ");
    assert_eq!(ui.screen_size(),fyrox_core::algebra::Vector2::new(320.,180.));
    screen.simulate(&mut shared);
    assert_eq!(screen.ui_mut().unwrap().widgets()[field].text(),"АБ");
    let input = screen.input_mut();
    input.set_cursor_position_on_output(glam::Vec2::new(32.,30.) / displayed.size.as_vec2(),displayed);
    input.cursor_button(MouseButton::Left,ElementState::Pressed);
    input.cursor_button(MouseButton::Left,ElementState::Released);
    screen.simulate(&mut shared);
    let clicks = |screen: &mut crate::engine::world::World| screen.ui_mut().unwrap().events().iter().filter(|m|
        m.destination() == button.to_base::<fyrox_ui::UiNode>() && matches!(m.data(),Some(fyrox_ui::button::ButtonMessage::Click))).count();
    assert_eq!(clicks(&mut screen),1);
    screen.simulate(&mut shared);
    assert_eq!(clicks(&mut screen),0);
    shared.input.reset_input();
    assert!(!shared.input.window_ime_requested);
    drop(screen);
    // Exercise presentation at the Engine replacement boundary as well.
    drop(parent);
    let mut engine = crate::engine::Engine::new(crate::engine::LoadedEngine {
        shared, descriptor: descriptor.clone(), resource_system: system,
    }, None).unwrap();
    let graphical = || WorldConfig { graphics: Some(config), audio: Some(WorldAudioOutput::Direct) };
    engine.replace_root(descriptor.clone(), graphical()).unwrap();
    let before = engine.root_world.as_ref().unwrap().output_texture_id().unwrap();
    assert!(inbox.try_iter().any(|msg| matches!(msg, RenderLoopMessage::PresentWorld(Some(id)) if id == before)));
    inbox.try_iter().for_each(drop);
    let invalid = WorldConfig { graphics: Some(config), audio: Some(WorldAudioOutput::Spatial) };
    assert_eq!(engine.replace_root(descriptor.clone(), invalid), Err(crate::engine::world::WorldCreateError::SpatialAudioNotImplemented));
    assert_eq!(engine.root_world.as_ref().unwrap().output_texture_id(), Some(before));
    assert!(inbox.try_recv().is_err());
    engine.replace_root(descriptor, graphical()).unwrap();
    assert_ne!(engine.root_world.as_ref().unwrap().output_texture_id(), Some(before));
    assert_eq!(engine.shared.audio.as_ref().unwrap().engine.state().contexts().len(), 1);
}

// Two contacts with the same projection add to alpha 2 in the scanner shader.
fn check_scanner_fade(
    gpu: &GpuContext,
    slots: &mut Vec<WorldSlot>,
    frame: &mut impl FnMut(&mut Vec<WorldSlot>),
    present: &wgpu::RenderPipeline,
) {
    use super::super::{
        passes::TextureDraw, render_data::dynamic_render_data::OtherDynamicData, uniform::Uniform,
    };
    use fyrox_core::algebra::Vector2;
    use fyrox_ui::{
        image::ImageBuilder,
        texture::{TextureResource, TextureResourceExtension},
        widget::WidgetBuilder,
    };
    let image = TextureResource::new_render_target(256, 256);
    let data = Uniform::new(
        &gpu.device,
        "overlapping contacts",
        &OtherDynamicData::overlapping_scanner_contacts(),
    );
    let plane = Uniform::new(&gpu.device, "ZX plane", &[0_u32; 4]);
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scanner test inputs"),
        layout: &gpu.scanner_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: data.binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: plane.binding(),
            },
        ],
    });
    let plan = Arc::get_mut(slots[0].plan.as_mut().unwrap()).unwrap();
    let original = &plan.textures[0];
    plan.textures[0] = Arc::new(TextureDraw {
        image: image.clone(),
        view: original.view.clone(),
        _pipeline: original._pipeline.clone(),
        draw: super::super::passes::Draw {
            pipeline: original.draw.pipeline.clone(),
            groups: vec![group],
        },
    });
    let size = Vector2::new(32., 24.);
    let mut ui = fyrox_ui::UserInterface::new(size);
    ImageBuilder::new(
        WidgetBuilder::new()
            .with_width(size.x)
            .with_height(size.y)
            .with_opacity(Some(0.5)),
    )
    .with_texture(image)
    .with_sync_with_texture_size(false)
    .build(&mut ui.build_ctx());
    ui.update(size, 0., &Default::default());
    slots[0]
        .shared
        .upgrade()
        .unwrap()
        .hud
        .publish(&mut ui, &mut Default::default());
    frame(slots);
    let pixel = read_frame(gpu, present, &slots[0]).get_pixel(17, 11).0;
    // Half of a saturated red texel over blue in a linear framebuffer, then encoded to sRGB.
    for (actual, expected) in pixel.into_iter().zip([188, 0, 188, 255]) {
        assert!(
            actual.abs_diff(expected) <= 2,
            "half-faded scanner contacts: {pixel:?}"
        );
    }
}

fn widget_pixel(gpu: &GpuContext, present: &wgpu::RenderPipeline, slot: &WorldSlot) -> [u8; 4] {
    read_frame(gpu, present, slot).get_pixel(24, 18).0
}

fn read_frame(
    gpu: &GpuContext,
    present: &wgpu::RenderPipeline,
    slot: &WorldSlot,
) -> image::RgbaImage {
    let target = slot.targets.as_ref().unwrap();
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen presentation"),
        size: target.output.texture().size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.output_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let stride = (texture.width() * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let pixel = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("widget readback"),
        size: u64::from(stride) * u64::from(texture.height()),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    blit(
        gpu,
        &mut encoder,
        present,
        &target.sampled,
        &texture.create_view(&Default::default()),
    );
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &pixel,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    pixel
        .slice(..)
        .map_async(wgpu::MapMode::Read, |result| result.unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let mapped = pixel.slice(..).get_mapped_range().unwrap();
    let pixels = mapped
        .chunks_exact(stride as usize)
        .flat_map(|row| row[..texture.width() as usize * 4].iter().copied())
        .collect();
    image::RgbaImage::from_raw(texture.width(), texture.height(), pixels).unwrap()
}
