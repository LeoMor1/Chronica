use tauri::Manager;

use crate::{
    commands::registry,
    services::{registry::Registry, world::world_registry::WorldRegistry},
};

#[tauri::command]
#[specta::specta]
pub fn get_world_list() -> Result<Vec<WorldRegistry>, String> {
    let reg = Registry::get();

    Ok(reg.list())
}
