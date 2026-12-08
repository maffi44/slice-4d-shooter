// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov



#![windows_subsystem = "windows"]

mod game_client;
mod winsparkle;

use slice_4d_shooter::read_args::read_args;

#[cfg(not(debug_assertions))]
use blink_alloc::GlobalBlinkAlloc;

#[cfg(not(debug_assertions))]
#[global_allocator]
static GLOBAL_ALLOC: GlobalBlinkAlloc = GlobalBlinkAlloc::new();

fn main() -> Result<(), String> {
    env_logger::init();
    let args = read_args(true);

    #[cfg(target_os = "windows")]
    winsparkle::init();

    game_client::run(args)
}
