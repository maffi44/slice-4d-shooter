// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



use std::{sync::{mpsc::TryRecvError, Arc}, time::Instant};

use crate::engine::{
    Engine, EngineDeviceRequest, EngineLoader,
    loader::{LoadEvent, WindowSurface},
    shared_systems::render::WindowPresentation,
};

use winit::{
    application::ApplicationHandler, event::*, event_loop::{
        ControlFlow,
        EventLoop
    }, window::{Fullscreen, Window, WindowAttributes}
};


/// The application runner: loading/event delivery first, simulation timing only once ready.
pub struct MainLoop
{
    state: State,
    gamepad_input: Option<Box<gilrs::Gilrs>>,
    presentation: Option<WindowPresentation>,
    closing: bool,
    failure: Option<String>,
    // Last owner on the main thread, including cancellation and late loading results.
    window: Option<Arc<Window>>,
}

pub(in crate::engine) enum AppEvent
{
    Loading,
    GamepadInputReady(Box<gilrs::Gilrs>),
    RenderStarted(WindowPresentation),
    ReplaceSurface,
    RenderFailed(String),
}

enum State
{
    Loading(EngineLoader),
    Running(Engine),
    Stopped,
}

impl MainLoop
{
    pub fn run(runtime: tokio::runtime::Runtime, initial_world: String, device_request: EngineDeviceRequest) -> Result<(), String>
    {
        let event_loop = EventLoop::<AppEvent>::with_user_event().build()
            .map_err(|error| format!("Cannot create the window event loop: {error}"))?;
        // Device discovery starts only once the display is available, off the event-loop thread.
        let proxy = event_loop.create_proxy();
        runtime.spawn_blocking(move || match gilrs::Gilrs::new() {
            Ok(gamepad_input) => { let _ = proxy.send_event(AppEvent::GamepadInputReady(Box::new(gamepad_input))); }
            Err(error) => log::warn!("Cannot open gamepad input: {error}"),
        });
        let loading = super::load(runtime, initial_world, device_request);
        loading.set_waker(event_loop.create_proxy());
        let mut main_loop = MainLoop {
            state: State::Loading(loading),
            gamepad_input: None,
            closing: false,
            presentation: None,
            failure: None,
            window: None,
        };
        event_loop.set_control_flow(ControlFlow::Wait);
        let run_result = event_loop.run_app(&mut main_loop);
        if let State::Running(engine) = &main_loop.state
        {
            engine.save_settings_on_shutdown();
        }
        if let Some(error) = main_loop.failure.take() {
            log::error!("{error}");
            return Err(error);
        }
        run_result.map_err(|error| format!("Window event loop failed: {error}"))
    }

    fn receive_loading_events(&mut self, event_loop: &winit::event_loop::ActiveEventLoop)
    {
        // A wake can arrive before the first resumed. Leave queued requests for resumed to drain.
        if self.window.is_none() { return; }
        loop
        {
            let State::Loading(loading) = &self.state else { return; };
            let event = match loading.receiver.as_ref().unwrap().try_recv()
            {
                Ok(event) => event,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.failure = Some("engine loader disconnected".into());
                    event_loop.exit();
                    return;
                }
            };
            match event
            {
                LoadEvent::CreateSurface { instance, reply } => {
                    if self.closing { continue; } // Dropping the reply releases the waiting worker.
                    let window = self.window.as_ref().unwrap().clone();
                    match instance.create_surface(window.clone())
                    {
                        Ok(surface) => {
                            let size = window.inner_size();
                            let _ = reply.send(WindowSurface { window, surface, size });
                        }
                        Err(error) => {
                            self.failure = Some(format!("can't create the window surface: {error}"));
                            self.close(event_loop);
                        }
                    }
                }
                LoadEvent::Finished(result) => {
                    match result
                    {
                        Ok(Some(loaded)) if !self.closing => {
                            let mut engine = match Engine::new(loaded, self.window.clone()) {
                                Ok(engine) => engine,
                                Err(error) => {
                                    self.failure = Some(error.to_string());
                                    self.state = State::Stopped;
                                    event_loop.exit();
                                    return;
                                }
                            };
                            // The window may have been resized/minimized during loading.
                            engine.on_window_resized(self.window.as_ref().unwrap().inner_size());
                            event_loop.set_control_flow(ControlFlow::WaitUntil(
                                Instant::now() + engine.shared.time.target_frame_duration
                            ));
                            self.state = State::Running(engine);
                        }
                        result => {
                            if let Err(error) = result { self.failure.get_or_insert(error); }
                            self.state = State::Stopped;
                            event_loop.exit();
                        }
                    }
                    return;
                }
            }
        }
    }

    fn close(&mut self, event_loop: &winit::event_loop::ActiveEventLoop)
    {
        self.closing = true;
        if let State::Loading(loading) = &self.state
        {
            loading.cancel();
            if let Some(window) = &self.window { window.set_visible(false); }
            // Keep dispatching while an in-flight driver call finishes. Never join it in a callback.
            self.receive_loading_events(event_loop);
        }
        else { event_loop.exit(); }
    }
}

impl ApplicationHandler<AppEvent> for MainLoop
{
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop)
    {
        if self.window.is_none()
        {
            self.window = Some(Arc::new(event_loop.create_window(
                WindowAttributes::default()
                    .with_active(true)
                    .with_fullscreen(Some(Fullscreen::Borderless(None)))
                    .with_title("Slice: 4D Shooter")
            ).expect("ERROR: can't create the window")));
        }
        self.receive_loading_events(event_loop);
    }

    fn user_event(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, event: AppEvent)
    {
        match event
        {
            AppEvent::Loading => self.receive_loading_events(event_loop),
            _ if self.closing => {}
            AppEvent::GamepadInputReady(gamepad_input) => self.gamepad_input = Some(gamepad_input),
            AppEvent::RenderStarted(presentation) => {
                let window = self.window.as_ref().expect("renderer requires a window");
                presentation.resize(window.inner_size());
                self.presentation = Some(presentation);
            }
            AppEvent::ReplaceSurface => {
                let presentation = self.presentation.as_ref().expect("renderer registered before first frame");
                let window = self.window.as_ref().expect("renderer requires a window");
                if let Err(error) = presentation.replace_surface(window) {
                    self.failure = Some(format!("Cannot recreate the window surface: {error}"));
                    self.close(event_loop);
                }
            }
            AppEvent::RenderFailed(error) => {
                self.failure = Some(error);
                self.close(event_loop);
            }
        }
    }

    fn new_events(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, cause: StartCause)
    {
        if self.closing { return; }
        if let (StartCause::ResumeTimeReached {..}, State::Running(engine)) = (cause, &mut self.state)
        {
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + engine.shared.time.target_frame_duration
            ));
            // Append gamepad input to the buffered window events immediately before this tick.
            if let Some(gamepad_input) = &mut self.gamepad_input {
                while let Some(event) = gamepad_input.next_event() {
                    engine.shared.input.gamepad_event(event);
                }
            }
            if let Err(error) = engine.tick() {
                self.failure = Some(error);
                self.close(event_loop);
            } else if engine.quit_requested() {
                self.close(event_loop);
            }
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &winit::event_loop::ActiveEventLoop,
        device_id: DeviceId,
        event: DeviceEvent,
    ) {
        let State::Running(engine) = &mut self.state else { return; };

        engine.shared.input.device_event(device_id, event);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if self.closing { return; }
        if matches!(event, WindowEvent::CloseRequested)
        {
            self.close(event_loop);
            return;
        }
        let size = match &event {
            WindowEvent::Resized(size) => Some(*size),
            WindowEvent::ScaleFactorChanged {..} => self.window.as_ref().map(|window| window.inner_size()),
            _ => None,
        };
        if let Some(size) = size {
            if let Some(presentation) = &self.presentation { presentation.resize(size); }
            if let State::Running(engine) = &mut self.state { engine.on_window_resized(size); }
            return;
        }
        let State::Running(engine) = &mut self.state else { return; };

        engine.window_event(&event);
    }
}
