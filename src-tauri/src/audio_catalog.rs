use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    asset_id: String,
    channel: String,
    gain: f64,
    #[sqlx(rename = "loop")]
    looping: bool,
}

#[derive(FromRow, Serialize)]
pub struct Collection {
    id: String,
    name: String,
    mode: String,
    #[sqlx(skip)]
    tracks: Vec<Track>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Button {
    id: String,
    name: String,
    asset_id: String,
    category: Option<String>,
    gain: f64,
    behavior: String,
    shortcut: Option<String>,
    favorite: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrackDraft {
    asset_id: String,
    channel: String,
    gain: f64,
    looping: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ButtonDraft {
    id: Option<String>,
    name: String,
    asset_id: String,
    category: String,
    gain: f64,
    behavior: String,
    shortcut: Option<String>,
    favorite: bool,
}

async fn validate_asset(db: &mut SqliteConnection, id: &str, short: bool) -> Result<()> {
    contracts::id(id)?;
    if !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM assets a JOIN asset_files f ON f.sha256=a.file_hash
        WHERE a.id=? AND f.mime_type LIKE 'audio/%' AND a.archived=0 AND (NOT ? OR f.byte_size<=4194304))")
        .bind(id).bind(short).fetch_one(db).await? {
        return Err(Error::invalid("Choisis un fichier audio valide. Les effets sont limités à 4 Mio."));
    }
    Ok(())
}

#[tauri::command]
pub async fn audio_collections(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    preset: bool,
) -> Result<Vec<Collection>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    let mut tx = pool.begin().await?;
    let list = if preset {
        "SELECT id,name,'' AS mode FROM audio_presets WHERE campaign_id=? ORDER BY name,id"
    } else {
        "SELECT id,name,mode FROM playlists WHERE campaign_id=? ORDER BY name,id"
    };
    let items = if preset {
        "SELECT asset_id,channel,gain,loop FROM audio_preset_tracks WHERE preset_id=? ORDER BY sort_order"
    } else {
        "SELECT asset_id,'music' AS channel,1.0 AS gain,0 AS loop FROM playlist_items WHERE playlist_id=? ORDER BY sort_order"
    };
    let mut collections: Vec<Collection> = sqlx::query_as(list)
        .bind(campaign)
        .fetch_all(&mut *tx)
        .await?;
    for collection in &mut collections {
        collection.tracks = sqlx::query_as(items)
            .bind(&collection.id)
            .fetch_all(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(collections)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CollectionDraft {
    id: Option<String>,
    name: String,
    mode: String,
    tracks: Vec<TrackDraft>,
}

async fn save_collection(
    pool: &SqlitePool,
    campaign: &str,
    preset: bool,
    draft: CollectionDraft,
) -> Result<String> {
    contracts::id(campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let name = contracts::text(&draft.name, 120, true)?;
    if draft.tracks.is_empty()
        || draft.tracks.len() > 200
        || (!preset
            && !matches!(
                draft.mode.as_str(),
                "sequential" | "repeat_all" | "repeat_one" | "shuffle"
            ))
    {
        return Err(Error::invalid(
            "La collection ou son mode de lecture est invalide.",
        ));
    }
    let mut distinct = std::collections::HashSet::new();
    if preset
        && draft.tracks.iter().any(|t| {
            !(0.0..=1.0).contains(&t.gain)
                || !matches!(t.channel.as_str(), "music" | "ambience" | "environment")
                || !distinct.insert(&t.channel)
        })
    {
        return Err(Error::invalid(
            "Choisis au plus une piste par canal continu et un volume valide.",
        ));
    }
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let result = if preset {
        sqlx::query(
            "INSERT INTO audio_presets(id,campaign_id,name,created_at_ms,updated_at_ms)
            SELECT ?,id,?,?,? FROM campaigns WHERE id=? AND archived=0
            ON CONFLICT(id) DO UPDATE SET name=excluded.name,updated_at_ms=excluded.updated_at_ms
            WHERE audio_presets.campaign_id=excluded.campaign_id",
        )
        .bind(&id)
        .bind(name)
        .bind(now)
        .bind(now)
        .bind(campaign)
        .execute(&mut *tx)
        .await?
    } else {
        sqlx::query("INSERT INTO playlists(id,campaign_id,name,mode,created_at_ms,updated_at_ms)
            SELECT ?,id,?,?,?,? FROM campaigns WHERE id=? AND archived=0
            ON CONFLICT(id) DO UPDATE SET name=excluded.name,mode=excluded.mode,updated_at_ms=excluded.updated_at_ms
            WHERE playlists.campaign_id=excluded.campaign_id")
            .bind(&id).bind(name).bind(draft.mode).bind(now).bind(now).bind(campaign).execute(&mut *tx).await?
    };
    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    let delete = if preset {
        "DELETE FROM audio_preset_tracks WHERE preset_id=?"
    } else {
        "DELETE FROM playlist_items WHERE playlist_id=?"
    };
    sqlx::query(delete).bind(&id).execute(&mut *tx).await?;
    for (index, track) in draft.tracks.into_iter().enumerate() {
        validate_asset(&mut tx, &track.asset_id, false).await?;
        let key = Uuid::new_v4().to_string();
        if preset {
            sqlx::query("INSERT INTO audio_preset_tracks(id,campaign_id,preset_id,asset_id,channel,gain,loop,sort_order) VALUES(?,?,?,?,?,?,?,?)")
                .bind(key).bind(campaign).bind(&id).bind(track.asset_id).bind(track.channel).bind(track.gain).bind(track.looping)
                .bind(index as i64).execute(&mut *tx).await?;
        } else {
            sqlx::query("INSERT INTO playlist_items(id,campaign_id,playlist_id,asset_id,sort_order) VALUES(?,?,?,?,?)")
                .bind(key).bind(campaign).bind(&id).bind(track.asset_id).bind(index as i64).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn audio_save_collection(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    preset: bool,
    draft: CollectionDraft,
) -> Result<String> {
    contracts::gm(&window)?;
    save_collection(&pool, &campaign, preset, draft).await
}

#[tauri::command]
pub async fn audio_remove_collection(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    preset: bool,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    contracts::id(&campaign)?;
    let table = if preset { "audio_presets" } else { "playlists" };
    let query = format!("DELETE FROM {table} WHERE id=? AND campaign_id=?");
    if sqlx::query(&query)
        .bind(id)
        .bind(campaign)
        .execute(&*pool)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

#[tauri::command]
pub async fn audio_link_preset(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene: String,
    template: bool,
    preset: Option<String>,
    session_id: Option<String>,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&scene)?;
    if let Some(id) = &preset {
        contracts::id(id)?;
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (session, campaign) = crate::studio::scope(&mut tx, session_id.as_deref()).await?;
    let sql = if template {
        "UPDATE scene_templates SET audio_preset_id=?,updated_at_ms=? WHERE id=? AND campaign_id=?"
    } else {
        "UPDATE session_scenes SET audio_preset_id=?,updated_at_ms=? WHERE id=? AND session_id=?"
    };
    if sqlx::query(sql)
        .bind(preset)
        .bind(contracts::now())
        .bind(scene)
        .bind(if template { campaign } else { session })
        .execute(&mut *tx)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn soundboard_list(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
) -> Result<Vec<Button>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    Ok(sqlx::query_as(
        "SELECT id,name,asset_id,category,gain,behavior,shortcut,favorite FROM soundboard_buttons
        WHERE campaign_id=? ORDER BY favorite DESC,category COLLATE NOCASE,sort_order,id",
    )
    .bind(campaign)
    .fetch_all(&*pool)
    .await?)
}

#[tauri::command]
pub async fn soundboard_save(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    draft: ButtonDraft,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let name = contracts::text(&draft.name, 120, true)?;
    let category = contracts::text(&draft.category, 60, false)?;
    if !(0.0..=1.0).contains(&draft.gain)
        || !matches!(draft.behavior.as_str(), "overlap" | "restart" | "ignore")
        || draft.shortcut.as_ref().is_some_and(|key| {
            key.len() != 1 || !key.bytes().all(|byte| matches!(byte, b'1'..=b'9'))
        })
    {
        return Err(Error::invalid("Volume, répétition ou raccourci invalide."));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    validate_asset(&mut tx, &draft.asset_id, true).await?;
    if let Some(key) = &draft.shortcut {
        let duplicate: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM soundboard_buttons WHERE campaign_id=? AND shortcut=? AND id<>?)")
            .bind(&campaign).bind(key).bind(&id).fetch_one(&mut *tx).await?;
        if duplicate {
            return Err(Error::invalid("Ce raccourci est déjà associé à un effet."));
        }
    }
    let changed = sqlx::query("INSERT INTO soundboard_buttons(id,campaign_id,name,asset_id,category,gain,behavior,shortcut,favorite,sort_order)
        SELECT ?,id,?,?,?,?,?,?,?,(SELECT coalesce(max(sort_order)+1,0) FROM soundboard_buttons WHERE campaign_id=?) FROM campaigns WHERE id=? AND archived=0
        ON CONFLICT(id) DO UPDATE SET name=excluded.name,asset_id=excluded.asset_id,category=excluded.category,gain=excluded.gain,
        behavior=excluded.behavior,shortcut=excluded.shortcut,favorite=excluded.favorite WHERE soundboard_buttons.campaign_id=excluded.campaign_id")
        .bind(&id).bind(name).bind(draft.asset_id).bind(category).bind(draft.gain).bind(draft.behavior)
        .bind(draft.shortcut).bind(draft.favorite).bind(&campaign).bind(&campaign).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn soundboard_remove(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    if sqlx::query("DELETE FROM soundboard_buttons WHERE campaign_id=? AND id=?")
        .bind(campaign)
        .bind(id)
        .execute(&*pool)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_edits_are_transactional_and_keep_media_references() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("audio.sqlite"))
                .await
                .unwrap();
            let (campaign, _) = crate::test_support::workspace(&db).await;
            let audio = crate::test_support::asset(&db, "audio/wav").await;
            let image = crate::test_support::asset(&db, "image/png").await;
            let track = |asset_id: &str, channel: &str| TrackDraft {
                asset_id: asset_id.into(),
                channel: channel.into(),
                gain: 0.5,
                looping: true,
            };
            let draft = |id, tracks| CollectionDraft {
                id,
                name: "Collection".into(),
                mode: "repeat_all".into(),
                tracks,
            };
            let playlist = save_collection(
                &db,
                &campaign,
                false,
                draft(None, vec![track(&audio, "music"), track(&audio, "music")]),
            )
            .await
            .unwrap();
            assert!(save_collection(
                &db,
                &campaign,
                false,
                draft(Some(playlist.clone()), vec![track(&image, "music")])
            )
            .await
            .is_err());
            let items: i64 =
                sqlx::query_scalar("SELECT count(*) FROM playlist_items WHERE playlist_id=?")
                    .bind(playlist)
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(items, 2);
            assert!(save_collection(
                &db,
                &campaign,
                true,
                draft(None, vec![track(&audio, "music"), track(&audio, "music")])
            )
            .await
            .is_err());
            let preset = save_collection(
                &db,
                &campaign,
                true,
                draft(
                    None,
                    vec![track(&audio, "music"), track(&audio, "ambience")],
                ),
            )
            .await
            .unwrap();
            let items: i64 =
                sqlx::query_scalar("SELECT count(*) FROM audio_preset_tracks WHERE preset_id=?")
                    .bind(preset)
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(items, 2);
            assert!(sqlx::query("DELETE FROM assets WHERE id=?")
                .bind(audio)
                .execute(&db)
                .await
                .is_err());
        });
    }
}
