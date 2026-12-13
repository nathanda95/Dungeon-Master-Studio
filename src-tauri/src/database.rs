use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
use std::{path::Path, time::Duration};

static MIGRATIONS: Migrator = sqlx::migrate!("./migrations");

pub async fn open(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await?;
    MIGRATIONS.run(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, process::Command};
    use tauri::async_runtime::block_on;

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
