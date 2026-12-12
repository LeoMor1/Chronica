use std::path::Path;

use crate::features::{
    registry::service::Registry,
    world::{World, marker::WorldMarker},
};

#[tauri::command]
#[specta::specta]
pub fn open_world(path: &Path) -> Result<World, String> {
    let marker = WorldMarker::load(path)?;
    let world = World::load(marker, path);
    Ok(world)
}

#[tauri::command]
#[specta::specta]
pub fn open_last_world() -> Result<World, String> {
    let registry = Registry::get();
    let last = registry.get_last_world().to_path_buf();
    drop(registry);
    open_world(&last)
}
