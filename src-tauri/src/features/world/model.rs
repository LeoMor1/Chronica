use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::features::world::marker::WorldMarker;

/// Représentation d'un monde ouvert, exposée au frontend via specta.
#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub title: String,
    pub path: String,
    pub version: f32,
}

impl World {
    /// Retourne le chemin du monde sous forme de [`Path`].
    pub fn get_path(&self) -> &Path {
        Path::new(&self.path)
    }

    /// Construit un [`World`] à partir d'un [`WorldMarker`] et du chemin du dossier.
    pub fn load(marker: WorldMarker, path: &Path) -> Self {
        World {
            title: marker.title,
            path: path.to_string_lossy().to_string(),
            version: marker.version,
        }
    }
}
