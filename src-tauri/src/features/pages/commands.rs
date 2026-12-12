use log::{error, info};

use crate::{app, features::pages::service};

#[tauri::command]
#[specta::specta]
pub fn save_page(app_handle: tauri::AppHandle, title: String, contents: String) -> Result<(), String> {
    let root = app::data_dir(&app_handle)?;
    match service::save_page(&root, &title, &contents) {
        Ok(()) => {
            info!("Page '{}' sauvegardée avec succès", title);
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
pub fn load_page(app_handle: tauri::AppHandle, title: String) -> Result<String, String> {
    let root = app::data_dir(&app_handle)?;
    service::load_page(&root, &title)
}

#[tauri::command]
#[specta::specta]
pub fn list_pages(app_handle: tauri::AppHandle) -> Result<Vec<String>, String> {
    let root = app::data_dir(&app_handle)?;
    service::list_pages(&root)
}
