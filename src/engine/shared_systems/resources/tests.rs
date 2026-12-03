// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;

#[test]
fn hud_png_decodes_without_devices_and_shares_its_fyrox_image() {
    use fyrox_ui::{
        core::algebra::Vector2, image::ImageBuilder, widget::WidgetBuilder, UserInterface,
    };

    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let key = crate::embedded_asset!("textures/crosshair_hud.png");
    let mut loader = system.loader();
    let texture = loader.load::<Texture>(key, Retention::WhileUsed);
    let same = loader.load::<Texture>("textures/crosshair_hud.png", Retention::WhileUsed);
    assert_eq!(texture.key(), same.key());
    let ready = runtime.block_on(texture).unwrap();
    let TextureKind::Rectangle { width, height } = ready.data_ref().kind() else {
        panic!("Expected a 2D HUD texture");
    };
    assert!(width > 0 && height > 0);
    assert_eq!(
        ready.data_ref().data().len(),
        width as usize * height as usize * 4
    );
    let size = Vector2::new(1920., 1080.);
    let mut ui = UserInterface::new(size);
    let image = ImageBuilder::new(WidgetBuilder::new())
        .with_texture(ready)
        .with_sync_with_texture_size(true)
        .with_keep_aspect_ratio(false)
        .build(&mut ui.build_ctx());
    ui.update(size, 0., &Default::default());
    assert_eq!(ui[image].desired_size(), Vector2::new(width as f32, height as f32));
}

#[test]
fn disk_png_preserves_rgba_and_reports_decode_failure() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let mut loader = system.loader();
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    std::fs::create_dir(&dir).unwrap();
    let valid = dir.join("one.png");
    let broken = dir.join("broken.png");
    let color = [100, 150, 200, 80];
    image::RgbaImage::from_pixel(1, 1, image::Rgba(color))
        .save(&valid)
        .unwrap();
    std::fs::write(&broken, b"broken PNG").unwrap();
    let image = runtime.block_on(loader.load::<Texture>(valid.to_str().unwrap(), Retention::WhileUsed));
    let failure = runtime.block_on(loader.load::<Texture>(broken.to_str().unwrap(), Retention::WhileUsed));
    std::fs::remove_dir_all(dir).unwrap();
    assert_eq!(image.unwrap().data_ref().data(), color);
    assert!(format!("{:?}", failure.unwrap_err()).contains("broken.png"));
}

#[test]
fn tick_reads_pending_ready_and_failed_resources_without_waiting() {
    use std::task::Poll;
    let unloaded = Resource::<WorldResource>::from(Uuid::new_v4());
    assert!(matches!(unloaded.try_read(|_| ()), Poll::Ready(Err(_))));

    let handle = Resource::<WorldResource>::new_pending(Uuid::new_v4(), ResourceKind::Embedded);
    assert!(handle.try_read(|_| ()).is_pending());
    let untyped = handle.clone().into_untyped();
    untyped.commit_ok(WorldResource::default());
    let guard = untyped.0.lock();
    assert!(handle.try_read(|_| ()).is_pending());
    drop(guard);
    assert!(matches!(handle.try_read(|_| 42), Poll::Ready(Ok(42))));

    let failed = Resource::<WorldResource>::new_pending(Uuid::new_v4(), ResourceKind::Embedded);
    failed.clone().into_untyped().commit_error(PathBuf::new(), "missing map");
    assert!(matches!(failed.try_read(|_| ()), Poll::Ready(Err(_))));
}

#[test]
fn session_request_keeps_the_existing_buffer_after_expiry() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let asset = crate::embedded_asset!("sounds/player_explosion.wav");
    let mut dependencies = Vec::new();
    let mut preparation = system.loader_with_dependencies(&mut dependencies);
    let first = preparation
        .load::<SoundBuffer>(asset, Retention::WhileUsed);
    let pinned = system
        .loader()
        .load::<SoundBuffer>(asset, Retention::Session);
    assert_eq!(first.key(), pinned.key());
    let key = first.key();
    drop(first);
    drop(pinned);
    for dependency in dependencies {
        runtime.block_on(dependency).unwrap();
    }
    system.update(61.0);
    assert_eq!(
        system
            .loader()
            .load::<SoundBuffer>(asset, Retention::WhileUsed)
            .key(),
        key
    );
}

#[test]
fn shared_map_creates_fresh_actors_and_reports_missing_maps() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let first = system
        .loader()
        .load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
    let second = system
        .loader()
        .load::<WorldResource>("./capture_the_flag_map.json", Retention::WhileUsed);
    assert_eq!(first.key(), second.key());
    let ready = runtime.block_on(first).unwrap();
    let descriptor = ready.data_ref().0.as_ref().unwrap().clone();
    let (mut actor, others) = descriptor.take_actors(&mut system.loader());
    let (another, more) = descriptor.take_actors(&mut system.loader());
    use crate::actor::Actor;
    actor.set_id(1234);
    assert_ne!(actor.get_id(), another.get_id());
    assert_eq!(others.len(), more.len());
    let invalid = system
        .loader()
        .load::<WorldResource>("", Retention::WhileUsed);
    assert!(matches!(
        invalid.try_read(|_| ()),
        std::task::Poll::Ready(Err(_))
    ));
    assert!(runtime
        .block_on(
            system
                .loader()
                .load::<WorldResource>("missing-resource-test-level", Retention::WhileUsed)
        )
        .is_err());
}

#[test]
fn wav_is_a_dependency_without_output_devices() {
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let mut dependencies = Vec::new();
    let buffer = system.loader_with_dependencies(&mut dependencies).load::<SoundBuffer>(
        crate::embedded_asset!("sounds/shotgun_shot.wav"), Retention::Session);
    runtime.block_on(dependencies.pop().unwrap()).unwrap();
    assert!(!buffer.data_ref().is_empty());
}

#[test]
fn both_preparations_observe_a_shared_sound_failure() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let path = std::env::temp_dir().join(format!("{}.wav", Uuid::new_v4()));
    std::fs::write(&path, b"corrupt WAV").unwrap();
    let mut a_dependencies = Vec::new();
    let mut b_dependencies = Vec::new();
    let mut a = system.loader_with_dependencies(&mut a_dependencies);
    let mut b = system.loader_with_dependencies(&mut b_dependencies);
    let first = a
        .load::<SoundBuffer>(path.to_str().unwrap(), Retention::WhileUsed);
    let second = b.load::<SoundBuffer>(path.to_str().unwrap(), Retention::WhileUsed);
    assert_eq!(first.key(), second.key());
    for deps in [a_dependencies, b_dependencies] {
        assert_eq!(deps.len(), 1);
        let error = runtime
            .block_on(deps.into_iter().next().unwrap())
            .unwrap_err();
        assert!(format!("{error:?}").contains("Invalid sound"));
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn world_load_fails_when_graphics_startup_ends_without_a_device() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let (sender, receiver) = watch::channel(None);
    let system = ResourceSystem::new(runtime.handle().clone(), Some(receiver));
    let world = system
        .loader()
        .load::<WorldResource>("capture_the_flag_map", Retention::WhileUsed);
    drop(sender);
    let result = runtime.block_on(async {
        tokio::time::timeout(std::time::Duration::from_secs(10), world)
            .await
            .unwrap()
    });
    assert!(format!("{:?}", result.unwrap_err()).contains("GPU initialization ended"));
}

#[test]
fn absent_gpu_is_cached_before_level_or_sky_file_access() {
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let system = ResourceSystem::new(runtime.handle().clone(), None);
    let mut dependencies = Vec::new();
    let mut loader = system.loader_with_dependencies(&mut dependencies);
    let pipeline = loader.load::<RenderPipelineResource>("missing.json.raymarch_shader_slice_4d.bsp.pipeline", Retention::WhileUsed);
    let sky = loader.load::<CubemapTexture>("missing.cubemap", Retention::WhileUsed);
    assert_eq!(dependencies.len(), 2);
    for dep in dependencies { runtime.block_on(dep).unwrap(); }
    assert!(pipeline.data_ref().value().is_err());
    assert!(sky.data_ref().value().is_err());
    assert_eq!(system.manager.state().len(), 2);
    assert_eq!(sky.key(), system.loader().load::<CubemapTexture>("missing.cubemap", Retention::Session).key());
    assert!(runtime.block_on(system.loader().load::<CubemapTexture>("bad.png", Retention::WhileUsed)).is_err());
    assert!(runtime.block_on(system.loader().load::<RenderPipelineResource>("unknown.pipeline", Retention::WhileUsed)).is_err());

    // The same real actor constructor contributes its pipeline on hosts without a device.
    let mut scanner_dependencies = Vec::new();
    let _scanner = crate::actor::main_player::WScanner::new(&mut system.loader_with_dependencies(&mut scanner_dependencies));
    let shared_pipeline = system.loader().load::<RenderPipelineResource>("scanner.pipeline", Retention::WhileUsed);
    assert!(scanner_dependencies.iter().any(|dep| dep.key() == shared_pipeline.key()));
    for dep in scanner_dependencies {
        runtime.block_on(dep).unwrap();
    }
    assert!(matches!(shared_pipeline.try_read(|asset| asset.value().is_err()), std::task::Poll::Ready(Ok(true))));
}
