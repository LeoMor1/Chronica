use std::path::PathBuf;

use tauri::Manager;

/// Retourne le dossier de données de l'application
/// (ex. `~/.local/share/com.chronica.app` sur Linux).
///
/// # Erreurs
/// Retourne une erreur si Tauri ne parvient pas à résoudre le chemin.
pub fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}
