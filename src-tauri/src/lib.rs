pub mod app;
pub mod features;
pub mod utils;

use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

use crate::features::registry::service::Registry;

/// Point d'entrée de l'application Tauri.
///
/// Configure specta (génération des bindings TypeScript en debug), enregistre
/// toutes les commandes IPC, initialise le logger et le registre global,
/// puis lance la boucle d'événements Tauri.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let specta_builder = Builder::new().commands(collect_commands![
        features::pages::commands::save_page,
        features::pages::commands::load_page,
        features::pages::commands::list_pages,
        features::registry::commands::get_world_list,
        features::world::commands::open_world,
        features::world::commands::open_last_world,
        features::world::commands::create_world,
    ]);

    #[cfg(debug_assertions)]
    specta_builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("échec de l'export des bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app| {
            specta_builder.mount_events(app);

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let dir = app::data_dir(app.handle())?;
            Registry::init(&dir)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
