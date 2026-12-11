use std::path::Path;

use crate::{
    commands::world,
    services::{
        registry::{self, Registry},
        world::{World, world_marker::WorldMarker},
    },
};

#[tauri::command]
#[specta::specta]
pub fn open_word(path: &Path) -> Result<World, String> {
    let marker = WorldMarker::load(path)?;
    let world = World::load(marker, path);
    Ok(world)
}

#[tauri::command]
#[specta::specta]
pub fn open_last_word(path: &Path) -> Result<World, String> {
    let registry = Registry::get();
    open_word(registry.get_last_world())
}
