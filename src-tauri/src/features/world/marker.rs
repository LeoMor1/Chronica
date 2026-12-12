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

    pub fn file_path(dir: &Path) -> PathBuf {
        dir.join("chronica.json")
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let file_path = WorldMarker::file_path(dir);
        let file = File::create(&file_path).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&file, self).map_err(|e| e.to_string())
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        let file_path = WorldMarker::file_path(dir);
        if !file_path.exists() {
            return Err(format!("Le dossier n'existe pas: {}", file_path.display()));
        }
        let json = fs::read_to_string(file_path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}
