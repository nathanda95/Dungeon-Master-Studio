use crate::{
    assets, audio_catalog, backup, combat, contracts, database, encounters, journal, library, maps,
    projection, sheets, studio, tokens, windows, workspaces,
};
use std::fs;
use tauri::{Builder, DragDropEvent, Manager, WindowEvent, Wry};

pub fn install(builder: Builder<Wry>) -> Builder<Wry> {
    builder
        .register_asynchronous_uri_scheme_protocol("dms-audio", crate::audio_stream::serve)
        .plugin(tauri_plugin_dialog::init())
        .manage(windows::Players::default())
        .manage(projection::Projection::default())
        .setup(|app| {
            let data = app.path().app_local_data_dir()?;
            let media = data.join("media");
            fs::create_dir_all(&media)?;
            let backups = backup::Backups::new(&data);
            let pool = tauri::async_runtime::block_on(database::open_production(
                &data.join("dms.sqlite"),
                &backups,
            ))
            .map_err(|error| std::io::Error::other(error.message()))?;
            tauri::async_runtime::block_on(crate::compendium::seed(&pool))
                .map_err(|error| std::io::Error::other(error.message()))?;
            app.manage(pool);
            app.manage(backups);
            app.manage(assets::Media::new(media));
            windows::watch(app.handle().clone());
            projection::reveals::watch(app.handle().clone());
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
            combat::combat_list,
            combat::combat_create,
            combat::combat_health_history,
            combat::combat_action,
            sheets::sheets_list,
            sheets::sheet_save,
            sheets::sheet_profile,
            sheets::sheet_rest,
            sheets::sheet_discoveries,
            sheets::sheet_grant_discovery,
            crate::compendium::compendium_search,
            crate::compendium::compendium_copy_creature,
            crate::dnd_checks::dnd_check,
            sheets::sheet_save_profile,
            sheets::sheet_archive,
            sheets::sheet_add_to_combat,
            sheets::sheet_commit_health,
            encounters::encounter_list,
            encounters::encounter_save,
            encounters::encounter_activate,
            audio_catalog::audio_collections,
            audio_catalog::audio_save_collection,
            audio_catalog::audio_remove_collection,
            audio_catalog::audio_link_preset,
            audio_catalog::soundboard_list,
            audio_catalog::soundboard_save,
            audio_catalog::soundboard_remove,
            studio::studio_scenes,
            studio::studio_sessions,
            studio::studio_create_scene,
            studio::studio_edit,
            studio::studio_reorder,
            studio::studio_copy_scene,
            backup::backup_list,
            backup::backup_create,
            backup::backup_restore,
            projection::projection_snapshot,
            projection::reveals::projection_reveal_image,
            projection::reveals::reveal_context,
            projection::reveals::reveal_publish,
            projection::reveals::reveal_history,
            projection::reveals::reveal_edit,
            projection::reveals::reveal_resume,
            crate::reveal_studio::reveal_catalog,
            crate::reveal_studio::reveal_save,
            crate::reveal_studio::reveal_save_group,
            crate::reveal_studio::reveal_archive,
            crate::reveal_studio::reveal_scene_links,
            crate::reveal_studio::reveal_link_scene,
            projection::projection_image,
            projection::projection_token_image,
            tokens::map_tokens,
            tokens::edit_map_token,
            projection::projection_control,
            projection::projection_combat,
            projection::gm_projection,
            projection::create_image_scene,
            projection::prepare_scene,
            projection::broadcast_scene,
            maps::map_view,
            maps::map_grid,
            maps::map_camera,
            maps::map_fog,
            journal::journal_notes,
            journal::journal_new_id,
            journal::journal_save,
            journal::journal_delete,
            journal::close_gm_after_journal,
            workspaces::campaigns,
            workspaces::save_campaign,
            workspaces::select_campaign,
            workspaces::archive_campaign,
            workspaces::delete_campaign,
            workspaces::sessions,
            workspaces::save_session,
            workspaces::set_session_status,
            assets::assets,
            library::library_entries,
            library::library_folders,
            library::library_save_folder,
            library::library_remove_folder,
            library::library_update,
            library::library_thumbnail,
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
