mod commands;
mod services;

use specta_typescript::Typescript;
use tauri_specta::{collect_commands, Builder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 1. Le builder specta : il collectionne tes commandes
    let specta_builder = Builder::new()
        .commands(collect_commands![
            commands::commands::save_page,
            commands::commands::load_page,
            commands::commands::list_pages,
            commands::commands::load_world,
            commands::commands::create_world,
        ]);

    // 2. Export des bindings en dev uniquement (AVANT le move dans setup)
    #[cfg(debug_assertions)]
    specta_builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("échec de l'export des bindings");

    // 3. Le builder Tauri : inchangé, sauf l'invoke_handler
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(specta_builder.invoke_handler()) // <- fourni par specta
        .setup(move |app| {
            specta_builder.mount_events(app); // <- le raccord des événements

            // Ton câblage du log, intact
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}