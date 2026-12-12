use std::path::Path;

use crate::{
    app,
    features::{
        registry::service::Registry,
        world::{
            World,
            entry::WorldEntry,
            marker::{self, WorldMarker},
        },
    },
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

#[tauri::command]
#[specta::specta]
pub fn create_world(path: &Path, title: String) -> Result<World, String> {
    if WorldMarker::file_path(path).exists() {
        return Err(format!("Le wolrd existe deja"));
    }

    let marker = WorldMarker::new(&title);
    marker.save(path)?;

    let new_world = World::load(marker, path);

    let mut reg = Registry::get();

    reg.add_world(WorldEntry::new(&new_world));
    reg.set_last_world(path);
    reg.save()?;

    Ok(new_world)
}
