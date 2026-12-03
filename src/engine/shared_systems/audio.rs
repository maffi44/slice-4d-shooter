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
