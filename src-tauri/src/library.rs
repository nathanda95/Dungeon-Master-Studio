use crate::{
    assets::{self, Media},
    contracts::{self, Error, Result},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::io::Cursor;
use tauri::{ipc::Response, State, WebviewWindow};
use uuid::Uuid;

const CATEGORIES: &[&str] = &[
    "map",
    "illustration",
    "portrait",
    "token",
    "music",
    "ambience",
    "environment",
    "effect",
    "document",
    "reveal",
    "other",
];

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    id: String,
    name: String,
    parent_id: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    id: String,
    name: String,
    mime_type: String,
    byte_size: i64,
    folder_id: Option<String>,
    favorite: bool,
    #[serde(serialize_with = "serialize_tags")]
    tags: String,
    #[serde(serialize_with = "serialize_tags")]
    categories: String,
}

fn serialize_tags<S: serde::Serializer>(
    value: &str,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    let list: Vec<String> = serde_json::from_str(value).map_err(serde::ser::Error::custom)?;
    list.serialize(serializer)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Metadata {
    name: String,
    folder_id: Option<String>,
    favorite: bool,
    tags: Vec<String>,
    categories: Vec<String>,
}

fn optional_id(id: Option<&str>) -> Result<()> {
    id.map_or(Ok(()), contracts::id)
}

#[tauri::command]
pub async fn library_folders(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
) -> Result<Vec<Folder>> {
    contracts::gm(&window)?;
    Ok(sqlx::query_as(
        "SELECT id,name,parent_id FROM asset_folders ORDER BY name COLLATE NOCASE,id",
    )
    .fetch_all(&*pool)
    .await?)
}

async fn save_folder(
    pool: &SqlitePool,
    folder: Option<String>,
    name: &str,
    parent: Option<String>,
) -> Result<String> {
    let name = contracts::text(name, 100, true)?;
    optional_id(folder.as_deref())?;
    optional_id(parent.as_deref())?;
    let id = folder.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    if let Some(parent) = &parent {
        let cycle: bool = sqlx::query_scalar("WITH RECURSIVE ancestors(id,parent_id) AS (
            SELECT id,parent_id FROM asset_folders WHERE id=?
            UNION SELECT af.id,af.parent_id FROM asset_folders af JOIN ancestors a ON af.id=a.parent_id
        ) SELECT EXISTS(SELECT 1 FROM ancestors WHERE id=?)")
            .bind(parent).bind(&id).fetch_one(&mut *tx).await?;
        if cycle {
            return Err(Error::invalid(
                "Un dossier ne peut pas être déplacé dans sa propre arborescence.",
            ));
        }
    }
    let affected = if folder.is_some() {
        sqlx::query("UPDATE asset_folders SET name=?,parent_id=? WHERE id=?")
            .bind(name)
            .bind(parent)
            .bind(&id)
            .execute(&mut *tx)
            .await?
    } else {
        sqlx::query("INSERT INTO asset_folders(id,name,parent_id,created_at_ms) VALUES(?,?,?,?)")
            .bind(&id)
            .bind(name)
            .bind(parent)
            .bind(contracts::now())
            .execute(&mut *tx)
            .await?
    };
    if affected.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn library_save_folder(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    folder: Option<String>,
    name: String,
    parent: Option<String>,
) -> Result<String> {
    contracts::gm(&window)?;
    save_folder(&pool, folder, &name, parent).await
}

#[tauri::command]
pub async fn library_remove_folder(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    let affected = sqlx::query("DELETE FROM asset_folders WHERE id=? AND NOT EXISTS(SELECT 1 FROM assets WHERE folder_id=?)")
        .bind(&id).bind(&id).execute(&*pool).await?;
    if affected.rows_affected() != 1 {
        return Err(Error::invalid(
            "Dossier introuvable ou utilisé par une ressource.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn library_entries(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
) -> Result<Vec<Entry>> {
    contracts::gm(&window)?;
    Ok(sqlx::query_as("SELECT a.id,a.name,f.mime_type,f.byte_size,a.folder_id,a.favorite,
        (SELECT json_group_array(tag) FROM asset_tags WHERE asset_id=a.id ORDER BY tag) AS tags,
        (SELECT json_group_array(category) FROM asset_categories WHERE asset_id=a.id ORDER BY category) AS categories
        FROM assets a JOIN asset_files f ON f.sha256=a.file_hash WHERE a.archived=0
        ORDER BY a.favorite DESC,a.name COLLATE NOCASE,a.id")
        .fetch_all(&*pool).await?)
}

#[tauri::command]
pub async fn library_update(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    metadata: Metadata,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    optional_id(metadata.folder_id.as_deref())?;
    let name = contracts::text(&metadata.name, 255, true)?;
    if metadata.tags.len() > 25
        || metadata.categories.len() > CATEGORIES.len()
        || !metadata
            .categories
            .iter()
            .all(|category| CATEGORIES.contains(&category.as_str()))
    {
        return Err(Error::invalid(
            "Catégories ou nombre d’étiquettes invalides.",
        ));
    }
    let tags = metadata
        .tags
        .iter()
        .map(|tag| contracts::text(tag, 50, true))
        .collect::<Result<Vec<_>>>()?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let changed =
        sqlx::query("UPDATE assets SET name=?,folder_id=?,favorite=?,updated_at_ms=? WHERE id=?")
            .bind(name)
            .bind(metadata.folder_id)
            .bind(metadata.favorite)
            .bind(contracts::now())
            .bind(&id)
            .execute(&mut *tx)
            .await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    sqlx::query("DELETE FROM asset_tags WHERE asset_id=?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM asset_categories WHERE asset_id=?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    for tag in tags {
        sqlx::query("INSERT INTO asset_tags(asset_id,tag) VALUES(?,?) ON CONFLICT DO NOTHING")
            .bind(&id)
            .bind(tag)
            .execute(&mut *tx)
            .await?;
    }
    for category in metadata.categories {
        sqlx::query(
            "INSERT INTO asset_categories(asset_id,category) VALUES(?,?) ON CONFLICT DO NOTHING",
        )
        .bind(&id)
        .bind(category)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn library_thumbnail(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    id: String,
) -> Result<Response> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    let (path, mime) = assets::asset_path(&pool, &media, &id).await?;
    if !mime.starts_with("image/") {
        return Err(Error::invalid("La miniature est réservée aux images."));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let error = || Error::invalid("Miniature indisponible.");
        let bytes = assets::read_bounded(&path)?;
        let image = image::load_from_memory(&bytes).map_err(|_| error())?;
        let mut buffer = Cursor::new(Vec::new());
        image
            .thumbnail(128, 128)
            .write_to(&mut buffer, image::ImageFormat::WebP)
            .map_err(|_| error())?;
        Ok(Response::new(buffer.into_inner()))
    })
    .await
    .map_err(|_| Error::invalid("Miniature indisponible."))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folders_reject_nested_cycles_transactionally() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let pool = crate::database::open(&folder.path().join("library.sqlite"))
                .await
                .unwrap();
            let a = save_folder(&pool, None, "A", None).await.unwrap();
            let b = save_folder(&pool, None, "B", Some(a.clone()))
                .await
                .unwrap();
            assert!(save_folder(&pool, Some(a.clone()), "Cycle", Some(b))
                .await
                .is_err());
            let saved: Folder =
                sqlx::query_as("SELECT id,name,parent_id FROM asset_folders WHERE id=?")
                    .bind(a)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert_eq!(saved.name, "A");
            assert!(saved.parent_id.is_none());
        });
    }
}
