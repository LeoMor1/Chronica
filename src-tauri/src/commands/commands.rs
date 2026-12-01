use std::path;
use std::path::Path;
use std::path::PathBuf;

use log::{error, info};
use tauri::Manager;

use crate::services::pages;
use crate::services::world;
use crate::services::world::World;

fn get_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn save_page(app: tauri::AppHandle, title: String, contents: String) -> Result<(), String> {
    let root = get_root(&app)?;
    match pages::save_page(&root, &title, &contents) {
        Ok(()) => {
            info!("Page '{}' sauvgardée avec succès", title);
            Ok(())
        }
        Err(e) => {
            error!("Échec de sauvegarde de '{}' : {}", title, e);
            Err(e)
        }
    }
}

#[tauri::command]
#[specta::specta]
pub fn load_page(app: tauri::AppHandle, title: String) -> Result<String, String> {
    let root = get_root(&app)?;
    pages::load_page(&root, &title)
}

#[tauri::command]
#[specta::specta]
pub fn list_pages(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let root = get_root(&app)?;
    pages::list_pages(&root)
}

#[tauri::command]
#[specta::specta]
pub fn load_world(path: &Path) -> Result<World, String> {
    world::load_world(path)
}

#[tauri::command]
#[specta::specta]
pub fn create_world(path: &Path, world: World) -> Result<(), String> {
    world::create_world(path, world)
}
