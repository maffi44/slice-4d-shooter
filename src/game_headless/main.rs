// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod tick_loop;

use slice_4d_shooter::{
    engine::{self, Engine, EngineDeviceRequest, GraphicsRequest},
    read_args::read_args,
};

#[cfg(not(debug_assertions))]
#[global_allocator]
static GLOBAL_ALLOC: blink_alloc::GlobalBlinkAlloc = blink_alloc::GlobalBlinkAlloc::new();

fn main() -> Result<(), String> {
    env_logger::init();
    let args = read_args(false);
    let runtime = engine::create_runtime().map_err(|error| error.to_string())?;
    let device_request = EngineDeviceRequest { graphics: GraphicsRequest::Disabled, audio: false };
    let loaded = engine::load(runtime, args.start_level, device_request).wait()?;
    let engine = Engine::new(loaded, None).map_err(|error| error.to_string())?;
    tick_loop::run(engine)
}
