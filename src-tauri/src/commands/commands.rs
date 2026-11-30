use std::path::PathBuf;

use log::{info, error};
use tauri::Manager;

use crate::services::ping;
use crate::services::pages;

fn get_root(app: &tauri::AppHandle) -> Result<PathBuf, String>{
    app.path().app_data_dir().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ping(name: &str) -> String {
    ping::fs_ping(name)
}

#[tauri::command]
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
pub fn load_page(app: tauri::AppHandle, title: String) -> Result<String, String> {
    let root = get_root(&app)?;
    pages::load_page(&root, &title)
}

#[tauri::command]
pub fn list_pages(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let root = get_root(&app)?;
    pages::list_pages(&root)
}