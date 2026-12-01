pub mod world_marker;
pub mod world_registry;

use std::path::Path;
use serde::{Deserialize, Serialize};

use crate::services::world::world_marker::WorldMarker;


#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub title: String,
    pub path: String,
    pub version: f32
}

impl World {

    pub fn get_path(&self) -> &Path {
        Path::new(&self.path)
    }

    pub fn load(marker: WorldMarker, path: &Path) -> Self {
        World { 
            title: marker.title, 
            path: path.to_string_lossy().to_string(), 
            version: marker.version 
        }
    }
}

