// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{Actor, ActorID};
use crate::engine::transform::Transform;

/// Main actor for a view whose owner supplies UI input and needs no player simulation.
pub struct FixedCamera {
    id: Option<ActorID>,
    transform: Transform,
}

impl FixedCamera {
    pub fn new(transform: Transform) -> Self {
        Self {
            id: None,
            transform,
        }
    }
}

impl Actor for FixedCamera {
    fn get_id(&self) -> Option<ActorID> {
        self.id
    }
    fn set_id(&mut self, id: ActorID) {
        self.id = Some(id);
    }
    fn get_transform(&self) -> &Transform {
        &self.transform
    }
    fn get_mut_transform(&mut self) -> &mut Transform {
        &mut self.transform
    }
}
