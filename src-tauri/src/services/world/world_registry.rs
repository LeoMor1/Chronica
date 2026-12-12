use crate::services::world::World;

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, specta::Type)]
pub struct WorldRegistry {
    title: String,
    path: String,
}

impl WorldRegistry {
    pub fn new(world: &World) -> Self {
        WorldRegistry {
            title: world.title.to_string(),
            path: world.path.clone(),
        }
    }
}
