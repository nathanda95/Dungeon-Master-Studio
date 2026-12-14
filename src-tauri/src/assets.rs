use crate::contracts::{self, Error, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use symphonia::core::{
    codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions,
    probe::Hint,
};
use tauri::{ipc::Response, AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

const LIMIT: u64 = 32 * 1024 * 1024;

pub struct Media {
    root: PathBuf,
    dropped: Mutex<Vec<Outcome>>,
}

impl Media {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            dropped: Mutex::default(),
        }
    }
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    id: String,
    name: String,
    mime_type: String,
    byte_size: i64,
}

#[derive(Serialize)]
pub struct Outcome {
    name: String,
    error: Option<String>,
}

fn storage() -> Error {
    Error::new(
        "storage",
        "Impossible de lire ou d’enregistrer le média local.",
    )
}

fn unsupported() -> Error {
    Error::invalid("Format illisible ou non pris en charge.")
}

struct MediaFormat {
    extension: &'static str,
    mime: &'static str,
    dimensions: Option<(u32, u32)>,
}

fn format(bytes: &[u8]) -> Result<MediaFormat> {
    if let Ok(kind) = image::guess_format(bytes) {
        let (extension, mime) = match kind {
            image::ImageFormat::Png => ("png", "image/png"),
            image::ImageFormat::Jpeg => ("jpg", "image/jpeg"),
            image::ImageFormat::WebP => ("webp", "image/webp"),
            _ => return Err(unsupported()),
        };
        let mut reader = image::ImageReader::with_format(Cursor::new(bytes), kind);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        reader.limits(limits);
        let decoded = reader.decode().map_err(|_| unsupported())?;
        return Ok(MediaFormat {
            extension,
            mime,
            dimensions: Some((decoded.width(), decoded.height())),
        });
    }
    let (extension, mime) = if bytes.starts_with(b"OggS") {
        ("ogg", "audio/ogg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") {
        ("wav", "audio/wav")
    } else if bytes.starts_with(b"ID3")
        || (bytes.first() == Some(&0xff) && bytes.get(1).is_some_and(|b| b & 0xe0 == 0xe0))
    {
        ("mp3", "audio/mpeg")
    } else {
        return Err(unsupported());
    };
    let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(extension);
    let mut source = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|_| unsupported())?
        .format;
    let track = source.default_track().ok_or_else(unsupported)?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|_| unsupported())?;
    // Validate actual decodable audio, with a bound on the number of skipped packets.
    for _ in 0..64 {
        let packet = source.next_packet().map_err(|_| unsupported())?;
        if packet.track_id() == track_id
            && decoder
                .decode(&packet)
                .is_ok_and(|audio| audio.frames() > 0)
        {
            return Ok(MediaFormat {
                extension,
                mime,
                dimensions: None,
            });
        }
    }
    Err(unsupported())
}

pub(crate) fn safe_name(value: &str) -> bool {
    let Some((hash, extension)) = value.split_once('.') else {
        return false;
    };
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        && matches!(extension, "png" | "jpg" | "webp" | "ogg" | "wav" | "mp3")
}

pub(crate) fn read_bounded(path: &Path) -> Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).map_err(|_| storage())?;
    if !metadata.is_file() || metadata.len() > LIMIT {
        return Err(Error::invalid("Fichier ordinaire requis, limité à 32 Mio."));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|_| storage())?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| storage())?;
    if bytes.len() as u64 > LIMIT {
        return Err(Error::invalid("Fichier supérieur à 32 Mio."));
    }
    Ok(bytes)
}

async fn import_one(pool: &SqlitePool, root: &Path, path: &Path) -> Result<()> {
    let name = path
        .file_name()
        .and_then(|part| part.to_str())
        .ok_or_else(unsupported)?;
    let name = contracts::text(name, 255, true)?;
    let bytes = read_bounded(path)?;
    let MediaFormat {
        extension,
        mime,
        dimensions,
    } = format(&bytes)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let relative = format!("{hash}.{extension}");
    let mut temp = tempfile::NamedTempFile::new_in(root).map_err(|_| storage())?;
    temp.write_all(&bytes)
        .and_then(|()| temp.as_file().sync_all())
        .map_err(|_| storage())?;
    let file = root.join(&relative);
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let created = match temp.persist_noclobber(&file) {
        Ok(_) => true,
        Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => {
            if read_bounded(&file)? != bytes {
                return Err(storage());
            }
            false
        }
        Err(_) => return Err(storage()),
    };
    let result = async {
        let now = contracts::now();
        sqlx::query("INSERT INTO asset_files(sha256,relative_path,mime_type,byte_size,width_px,height_px,created_at_ms) VALUES(?,?,?,?,?,?,?) ON CONFLICT(sha256) DO NOTHING")
            .bind(&hash).bind(&relative).bind(mime).bind(bytes.len() as i64)
            .bind(dimensions.map(|d| d.0)).bind(dimensions.map(|d| d.1)).bind(now).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO assets(id,file_hash,name,created_at_ms,updated_at_ms) VALUES(?,?,?,?,?)")
            .bind(Uuid::new_v4().to_string()).bind(hash).bind(name).bind(now).bind(now).execute(&mut *tx).await?;
        Ok::<(), sqlx::Error>(())
    }.await;
    if let Err(error) = result {
        if created {
            let _ = fs::remove_file(file);
        }
        tx.rollback().await?;
        return Err(error.into());
    }
    // Leave an immutable orphan on an ambiguous commit error; never remove a committed file.
    tx.commit().await?;
    Ok(())
}

async fn import(pool: &SqlitePool, root: &Path, paths: Vec<PathBuf>) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let error = import_one(pool, root, &path)
            .await
            .err()
            .map(|error| error.message().to_owned());
        outcomes.push(Outcome { name, error });
    }
    outcomes
}

pub fn dropped(app: AppHandle, paths: Vec<PathBuf>) {
    tauri::async_runtime::spawn(async move {
        let media = app.state::<Media>();
        let outcomes = import(&app.state::<SqlitePool>(), &media.root, paths).await;
        if let Ok(mut report) = media.dropped.lock() {
            *report = outcomes;
        };
    });
}

#[tauri::command]
pub fn drop_report(window: WebviewWindow, media: State<'_, Media>) -> Result<Vec<Outcome>> {
    contracts::gm(&window)?;
    Ok(std::mem::take(
        &mut *media.dropped.lock().map_err(|_| storage())?,
    ))
}

#[tauri::command]
pub async fn import_assets(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
) -> Result<Vec<Outcome>> {
    contracts::gm(&window)?;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter(
                "Images et audio",
                &["png", "jpg", "jpeg", "webp", "mp3", "wav", "ogg"],
            )
            .blocking_pick_files()
    })
    .await
    .map_err(|_| storage())?;
    let paths = picked
        .unwrap_or_default()
        .into_iter()
        .map(|file| file.into_path().map_err(|_| unsupported()))
        .collect::<Result<Vec<_>>>()?;
    Ok(import(&pool, &media.root, paths).await)
}

#[tauri::command]
pub async fn assets(window: WebviewWindow, pool: State<'_, SqlitePool>) -> Result<Vec<Asset>> {
    contracts::gm(&window)?;
    Ok(sqlx::query_as("SELECT assets.id,assets.name,mime_type,byte_size FROM assets JOIN asset_files ON sha256=file_hash ORDER BY assets.created_at_ms DESC,assets.id")
        .fetch_all(&*pool).await?)
}

#[tauri::command]
pub async fn preview_asset(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    id: String,
) -> Result<Response> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    Ok(Response::new(load_asset(&pool, &media, &id).await?.1))
}

pub async fn load_asset(pool: &SqlitePool, media: &Media, id: &str) -> Result<(String, Vec<u8>)> {
    let (path, mime) = asset_path(pool, media, id).await?;
    let bytes = tauri::async_runtime::spawn_blocking(move || read_bounded(&path))
        .await
        .map_err(|_| storage())??;
    Ok((mime, bytes))
}

pub async fn asset_path(pool: &SqlitePool, media: &Media, id: &str) -> Result<(PathBuf, String)> {
    let (relative, mime): (String, String) = sqlx::query_as(
        "SELECT relative_path,mime_type FROM assets JOIN asset_files ON sha256=file_hash WHERE assets.id=?",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if !safe_name(&relative) {
        return Err(unsupported());
    }
    Ok((media.root.join(relative), mime))
}

#[tauri::command]
pub async fn delete_asset(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    confirmed: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    if !confirmed {
        return Err(Error::new(
            "confirmationRequired",
            "Confirmez la suppression de la ressource.",
        ));
    }
    let result = sqlx::query("DELETE FROM assets WHERE id=?")
        .bind(id)
        .execute(&*pool)
        .await?;
    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav() -> Vec<u8> {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend(36_u32.wrapping_add(320).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(8000_u32.to_le_bytes());
        bytes.extend(16000_u32.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(16_u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(320_u32.to_le_bytes());
        bytes.extend([0; 320]);
        bytes
    }

    #[test]
    fn mixed_import_deduplicates_and_preserves_a_managed_copy() {
        tauri::async_runtime::block_on(async {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().join("media");
            fs::create_dir(&root).unwrap();
            let pool = crate::database::open(&temp.path().join("db.sqlite"))
                .await
                .unwrap();
            let mut paths = Vec::new();
            for kind in [
                image::ImageFormat::Png,
                image::ImageFormat::Jpeg,
                image::ImageFormat::WebP,
            ] {
                let path = temp
                    .path()
                    .join(format!("photo.{}", kind.extensions_str()[0]));
                let image = image::DynamicImage::new_rgb8(16, 16);
                let mut bytes = Cursor::new(Vec::new());
                image.write_to(&mut bytes, kind).unwrap();
                fs::write(&path, bytes.into_inner()).unwrap();
                paths.push(path);
            }
            let wav_path = temp.path().join("test.wav");
            fs::write(&wav_path, wav()).unwrap();
            let invalid = temp.path().join("invalid.png");
            fs::write(&invalid, b"incorrect").unwrap();
            paths.extend([invalid.clone(), wav_path.clone(), wav_path.clone()]);
            let outcomes = import(&pool, &root, paths).await;
            assert_eq!(outcomes.len(), 6);
            assert!(outcomes[3].error.is_some());
            assert_eq!(
                outcomes.iter().filter(|item| item.error.is_none()).count(),
                5
            );
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM asset_files")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count, 4);
            let relative: String = sqlx::query_scalar(
                "SELECT relative_path FROM asset_files WHERE mime_type='audio/wav'",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            fs::remove_file(wav_path).unwrap();
            assert!(safe_name(&relative));
            assert!(!safe_name("../test.wav"));
            assert_eq!(read_bounded(&root.join(&relative)).unwrap(), wav());
            fs::remove_file(root.join(relative)).unwrap();
            assert!(read_bounded(&invalid.with_extension("missing")).is_err());
            sqlx::query("CREATE TRIGGER stop_import BEFORE INSERT ON assets BEGIN SELECT RAISE(FAIL,'test rollback'); END")
                .execute(&pool).await.unwrap();
            let check = temp.path().join("distinct.wav");
            let mut content = wav();
            content[50] = 45;
            fs::write(&check, content).unwrap();
            assert!(import_one(&pool, &root, &check).await.is_err());
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM asset_files")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count, 4);
            assert_eq!(fs::read_dir(root).unwrap().count(), 3);
            pool.close().await;
        });
    }
}
