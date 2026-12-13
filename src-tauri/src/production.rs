use crate::{assets, contracts, database, windows, workspaces};
use std::fs;
use tauri::{Builder, DragDropEvent, Manager, WindowEvent, Wry};

pub fn install(builder: Builder<Wry>) -> Builder<Wry> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(windows::Players::default())
        .setup(|app| {
            let data = app.path().app_local_data_dir()?;
            let media = data.join("media");
            fs::create_dir_all(&media)?;
            let pool = tauri::async_runtime::block_on(database::open(&data.join("dms.sqlite")))?;
            app.manage(pool);
            app.manage(assets::Media::new(media));
            windows::watch(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "gm" {
                return;
            }
            match event {
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                    assets::dropped(window.app_handle().clone(), paths.clone());
                }
                WindowEvent::Destroyed => {
                    if let Some(player) = window.app_handle().get_webview_window("player") {
                        let _ = player.destroy();
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            contracts::player_state,
            contracts::validate_screen_point,
            workspaces::campaigns,
            workspaces::save_campaign,
            workspaces::select_campaign,
            workspaces::archive_campaign,
            workspaces::delete_campaign,
            workspaces::sessions,
            workspaces::save_session,
            workspaces::set_session_status,
            assets::assets,
            assets::import_assets,
            assets::drop_report,
            assets::preview_asset,
            assets::delete_asset,
            windows::player_screens,
            windows::open_player,
            windows::close_player,
            windows::fullscreen_player,
            crate::reveal_lab::lab_reveal
        ])
}
