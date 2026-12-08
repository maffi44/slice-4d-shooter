// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use slice_4d_shooter::{
    engine::{self, main_loop::MainLoop, EngineDeviceRequest, GraphicsRequest},
    read_args::Args,
};

pub fn run(args: Args) -> Result<(), String> {
    let runtime = engine::create_runtime().map_err(|error| error.to_string())?;
    let device_request = EngineDeviceRequest {
        graphics: GraphicsRequest::Window { backend: args.graphic_backend },
        audio: true,
    };
    MainLoop::run(runtime, args.start_level, device_request)
}
