use serde::{Deserialize, Serialize};

use crate::features::world::World;

/// Entrée lightweight représentant un monde dans la liste du registre
/// (titre + chemin uniquement, exposé au frontend via specta).
#[derive(Clone, Serialize, Deserialize, specta::Type)]
pub struct WorldEntry {
    pub title: String,
    pub path: String,
}

impl WorldEntry {
    /// Construit une entrée de registre à partir d'un [`World`] complet.
    pub fn new(world: &World) -> Self {
        WorldEntry {
            title: world.title.clone(),
            path: world.path.clone(),
        }
    }
}
