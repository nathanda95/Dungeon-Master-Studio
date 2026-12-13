#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod contracts;
mod database;
mod production;
mod reveal_lab;
mod windows;
mod workspaces;

#[cfg(feature = "window-spike")]
mod ipc_spike;
#[cfg(feature = "window-spike")]
mod window_spike;

fn main() {
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();
    #[cfg(feature = "window-spike")]
    let builder = if matches!(
        context.config().identifier.as_str(),
        "com.nathanda95.dungeon-master-studio.window-spike"
            | "com.nathanda95.dungeon-master-studio.ipc-spike"
    ) {
        window_spike::install(builder)
    } else {
        production::install(builder)
    };
    #[cfg(not(feature = "window-spike"))]
    let builder = production::install(builder);

    builder
        .run(context)
        .expect("Impossible de démarrer Dungeon Master Studio");
}
