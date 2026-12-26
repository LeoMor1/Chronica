// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Point d'entrée du binaire : délègue à [`chronica_lib::run`].
fn main() {
    chronica_lib::run()
}
