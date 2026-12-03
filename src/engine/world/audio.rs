// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use crate::engine::shared_systems::audio::{AudioSystem, PendingBuffer};
use fyrox_core::{algebra::Vector3, parking_lot::Mutex, pool::Handle};
use fyrox_sound::{
    buffer::SoundBufferResource,
    context::{DistanceModel, SoundContext},
    engine::SoundEngine,
    source::{SoundSource, SoundSourceBuilder, Status},
};
use glam::Vec4;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

#[derive(Clone, Copy)]
pub struct SoundHandle {
    world: u64,
    source_handle: Handle<SoundSource>,
}

pub struct WorldAudio {
    id: u64,
    context: SoundContext,
    engine: SoundEngine,
    pending: Arc<Mutex<Vec<PendingBuffer>>>,
}

fn position_3d(position: Vec4) -> Vector3<f32> {
    Vector3::new(position.x, position.y + position.w, position.z)
}

impl WorldAudio {
    pub(super) fn direct(host: &AudioSystem, master_volume: f32) -> Self {
        static NEXT_WORLD: AtomicU64 = AtomicU64::new(1);
        let context = SoundContext::new();
        {
            let mut state = context.state();
            state.set_distance_model(DistanceModel::LinearDistance);
            state
                .bus_graph_mut()
                .primary_bus_mut()
                .set_gain(master_volume);
        }
        host.engine.state().add_context(context.clone());
        Self {
            id: NEXT_WORLD.fetch_add(1, Ordering::Relaxed),
            context,
            engine: host.engine.clone(),
            pending: host.pending.clone(),
        }
    }

    pub fn set_listener_position_and_look_vector(&self, position: Vec4, look: Vec4) {
        let mut state = self.context.state();
        let listener = state.listener_mut();
        // A 4D gaze along W has no reliable direction in the sound space.
        let forward = Vector3::new(look.x, look.y, look.z);
        let length = forward.norm();
        if length.is_finite() && length > f32::EPSILON {
            listener.set_orientation_rh(forward / length, Vector3::y());
        }
        listener.set_position(position_3d(position));
    }

    pub fn spawn_non_spatial_sound(
        &self,
        buffer: &SoundBufferResource,
        gain: f32,
        pitch: f64,
        looping: bool,
        play_once: bool,
        status: Status,
    ) -> Option<SoundHandle> {
        self.spawn_source(
            buffer,
            SoundSourceBuilder::new()
                .with_spatial_blend_factor(0.0)
                .with_status(status)
                .with_gain(gain)
                .with_pitch(pitch)
                .with_looping(looping)
                .with_play_once(play_once),
        )
    }

    pub fn spawn_spatial_sound(
        &self,
        buffer: &SoundBufferResource,
        gain: f32,
        pitch: f64,
        looping: bool,
        play_once: bool,
        status: Status,
        position: Vec4,
        radius: f32,
        rolloff_factor: f32,
        max_distance: f32,
    ) -> Option<SoundHandle> {
        self.spawn_source(
            buffer,
            SoundSourceBuilder::new()
                .with_status(status)
                .with_gain(gain)
                .with_pitch(pitch)
                .with_looping(looping)
                .with_play_once(play_once)
                .with_position(position_3d(position))
                .with_radius(radius)
                .with_rolloff_factor(rolloff_factor)
                .with_max_distance(max_distance),
        )
    }

    fn spawn_source(
        &self,
        buffer: &SoundBufferResource,
        builder: SoundSourceBuilder,
    ) -> Option<SoundHandle> {
        let pending = buffer.is_loading();
        let source = builder
            .with_opt_buffer((!pending).then(|| buffer.clone()))
            .build()
            .map_err(|error| log::error!("Cannot create sound source: {error:?}"))
            .ok()?;
        let source_handle = self.context.state().add_source(source);
        if pending {
            self.pending.lock().push(PendingBuffer {
                context: self.context.clone(),
                handle: source_handle,
                buffer: buffer.clone(),
            });
        }
        Some(SoundHandle {
            world: self.id,
            source_handle,
        })
    }

    fn with_source(&self, handle: Option<SoundHandle>, update: impl FnOnce(&mut SoundSource)) {
        if let Some(handle) = handle.filter(|handle| handle.world == self.id) {
            if let Ok(source) = self.context.state().try_get_source_mut(handle.source_handle) {
                update(source);
            }
        }
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn pause_sound(&self, handle: Option<SoundHandle>) {
        self.with_source(handle, |source| {
            source.pause();
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn play_sound(&self, handle: Option<SoundHandle>) {
        self.with_source(handle, |source| {
            source.play();
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn stop_sound(&self, handle: Option<SoundHandle>) {
        self.with_source(handle, |source| {
            let _ = source.stop();
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_gain(&self, handle: Option<SoundHandle>, gain: f32) {
        self.with_source(handle, |source| {
            source.set_gain(gain);
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_pitch(&self, handle: Option<SoundHandle>, pitch: f64) {
        self.with_source(handle, |source| {
            source.set_pitch(pitch);
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_looping(&self, handle: Option<SoundHandle>, looping: bool) {
        self.with_source(handle, |source| {
            source.set_looping(looping);
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_radius(&self, handle: Option<SoundHandle>, radius: f32) {
        self.with_source(handle, |source| {
            source.set_radius(radius);
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_rolloff_factor(&self, handle: Option<SoundHandle>, rolloff_factor: f32) {
        self.with_source(handle, |source| {
            source.set_rolloff_factor(rolloff_factor);
        });
    }

    #[allow(dead_code)] // Retained playback controls for game actors.
    pub fn sound_set_max_distance(&self, handle: Option<SoundHandle>, max_distance: f32) {
        self.with_source(handle, |source| {
            source.set_max_distance(max_distance);
        });
    }

    pub fn sound_set_pitch_and_gain(&self, handle: Option<SoundHandle>, pitch: f64, gain: f32) {
        self.with_source(handle, |source| {
            source.set_pitch(pitch);
            source.set_gain(gain);
        });
    }

    pub fn sound_set_position(&self, handle: Option<SoundHandle>, position: Vec4) {
        self.with_source(handle, |source| {
            source.set_position(position_3d(position));
        });
    }

    pub fn remove_sound(&self, handle: Option<SoundHandle>) {
        if let Some(handle) = handle.filter(|handle| handle.world == self.id) {
            let mut state = self.context.state();
            if state.is_valid_handle(handle.source_handle) {
                state.remove_source(handle.source_handle);
            }
        }
    }
}

impl Drop for WorldAudio {
    fn drop(&mut self) {
        self.engine.state().remove_context(self.context.clone());
        self.pending
            .lock()
            .retain(|pending| pending.context != self.context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fyrox_resource::untyped::ResourceKind;
    use fyrox_sound::buffer::{DataSource, SoundBuffer};

    fn constant(value: f32) -> SoundBuffer {
        SoundBuffer::raw_generic(DataSource::Raw {
            channel_count: 1,
            sample_rate: 44100,
            samples: vec![value; 8192],
        })
        .unwrap()
    }

    #[test]
    fn direct_worlds_mix_independently_and_retire_pending_and_looping_sources() {
        let host = AudioSystem::new(SoundEngine::without_device());
        let left = WorldAudio::direct(&host, 1.);
        let right = WorldAudio::direct(&host, 1.);
        let data = SoundBufferResource::new_embedded(constant(0.1));
        let first = left.spawn_non_spatial_sound(&data, 1., 1., true, false, Status::Playing);
        let pending = SoundBufferResource::new_pending(
            fyrox_core::uuid::Uuid::new_v4(),
            ResourceKind::Embedded,
        );
        let second = right.spawn_non_spatial_sound(&pending, 1., 1., true, false, Status::Playing);
        let mix = || {
            let mut frame = vec![(0., 0.); fyrox_sound::engine::State::render_buffer_len()];
            host.engine.state().render(&mut frame);
            frame[frame.len() / 2]
        };
        let expect = |expected: f32| {
            let (l, r) = mix();
            assert!(
                (l - expected).abs() < 0.00001 && (r - expected).abs() < 0.00001,
                "{l} {r} vs {expected}"
            );
        };
        expect(0.1);
        pending.into_untyped().commit_ok(constant(0.2));
        host.update();
        expect(0.3);
        right.set_listener_position_and_look_vector(Vec4::ZERO, Vec4::X);
        let previous_basis = *right.context.state().listener().basis();
        for look in [Vec4::W, Vec4::W + Vec4::Z * 1.0e-8] {
            right.set_listener_position_and_look_vector(Vec4::new(2., 3., 4., 5.), look);
            let state = right.context.state();
            assert_eq!(state.listener().basis(), &previous_basis);
            assert_eq!(state.listener().position(), Vector3::new(2., 8., 4.));
            drop(state);
            expect(0.3);
        }
        left.remove_sound(second);
        right.sound_set_pitch_and_gain(first, 1., 0.);
        expect(0.3);
        host.set_master_volume(0.5);
        expect(0.15);

        right.set_listener_position_and_look_vector(Vec4::new(2., 3., 4., 5.), Vec4::Z);
        assert_eq!(
            right.context.state().listener().position(),
            Vector3::new(2., 8., 4.)
        );
        assert_eq!(left.context.state().listener().position(), Vector3::zeros());
        let source = right.spawn_spatial_sound(
            &data,
            1.,
            1.,
            true,
            false,
            Status::Playing,
            Vec4::new(2., 3., 4., 5.),
            1.,
            1.,
            5.,
        );
        expect(0.2);
        right.sound_set_position(source, Vec4::splat(100.));
        mix(); // Fyrox interpolates gain across one block.
        expect(0.15);

        let unfinished = SoundBufferResource::new_pending(
            fyrox_core::uuid::Uuid::new_v4(),
            ResourceKind::Embedded,
        );
        right.spawn_non_spatial_sound(&unfinished, 1., 1., true, false, Status::Playing);
        assert_eq!(host.pending.lock().len(), 1);
        drop(right);
        assert!(host.pending.lock().is_empty());
        expect(0.05);
        drop(left);
        expect(0.);
    }
}
