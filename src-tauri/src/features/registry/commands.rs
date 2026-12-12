use crate::features::{registry::service::Registry, world::entry::WorldEntry};

#[tauri::command]
#[specta::specta]
pub fn get_world_list() -> Result<Vec<WorldEntry>, String> {
    let reg = Registry::get();
    Ok(reg.list())
}
