// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{mpsc, Arc, OnceLock},
    thread::{self, JoinHandle},
};

use tokio::{runtime::Runtime, sync::watch};
use winit::{dpi::PhysicalSize, event_loop::EventLoopProxy, window::Window};

use super::{
    main_loop::AppEvent,
    shared_systems::{EngineSharedSystems, global_settings::GlobalSettings, render::{GpuContext, RenderScheduler}},
    world::world_descriptor::WorldDescriptor,
    shared_systems::resources::{ResourceSystem, Retention, WorldResource},
};

pub enum GraphicsRequest
{
    Disabled,
    /// The window runner supplies the surface. A missing backend selects the platform default.
    Window { backend: Option<wgpu::Backend> },
}

/// Devices to initialize once for the host. Worlds choose from the devices that opened.
pub struct EngineDeviceRequest
{
    pub graphics: GraphicsRequest,
    /// Attempt to open the output device. A device error leaves audio unavailable.
    pub audio: bool,
}

pub fn create_runtime() -> Result<Runtime, std::io::Error>
{
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
}

/// Starts map/settings loading and any requested device initialization in parallel.
/// Window graphics require the event-loop thread to service surface requests.
pub fn load(runtime: Runtime, initial_world: String, device_request: EngineDeviceRequest) -> EngineLoader
{
    log::info!("engine loader: loading '{}'", initial_world);
    let settings = runtime.spawn(GlobalSettings::load());
    let (graphics, gpu_receiver) = match device_request.graphics {
        GraphicsRequest::Disabled => (None, None),
        GraphicsRequest::Window { backend } => {
            let (sender, receiver) = watch::channel(None);
            let instance = runtime.spawn_blocking(move || GpuContext::create_instance(backend));
            (Some((instance, sender)), Some(receiver))
        }
    };

    let (sender, receiver) = mpsc::channel();
    let wake = Arc::new(OnceLock::new());
    let (cancelled, mut worker_cancelled) = watch::channel(false);
    let worker_wake = wake.clone();

    // An OS thread coordinates blocking initialization and owns the runtime until it is ready.
    // In particular, runtime destruction must not happen inside a Tokio async task.
    let worker = thread::Builder::new().name("engine-loader".into()).spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| -> Result<Option<LoadedEngine>, String> {
            let resource_system = ResourceSystem::new(runtime.handle().clone(), gpu_receiver);
            let mut resources = resource_system.loader();
            let initial = resources.load::<WorldResource>(&initial_world, Retention::WhileUsed);
            let settings = runtime.block_on(settings).map_err(|error| error.to_string())?;
            if *worker_cancelled.borrow() { return Ok(None); }
            let audio = if device_request.audio { super::shared_systems::audio::AudioSystem::open() } else { None };
            let mut shared = EngineSharedSystems::new(audio, runtime, settings, resources);

            if let Some((instance, gpu_sender)) = graphics
            {
                let instance = shared.runtime.block_on(instance).map_err(|error| error.to_string())?;
                if *worker_cancelled.borrow() { return Ok(None); }

                let (reply, surface) = mpsc::sync_channel(1);
                if !publish(&sender, &worker_wake, LoadEvent::CreateSurface { instance: instance.clone(), reply })
                {
                    return Ok(None);
                }
                let Ok(WindowSurface { window, surface, size }) = surface.recv() else {
                    return Ok(None);
                };
                if *worker_cancelled.borrow() { return Ok(None); }

                // The first surface reply comes from the live event loop.
                let proxy = worker_wake.get().expect("window event loop is installed").clone();
                let failure_proxy = proxy.clone();
                let (gpu, presentation) = shared.runtime.block_on(GpuContext::new(&instance, surface, size, move |reason, message| {
                    let _ = failure_proxy.send_event(AppEvent::RenderFailed(format!("GPU device lost ({reason:?}): {message}")));
                }));
                if *worker_cancelled.borrow() { return Ok(None); }

                gpu_sender.send_replace(Some(gpu.clone()));

                // UI textures/pipelines and the upscale pipeline are expensive too.
                let frame_rate = shared.global_settings.user.target_render_frame_rate;
                shared.render = Some(RenderScheduler::new(
                    &gpu, instance, presentation, window, proxy, frame_rate,
                ));
                shared.gpu = Some(gpu);
            }

            let ready = shared.runtime.block_on(async {
                tokio::select! {
                    biased;
                    _ = worker_cancelled.changed() => Ok(None),
                    world = initial => world.map(Some),
                }
            }).map_err(|error| format!("Cannot load initial world {initial_world}: {error:?}"))?;
            let Some(ready) = ready else { return Ok(None); };
            let descriptor = ready.data_ref().0.as_ref().expect("Loaded world descriptor").clone();
            if *worker_cancelled.borrow() { return Ok(None); }

            Ok(Some(LoadedEngine { resource_system, shared, descriptor }))
        })).unwrap_or_else(|panic| {
            let message = panic.downcast_ref::<String>().map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("unknown initialization panic");
            Err(message.to_owned())
        });
        publish(&sender, &worker_wake, LoadEvent::Finished(result));
    }).expect("ERROR: can't spawn the engine loading thread");

    EngineLoader { receiver: Some(receiver), worker: Some(worker), wake, cancelled }
}

/// Owns only the lifetime of initialization, including cancellation and intermediate handoffs.
/// Consuming the result releases the loading worker; no startup handles remain in Engine.
pub struct EngineLoader
{
    pub(super) receiver: Option<mpsc::Receiver<LoadEvent>>,
    worker: Option<JoinHandle<()>>,
    wake: Arc<OnceLock<EventLoopProxy<AppEvent>>>,
    cancelled: watch::Sender<bool>,
}

impl EngineLoader
{
    /// Wait on the calling thread when loading does not need a window surface.
    pub fn wait(self) -> Result<LoadedEngine, String>
    {
        match self.receiver.as_ref().unwrap().recv() {
            Ok(LoadEvent::Finished(result)) => result?.ok_or_else(|| "Engine loading was cancelled".into()),
            Ok(LoadEvent::CreateSurface { reply, .. }) => {
                drop(reply); // Release the worker before dropping and joining the loader.
                Err("Window graphics require the window event loop".into())
            }
            Err(_) => Err("Engine loader disconnected".into()),
        }
    }

    pub(super) fn set_waker(&self, proxy: EventLoopProxy<AppEvent>)
    {
        self.wake.set(proxy).expect("the loader already has an event loop");
        // Events may have arrived before the proxy was installed.
        let _ = self.wake.get().unwrap().send_event(AppEvent::Loading);
    }

    pub(super) fn cancel(&self)
    {
        self.cancelled.send_replace(true);
    }
}

impl Drop for EngineLoader
{
    fn drop(&mut self)
    {
        self.cancel();
        // Drop queued surface replies before joining: the worker may be waiting for one.
        // Disconnecting also makes any later publish fail instead of leaving it waiting forever.
        self.receiver.take();
        if let Some(worker) = self.worker.take()
        {
            let _ = worker.join();
        }
    }
}

/// Only the loader can construct this value: all required loading work has succeeded.
pub struct LoadedEngine
{
    pub(super) resource_system: Arc<ResourceSystem>,
    pub(super) shared: EngineSharedSystems,
    pub(super) descriptor: Arc<WorldDescriptor>,
}

pub(super) struct WindowSurface
{
    pub window: Arc<Window>,
    pub surface: wgpu::Surface<'static>,
    pub size: PhysicalSize<u32>,
}

pub(super) enum LoadEvent
{
    CreateSurface { instance: wgpu::Instance, reply: mpsc::SyncSender<WindowSurface> },
    Finished(Result<Option<LoadedEngine>, String>),
}

fn publish(sender: &mpsc::Sender<LoadEvent>, wake: &OnceLock<EventLoopProxy<AppEvent>>, event: LoadEvent) -> bool
{
    if sender.send(event).is_err() { return false; }
    // Publish before waking. A wake is not evidence that a thread's JoinHandle has finished.
    if let Some(proxy) = wake.get() { let _ = proxy.send_event(AppEvent::Loading); }
    true
}
