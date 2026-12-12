use std::path::PathBuf;

use tauri::Manager;

/// Returns the application data directory (e.g. `~/.local/share/com.chronica.app`).
pub fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}
