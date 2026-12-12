use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct WorldMarker {
    pub title: String,
    pub version: f32,
}

impl WorldMarker {
    pub fn new(title: &str) -> Self {
        WorldMarker {
            title: title.to_string(),
            version: 1.0,
        }
    }

    fn get_file_path(path: &Path) -> PathBuf {
        path.join("chronica.json")
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let dir = WorldMarker::get_file_path(path);
        let file = File::create(&dir).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&file, self).map_err(|e| e.to_string())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let dir = WorldMarker::get_file_path(path);
        if !dir.exists() {
            return Err(format!("Le dossier n'existe pas: {}", dir.display()));
        }
        let json = fs::read_to_string(dir).map_err(|e| e.to_string())?;
        let world_marker: WorldMarker = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        Ok(world_marker)
    }
}
