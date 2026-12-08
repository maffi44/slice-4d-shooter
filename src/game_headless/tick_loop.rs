// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::Engine;
use std::{thread, time::Instant};

pub(crate) fn run(mut engine: Engine) -> Result<(), String> {
    let result = loop {
        let deadline = Instant::now() + engine.shared.time.target_frame_duration;
        if let Err(error) = engine.tick() { break Err(error); }
        if engine.quit_requested() { break Ok(()); }
        thread::sleep(deadline.saturating_duration_since(Instant::now()));
    };
    engine.save_settings_on_shutdown();
    result
}
