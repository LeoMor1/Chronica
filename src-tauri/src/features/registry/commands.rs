use crate::features::{registry::service::Registry, world::entry::WorldEntry};

/// Commande IPC : retourne la liste de tous les mondes enregistrés
/// (titre + chemin), lue depuis le registre global.
#[tauri::command]
#[specta::specta]
pub fn get_world_list() -> Result<Vec<WorldEntry>, String> {
    let reg = Registry::get();
    Ok(reg.list())
}
