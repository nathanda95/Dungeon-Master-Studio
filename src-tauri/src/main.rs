#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "window-spike")]
mod ipc_spike;
#[cfg(feature = "window-spike")]
mod window_spike;

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "window-spike")]
    let builder = window_spike::install(builder);

    builder
        .run(tauri::generate_context!())
        .expect("Impossible de démarrer Dungeon Master Studio");
}
