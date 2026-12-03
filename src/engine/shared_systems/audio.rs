// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use fyrox_core::{parking_lot::Mutex, pool::Handle};
use fyrox_sound::{
    buffer::SoundBufferResource, context::SoundContext, engine::SoundEngine, source::SoundSource,
};
use std::sync::Arc;

pub(in crate::engine) struct PendingBuffer {
    pub context: SoundContext,
    pub handle: Handle<SoundSource>,
    pub buffer: SoundBufferResource,
}

/// One output device. Pending decodes are serviced even when their world is not stepped.
pub struct AudioSystem {
    pub(in crate::engine) engine: SoundEngine,
    pub(in crate::engine) pending: Arc<Mutex<Vec<PendingBuffer>>>,
}

impl AudioSystem {
    pub fn open() -> Option<Self> {
        match SoundEngine::new() {
            Ok(engine) => Some(Self::new(engine)),
            Err(error) => {
                log::warn!("Cannot open audio output: {error}");
                None
            }
        }
    }

    pub(in crate::engine) fn new(engine: SoundEngine) -> Self {
        Self {
            engine,
            pending: Default::default(),
        }
    }

    pub fn set_master_volume(&self, gain: f32) {
        for context in self.engine.state().contexts() {
            context
                .state()
                .bus_graph_mut()
                .primary_bus_mut()
                .set_gain(gain);
        }
    }

    pub fn update(&self) {
        self.pending.lock().retain(|pending| {
            if pending.buffer.is_loading() {
                return true;
            }
            let mut context = pending.context.state();
            if let Ok(source) = context.try_get_source_mut(pending.handle) {
                if let Err(error) = source.set_buffer(Some(pending.buffer.clone())) {
                    log::error!("Cannot attach sound buffer: {error:?}");
                    context.remove_source(pending.handle);
                }
            }
            false
        });
    }
}

impl Drop for AudioSystem {
    fn drop(&mut self) {
        // The device owns a callback that locks self.engine. Fyrox 1.0.1 destroys
        // the device under its state lock, and ALSA joins that callback's thread.
        // Detach the state first so the callback can finish on the empty mixer.
        let detached = SoundEngine::without_device();
        std::mem::swap(&mut *self.engine.state(), &mut *detached.state());
        detached.destroy_audio_output_device();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn output_thread_count() -> usize {
        std::fs::read_dir("/proc/self/task")
            .unwrap()
            .flatten()
            .filter_map(|task| std::fs::read_to_string(task.path().join("comm")).ok())
            .filter(|name| name.trim_end() == "AlsaDataSender")
            .count()
    }

    fn expect_output_threads(expected: usize) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while output_thread_count() != expected && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(output_thread_count(), expected);
    }

    #[test]
    #[ignore = "run alone with ALSA_CONFIG_PATH selecting a null default PCM"]
    fn dropping_audio_host_releases_alsa_output_thread() {
        let before = output_thread_count();
        for _ in 0..2 {
            let host = AudioSystem::open().expect("virtual ALSA output");
            expect_output_threads(before + 1);
            drop(host);
            expect_output_threads(before);
        }
    }
}
