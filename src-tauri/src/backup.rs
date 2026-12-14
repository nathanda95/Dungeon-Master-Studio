use crate::{
    assets,
    contracts::{self, Error, Result},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

const KEEP: usize = 20;
const DATABASE: &str = "dms.sqlite";

pub struct Backups {
    root: PathBuf,
    media: PathBuf,
    busy: AtomicBool,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, sqlx::FromRow)]
struct Resource {
    relative_path: String,
    sha256: String,
    byte_size: i64,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u8,
    database_sha256: String,
    resources: Vec<Resource>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    id: String,
    path: String,
}

struct Lock<'a>(&'a AtomicBool);
impl Drop for Lock<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn storage(error: io::Error) -> Error {
    Error::new(
        "backupStorage",
        format!("Sauvegarde locale inaccessible ({error})."),
    )
}

fn write_manifest(mut writer: impl Write, manifest: &Manifest) -> Result<()> {
    let json = serde_json::to_vec_pretty(manifest).map_err(|_| invalid())?;
    writer.write_all(&json).map_err(storage)
}

fn invalid() -> Error {
    Error::invalid("L’intégrité de la sauvegarde n’a pas pu être vérifiée.")
}

fn digest(path: &Path) -> Result<(String, u64)> {
    if !fs::symlink_metadata(path).map_err(storage)?.is_file() {
        return Err(invalid());
    }
    let mut sha = Sha256::new();
    let len = io::copy(&mut File::open(path).map_err(storage)?, &mut sha).map_err(storage)?;
    Ok((format!("{:x}", sha.finalize()), len))
}

async fn inspect(database: &Path) -> Result<Vec<Resource>> {
    let opts = SqliteConnectOptions::new()
        .filename(database)
        .read_only(true)
        .foreign_keys(true);
    let pool = SqlitePool::connect_with(opts).await?;
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await?;
    let invalid_fk = sqlx::query("PRAGMA foreign_key_check")
        .fetch_optional(&pool)
        .await?
        .is_some();
    let resources = sqlx::query_as(
        "SELECT relative_path,sha256,byte_size FROM asset_files
        WHERE EXISTS(SELECT 1 FROM assets WHERE file_hash=sha256) ORDER BY relative_path",
    )
    .fetch_all(&pool)
    .await?;
    pool.close().await;
    if integrity != "ok" || invalid_fk {
        return Err(invalid());
    }
    Ok(resources)
}

fn copy_checked(from: &Path, to: &Path, resource: &Resource) -> Result<()> {
    if !assets::safe_name(&resource.relative_path) {
        return Err(invalid());
    }
    let source = from.join(&resource.relative_path);
    let destination = to.join(&resource.relative_path);
    if digest(&source)? != (resource.sha256.clone(), resource.byte_size as u64) {
        return Err(invalid());
    }
    fs::copy(source, &destination).map_err(storage)?;
    OpenOptions::new()
        .write(true)
        .open(&destination)
        .and_then(|file| file.sync_all())
        .map_err(storage)?;
    if digest(&destination)? != (resource.sha256.clone(), resource.byte_size as u64) {
        return Err(invalid());
    }
    Ok(())
}

impl Backups {
    pub fn new(data: &Path) -> Self {
        Self {
            root: data.join("backups"),
            media: data.join("media"),
            busy: AtomicBool::new(false),
        }
    }

    fn lock(&self) -> Result<Lock<'_>> {
        self.busy
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .map(|_| Lock(&self.busy))
            .map_err(|_| Error::new("backupBusy", "Une sauvegarde est déjà en cours."))
    }

    fn entries(&self) -> Result<Vec<Backup>> {
        fs::create_dir_all(&self.root).map_err(storage)?;
        let mut list = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(storage)? {
            let entry = entry.map_err(storage)?;
            let id = entry.file_name().to_string_lossy().into_owned();
            if backup_id(&id) && entry.file_type().map_err(storage)?.is_dir() {
                list.push(Backup {
                    id,
                    path: entry.path().to_string_lossy().into_owned(),
                });
            }
        }
        list.sort_by(|a, b| b.id.cmp(&a.id));
        Ok(list)
    }

    pub async fn save(&self, pool: &SqlitePool) -> Result<Backup> {
        let _lock = self.lock()?;
        fs::create_dir_all(&self.root).map_err(storage)?;
        let stage = tempfile::tempdir_in(&self.root).map_err(storage)?;
        let database = stage.path().join(DATABASE);
        sqlx::query("VACUUM INTO ?")
            .bind(database.to_string_lossy().as_ref())
            .execute(pool)
            .await?;
        let resources = inspect(&database).await?;
        let media = self.media.clone();
        let root = self.root.clone();
        let id = format!("{:016}-{}", contracts::now(), Uuid::new_v4());
        let backup = tauri::async_runtime::spawn_blocking(move || {
            let media_to = stage.path().join("media");
            fs::create_dir(&media_to).map_err(storage)?;
            for resource in &resources {
                copy_checked(&media, &media_to, resource)?;
            }
            OpenOptions::new()
                .write(true)
                .open(&database)
                .and_then(|file| file.sync_all())
                .map_err(storage)?;
            let manifest = Manifest {
                version: 1,
                database_sha256: digest(&database)?.0,
                resources,
            };
            let mut file = File::create(stage.path().join("manifest.json")).map_err(storage)?;
            write_manifest(&mut file, &manifest)?;
            file.sync_all().map_err(storage)?;
            drop(file);
            let final_path = root.join(&id);
            fs::rename(stage.path(), &final_path).map_err(storage)?;
            Ok::<Backup, Error>(Backup {
                id,
                path: final_path.to_string_lossy().into_owned(),
            })
        })
        .await
        .map_err(|_| invalid())??;
        for old in self.entries()?.into_iter().skip(KEEP) {
            fs::remove_dir_all(self.root.join(old.id)).map_err(storage)?;
        }
        Ok(backup)
    }

    async fn restore(&self, id: &str) -> Result<String> {
        let _lock = self.lock()?;
        if !backup_id(id) {
            return Err(invalid());
        }
        let source = self.root.join(id);
        if !fs::symlink_metadata(&source).map_err(storage)?.is_dir() {
            return Err(invalid());
        }
        let database = source.join(DATABASE);
        let resources = inspect(&database).await?;
        let target = self.root.parent().ok_or_else(invalid)?.join("restored");
        tauri::async_runtime::spawn_blocking(move || {
            let manifest: Manifest =
                serde_json::from_slice(&fs::read(source.join("manifest.json")).map_err(storage)?)
                    .map_err(|_| invalid())?;
            if manifest.version != 1
                || manifest.resources != resources
                || digest(&database)?.0 != manifest.database_sha256
            {
                return Err(invalid());
            }
            fs::create_dir_all(&target).map_err(storage)?;
            let stage = tempfile::tempdir_in(&target).map_err(storage)?;
            let restored_db = stage.path().join(DATABASE);
            fs::copy(database, &restored_db).map_err(storage)?;
            OpenOptions::new()
                .write(true)
                .open(&restored_db)
                .and_then(|file| file.sync_all())
                .map_err(storage)?;
            if digest(&restored_db)?.0 != manifest.database_sha256 {
                return Err(invalid());
            }
            let media_to = stage.path().join("media");
            fs::create_dir(&media_to).map_err(storage)?;
            for resource in &manifest.resources {
                copy_checked(&source.join("media"), &media_to, resource)?;
            }
            let final_path = target.join(Uuid::new_v4().to_string());
            fs::rename(stage.path(), &final_path).map_err(storage)?;
            Ok(final_path.to_string_lossy().into_owned())
        })
        .await
        .map_err(|_| invalid())?
    }
}

fn backup_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(date, uuid)| {
        date.len() == 16
            && date.bytes().all(|byte| byte.is_ascii_digit())
            && contracts::id(uuid).is_ok()
    })
}

#[tauri::command]
pub fn backup_list(window: WebviewWindow, backups: State<'_, Backups>) -> Result<Vec<Backup>> {
    contracts::gm(&window)?;
    backups.entries()
}

#[tauri::command]
pub async fn backup_create(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    backups: State<'_, Backups>,
) -> Result<Backup> {
    contracts::gm(&window)?;
    backups.save(&pool).await
}

#[tauri::command]
pub async fn backup_restore(
    window: WebviewWindow,
    backups: State<'_, Backups>,
    id: String,
) -> Result<String> {
    contracts::gm(&window)?;
    backups.restore(&id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wal_and_media_restore_to_isolated_directory_and_detect_damage() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let root = folder.path();
            let pool = crate::database::open(&root.join(DATABASE)).await.unwrap();
            let backups = Backups::new(root);
            fs::create_dir(&backups.media).unwrap();
            let bytes = b"ressource de test synthetique";
            let hash = format!("{:x}", Sha256::digest(bytes));
            let name = format!("{hash}.png");
            fs::write(backups.media.join(&name), bytes).unwrap();
            sqlx::query("INSERT INTO asset_files(sha256,relative_path,mime_type,byte_size,created_at_ms) VALUES(?,?,'image/png',?,0)")
                .bind(&hash).bind(&name).bind(bytes.len() as i64).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO assets(id,file_hash,name,created_at_ms,updated_at_ms) VALUES('image',?,'Fichier',0,0)")
                .bind(hash).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO campaigns(id,name,cover_asset_id,created_at_ms,updated_at_ms) VALUES('camp','Avant','image',0,0)")
                .execute(&pool).await.unwrap();
            let saved = backups.save(&pool).await.unwrap();
            sqlx::query("UPDATE campaigns SET name='Après'")
                .execute(&pool)
                .await
                .unwrap();
            let restored = PathBuf::from(backups.restore(&saved.id).await.unwrap());
            assert_eq!(fs::read(restored.join("media").join(&name)).unwrap(), bytes);
            let restored_pool = crate::database::open(&restored.join(DATABASE))
                .await
                .unwrap();
            let campaign: String = sqlx::query_scalar("SELECT name FROM campaigns")
                .fetch_one(&restored_pool)
                .await
                .unwrap();
            assert_eq!(campaign, "Avant");
            fs::write(
                Path::new(&saved.path).join("media").join(&name),
                b"media altere",
            )
            .unwrap();
            assert!(backups.restore(&saved.id).await.is_err());
            assert!(backups.restore("../live").await.is_err());
            fs::remove_file(backups.media.join(&name)).unwrap();
            assert!(backups.save(&pool).await.is_err());
            assert_eq!(backups.entries().unwrap().len(), 1);
        });
    }

    #[test]
    fn manifest_surfaces_simulated_disk_full() {
        struct FullDisk;
        impl Write for FullDisk {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("disque plein simulé"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let manifest = Manifest {
            version: 1,
            database_sha256: String::new(),
            resources: vec![],
        };
        let error = write_manifest(FullDisk, &manifest).unwrap_err();
        assert!(error.message().contains("disque plein simulé"));
    }
}
