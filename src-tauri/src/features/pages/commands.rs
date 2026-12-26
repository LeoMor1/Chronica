use log::{error, info};

use crate::{app, features::pages::service};

/// Commande IPC : sauvegarde une page markdown dans `app_data_dir/pages/<slug>.md`.
///
/// Le titre est slugifié via [`crate::utils::text::sanitize`] pour former le nom de fichier.
/// Loggue le succès ou l'échec.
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

/// Commande IPC : lit le contenu d'une page markdown à partir de son titre.
#[tauri::command]
#[specta::specta]
pub fn load_page(app_handle: tauri::AppHandle, title: String) -> Result<String, String> {
    let root = app::data_dir(&app_handle)?;
    service::load_page(&root, &title)
}

/// Commande IPC : liste les titres de toutes les pages disponibles (sans l'extension `.md`),
/// triés par ordre alphabétique.
#[tauri::command]
#[specta::specta]
pub fn list_pages(app_handle: tauri::AppHandle) -> Result<Vec<String>, String> {
    let root = app::data_dir(&app_handle)?;
    service::list_pages(&root)
}
