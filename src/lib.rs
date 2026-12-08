// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

mod actor;
pub mod engine;
pub mod read_args;

// Exercise the executable's tick loop with private root messages in engine regression tests.
#[cfg(test)]
#[path = "game_headless/tick_loop.rs"]
mod headless_tick_loop;
