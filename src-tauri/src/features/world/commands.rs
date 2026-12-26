use std::{fs, path::Path};

use crate::{
    features::{
        registry::service::Registry,
        world::{World, entry::WorldEntry, marker::WorldMarker},
    },
    utils::text::unique_dir,
};

/// Commande IPC : ouvre un monde depuis le dossier `path`.
///
/// Lit le fichier `chronica.json` (via [`WorldMarker::load`]) et construit
/// un [`World`] à partir du marqueur et du chemin.
#[tauri::command]
#[specta::specta]
pub fn open_world(path: &Path) -> Result<World, String> {
    let marker = WorldMarker::load(path)?;
    let world = World::load(marker, path);
    Ok(world)
}

/// Commande IPC : ouvre le dernier monde utilisé (stocké dans le registre global).
#[tauri::command]
#[specta::specta]
pub fn open_last_world() -> Result<World, String> {
    let registry = Registry::get();
    let last = registry.get_last_world().to_path_buf();
    drop(registry);
    open_world(&last)
}

/// Commande IPC : crée un nouveau monde dans le dossier `path` avec le `title` donné.
///
/// Écrit `chronica.json`, enregistre le monde dans le registre global et le définit
/// comme dernier monde ouvert.
///
/// # Erreurs
/// Si un fichier `chronica.json` existe déjà dans `path`.
#[tauri::command]
#[specta::specta]
pub fn create_world(parent: &Path, title: String) -> Result<World, String> {
    if WorldMarker::file_path(parent).exists() {
        return Err(format!("Le world existe deja"));
    }

    let world_path = unique_dir(parent, &title);
    fs::create_dir_all(&world_path).map_err(|e| e.to_string())?;

    let marker = WorldMarker::new(&title);
    marker.save(&world_path)?;

    let new_world = World::load(marker, &world_path);

    let mut reg = Registry::get();

    reg.add_world(WorldEntry::new(&new_world));
    reg.set_last_world(&world_path);
    reg.save()?;

    Ok(new_world)
}
