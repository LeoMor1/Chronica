use serde::{Deserialize, Serialize};

use crate::features::world::World;

#[derive(Clone, Serialize, Deserialize, specta::Type)]
pub struct WorldEntry {
    pub title: String,
    pub path: String,
}

impl WorldEntry {
    pub fn new(world: &World) -> Self {
        WorldEntry {
            title: world.title.clone(),
            path: world.path.clone(),
        }
    }
}
