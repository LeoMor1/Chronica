use std::{fs::{self, File}, path::{self, Path, PathBuf}};
use serde::{Deserialize, Serialize};
use serde_json::to_string;

use crate::services::world;


#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct World {
    title: String,
    version: f32,
}

fn world_dir(path: &Path) -> PathBuf {
    path.join("chronica.json")
}

pub fn create_world(path: &Path, world: World) -> Result<(), String>{
    let dir = world_dir(path);
    let file = File::create(&dir).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&file, &world).map_err(|e| e.to_string())
}

pub fn load_world(path: &Path) -> Result<World, String> {
    let dir = world_dir(path);
    if !dir.exists() {
        return Err(format!("Le dossier n'existe pas: {}", dir.display()));
    }
    let json = fs::read_to_string(dir).map_err(|e| e.to_string())?;
    let world: World = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    Ok(world)
}