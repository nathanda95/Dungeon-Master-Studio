use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
use std::{path::Path, time::Duration};

static MIGRATIONS: Migrator = sqlx::migrate!("./migrations");

async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
        .busy_timeout(Duration::from_secs(5));
    SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await
}

#[cfg(test)]
pub async fn open(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let pool = connect(path).await?;
    MIGRATIONS.run(&pool).await?;
    Ok(pool)
}

pub async fn open_production(
    path: &Path,
    backups: &crate::backup::Backups,
) -> crate::contracts::Result<SqlitePool> {
    let pool = connect(path).await?;
    let existing: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='campaigns')")
            .fetch_one(&pool)
            .await?;
    if existing {
        let version: Option<i64> =
            sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations WHERE success=1")
                .fetch_one(&pool)
                .await?;
        if MIGRATIONS
            .iter()
            .any(|migration| version.is_none_or(|version| migration.version > version))
        {
            backups.save(&pool).await?;
        }
    }
    MIGRATIONS.run(&pool).await.map_err(sqlx::Error::from)?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, process::Command};
    use tauri::async_runtime::block_on;

    #[test]
    fn production_upgrade_from_v3_preserves_legacy_fiches_and_referentials() {
        block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("v3.sqlite");
            let pool = connect(&path).await.unwrap();
            let v3 = Migrator {
                migrations: std::borrow::Cow::Owned(
                    MIGRATIONS
                        .iter()
                        .filter(|m| m.version <= 3)
                        .cloned()
                        .collect(),
                ),
                ..Migrator::DEFAULT
            };
            v3.run(&pool).await.unwrap();
            sqlx::raw_sql("INSERT INTO rulesets(id,name,version) VALUES('historique','D&D 2014','5.1');
                INSERT INTO campaigns(id,name,ruleset_id,created_at_ms,updated_at_ms)
                    VALUES('a','Ancienne','historique',0,0),('b','Sans version',NULL,0,0);
                INSERT INTO characters(id,campaign_id,name,hp_current,sheet_json,created_at_ms,updated_at_ms)
                    VALUES('pj','a','Personnage',7,'{\"traits\":\"Texte original\"}',0,0);
                INSERT INTO creature_templates(id,campaign_id,name,hp_max,created_at_ms,updated_at_ms)
                    VALUES('cr','b','Créature',4,0,0);").execute(&pool).await.unwrap();
            pool.close().await;
            let backups = crate::backup::Backups::new(folder.path());
            let pool = open_production(&path, &backups).await.unwrap();
            let associations: Vec<Option<String>> =
                sqlx::query_scalar("SELECT ruleset_id FROM campaigns ORDER BY id")
                    .fetch_all(&pool)
                    .await
                    .unwrap();
            assert_eq!(associations, vec![Some("historique".into()), None]);
            let (hp,traits):(i32,String)=sqlx::query_as("SELECT hp_current,json_extract(sheet_json,'$.traits') FROM characters WHERE id='pj'")
                .fetch_one(&pool).await.unwrap();
            assert_eq!((hp, traits), (7, "Texte original".into()));
            assert_eq!(
                sqlx::query_scalar::<_, i32>("SELECT hp_max FROM creature_templates WHERE id='cr'")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
                4
            );
            assert!(sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty());
            assert_eq!(
                std::fs::read_dir(folder.path().join("backups"))
                    .unwrap()
                    .count(),
                1
            );
            pool.close().await;
            open_production(&path, &backups)
                .await
                .unwrap()
                .close()
                .await;
            assert_eq!(
                std::fs::read_dir(folder.path().join("backups"))
                    .unwrap()
                    .count(),
                1
            );
        });
    }

    #[test]
    fn migration_et_options_sur_plusieurs_connexions() {
        block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = folder.path().join("test.sqlite");
            let pool = open(&db).await.unwrap();
            let a = pool.acquire().await.unwrap();
            let b = pool.acquire().await.unwrap();
            for mut connection in [a, b] {
                let active: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
                    .fetch_one(&mut *connection)
                    .await
                    .unwrap();
                assert_eq!(active, 1);
            }
            let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(journal, "wal");
            let tables: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name != '_sqlx_migrations'")
                .fetch_one(&pool).await.unwrap();
            assert_eq!(tables, 44);
            let sqlite: String = sqlx::query_scalar("SELECT sqlite_version()")
                .fetch_one(&pool)
                .await
                .unwrap();
            println!("SQLite {sqlite}");
            pool.close().await;
            open(&db).await.unwrap().close().await;
            assert!(open(&folder.path().join("absent/test.sqlite"))
                .await
                .is_err());
        });
    }

    #[test]
    #[ignore = "processus enfant lancé par le test de reprise"]
    fn transaction_interrompue_enfant() {
        let path = PathBuf::from(std::env::var_os("DMS_TEST_CRASH_DB").unwrap());
        block_on(async {
            let pool = open(&path).await.unwrap();
            let mut tx = pool.begin().await.unwrap();
            sqlx::query("INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('lost','Non validée',0,0)")
                .execute(&mut *tx).await.unwrap();
            std::process::exit(42);
        });
    }

    #[test]
    fn rollback_apres_arret_et_restauration_wal() {
        let folder = tempfile::tempdir().unwrap();
        let db = folder.path().join("live.sqlite");
        let backup = folder.path().join("backup.sqlite");
        block_on(async {
            let pool = open(&db).await.unwrap();
            sqlx::query("INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('kept','Validée',0,0)")
                .execute(&pool).await.unwrap();
            let child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "database::tests::transaction_interrompue_enfant",
                ])
                .env("DMS_TEST_CRASH_DB", &db)
                .status()
                .unwrap();
            assert_eq!(child.code(), Some(42));
            let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM campaigns")
                .fetch_all(&pool)
                .await
                .unwrap();
            assert_eq!(ids, ["kept"]);
            sqlx::query("VACUUM INTO ?")
                .bind(backup.to_str().unwrap())
                .execute(&pool)
                .await
                .unwrap();
            let restored = open(&backup).await.unwrap();
            let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM campaigns")
                .fetch_all(&restored)
                .await
                .unwrap();
            assert_eq!(ids, ["kept"]);
            let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
                .fetch_one(&restored)
                .await
                .unwrap();
            assert_eq!(integrity, "ok");
            assert!(sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&restored)
                .await
                .unwrap()
                .is_empty());
        });
    }
}
