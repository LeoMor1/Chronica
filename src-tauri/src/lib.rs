mod commands;
mod services;

use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

use crate::services::registry::Registry;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 1. Le builder specta : il collectionne tes commandes
    let specta_builder = Builder::new().commands(collect_commands![
        commands::pages::save_page,
        commands::pages::load_page,
        commands::pages::list_pages,
        commands::registry::get_world_list,
    ]);

    // 2. Export des bindings en dev uniquement (AVANT le move dans setup)
    #[cfg(debug_assertions)]
    specta_builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("échec de l'export des bindings");

    // 3. Le builder Tauri
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(specta_builder.invoke_handler()) // <- fourni par specta
        .setup(move |app| {
            specta_builder.mount_events(app); // <- le raccord des événements

            // Câblage du log
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;

            Registry::init(&dir)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
