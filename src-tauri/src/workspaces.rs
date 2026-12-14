use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{Manager, State, WebviewWindow};
use uuid::Uuid;

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
    id: String,
    name: String,
    description: String,
    archived: bool,
    updated_at_ms: i64,
    ruleset_name: Option<String>,
    ruleset_version: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    id: String,
    campaign_id: String,
    title: String,
    description: String,
    status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entry {
    id: Option<String>,
    name: String,
    description: String,
}

#[tauri::command]
pub async fn campaigns(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
) -> Result<Vec<Campaign>> {
    contracts::gm(&window)?;
    Ok(sqlx::query_as("SELECT c.id,c.name,c.description,c.archived,c.updated_at_ms,r.name AS ruleset_name,r.version AS ruleset_version FROM campaigns c LEFT JOIN rulesets r ON r.id=c.ruleset_id ORDER BY c.archived,c.updated_at_ms DESC,c.id")
        .fetch_all(&*pool).await?)
}

async fn store_campaign(pool: &SqlitePool, entry: Entry) -> Result<String> {
    let name = contracts::text(&entry.name, 120, true)?;
    let description = contracts::text(&entry.description, 4000, false)?;
    let now = contracts::now();
    if let Some(id) = entry.id {
        contracts::id(&id)?;
        let changed = sqlx::query(
            "UPDATE campaigns SET name=?,description=?,updated_at_ms=? WHERE id=? AND archived=0",
        )
        .bind(name)
        .bind(description)
        .bind(now)
        .bind(&id)
        .execute(pool)
        .await?;
        if changed.rows_affected() != 1 {
            return Err(sqlx::Error::RowNotFound.into());
        }
        Ok(id)
    } else {
        let id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO campaigns(id,name,description,created_at_ms,updated_at_ms,ruleset_id) VALUES(?,?,?,?,?,?)")
            .bind(&id).bind(name).bind(description).bind(now).bind(now).bind(crate::dnd2024::RULESET_ID).execute(pool).await?;
        Ok(id)
    }
}

#[tauri::command]
pub async fn save_campaign(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    entry: Entry,
) -> Result<String> {
    contracts::gm(&window)?;
    store_campaign(&pool, entry).await
}

#[tauri::command]
pub async fn select_campaign(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    confirmed: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    if window.get_webview_window("player").is_some() && !confirmed {
        return Err(Error::new(
            "confirmationRequired",
            "Confirmez le changement avec l’écran joueurs ouvert.",
        ));
    }
    let result = sqlx::query("UPDATE campaigns SET updated_at_ms=? WHERE id=? AND archived=0")
        .bind(contracts::now())
        .bind(id)
        .execute(&*pool)
        .await?;
    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    crate::projection::invalidate(window.app_handle(), None);
    Ok(())
}

#[tauri::command]
pub async fn archive_campaign(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    archived: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    let result = sqlx::query("UPDATE campaigns SET archived=?,updated_at_ms=? WHERE id=? AND NOT EXISTS (SELECT 1 FROM sessions WHERE campaign_id=? AND status='running')")
        .bind(archived).bind(contracts::now()).bind(&id).bind(&id).execute(&*pool).await?;
    if result.rows_affected() != 1 {
        return Err(Error::new(
            "conflict",
            "Campagne introuvable ou session en cours.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_campaign(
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
            "Confirmez la suppression de la campagne.",
        ));
    }
    let result = sqlx::query("DELETE FROM campaigns WHERE id=? AND archived=1")
        .bind(id)
        .execute(&*pool)
        .await?;
    if result.rows_affected() != 1 {
        return Err(Error::new(
            "conflict",
            "Archivez la campagne avant suppression.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn sessions(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign_id: String,
) -> Result<Vec<Session>> {
    contracts::gm(&window)?;
    contracts::id(&campaign_id)?;
    Ok(sqlx::query_as("SELECT id,campaign_id,title,description,status FROM sessions WHERE campaign_id=? ORDER BY updated_at_ms DESC,id")
        .bind(campaign_id).fetch_all(&*pool).await?)
}

#[tauri::command]
pub async fn save_session(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign_id: String,
    entry: Entry,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&campaign_id)?;
    let title = contracts::text(&entry.name, 120, true)?;
    let description = contracts::text(&entry.description, 4000, false)?;
    let now = contracts::now();
    let id = entry
        .id
        .clone()
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    contracts::id(&id)?;
    let result = if entry.id.is_some() {
        sqlx::query("UPDATE sessions SET title=?,description=?,updated_at_ms=? WHERE id=? AND campaign_id=? AND status IN ('draft','ready','suspended') AND EXISTS (SELECT 1 FROM campaigns WHERE id=? AND archived=0)")
            .bind(title).bind(description).bind(now).bind(&id).bind(&campaign_id).bind(&campaign_id).execute(&*pool).await?
    } else {
        sqlx::query("INSERT INTO sessions(id,campaign_id,title,description,created_at_ms,updated_at_ms) SELECT ?,id,?,?,?,? FROM campaigns WHERE id=? AND archived=0")
            .bind(&id).bind(title).bind(description).bind(now).bind(now).bind(&campaign_id).execute(&*pool).await?
    };
    if result.rows_affected() != 1 {
        return Err(Error::new(
            "conflict",
            "La session ne peut pas être modifiée dans cette campagne.",
        ));
    }
    Ok(id)
}

fn transition(from: &str, to: &str, confirmed: bool) -> Result<()> {
    match (from, to) {
        ("draft", "ready")
        | ("ready" | "suspended", "running")
        | ("running", "suspended" | "finished")
        | ("suspended", "finished")
        | ("finished", "archived") => Ok(()),
        ("finished", "running") if confirmed => Ok(()),
        ("finished", "running") => Err(Error::new(
            "confirmationRequired",
            "Confirmez la réouverture de la session.",
        )),
        _ => Err(Error::invalid("Transition de session invalide.")),
    }
}

async fn change_session(
    pool: &SqlitePool,
    campaign: &str,
    id: &str,
    status: &str,
    confirmed: bool,
) -> Result<()> {
    contracts::id(campaign)?;
    contracts::id(id)?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let previous: String = sqlx::query_scalar("SELECT sessions.status FROM sessions JOIN campaigns ON campaigns.id=sessions.campaign_id WHERE sessions.id=? AND campaign_id=? AND campaigns.archived=0")
        .bind(id).bind(campaign).fetch_one(&mut *tx).await?;
    transition(&previous, status, confirmed)?;
    let now = contracts::now();
    sqlx::query("UPDATE sessions SET status=?,updated_at_ms=? WHERE id=? AND campaign_id=?")
        .bind(status)
        .bind(now)
        .bind(id)
        .bind(campaign)
        .execute(&mut *tx)
        .await?;
    if status == "running" {
        sqlx::query("INSERT INTO session_state(campaign_id,session_id,updated_at_ms) VALUES(?,?,?) ON CONFLICT(session_id) DO NOTHING")
            .bind(campaign).bind(id).bind(now).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn set_session_status(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign_id: String,
    id: String,
    status: String,
    confirmed: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    change_session(&pool, &campaign_id, &id, &status, confirmed).await?;
    if status == "running" {
        crate::projection::invalidate(window.app_handle(), None);
    } else {
        crate::projection::invalidate(window.app_handle(), Some(&id));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campaign_creation_defaults_to_dnd2024_and_edition_survives_rename() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("campaign.sqlite"))
                .await
                .unwrap();
            let id = store_campaign(
                &db,
                Entry {
                    id: None,
                    name: "Premier nom".into(),
                    description: String::new(),
                },
            )
            .await
            .unwrap();
            store_campaign(
                &db,
                Entry {
                    id: Some(id.clone()),
                    name: "Deuxième nom".into(),
                    description: String::new(),
                },
            )
            .await
            .unwrap();
            let version:String=sqlx::query_scalar("SELECT r.version FROM campaigns c JOIN rulesets r ON c.ruleset_id=r.id WHERE c.id=?")
                .bind(id).fetch_one(&db).await.unwrap();
            assert_eq!(version, "5.2.1");
        });
    }

    #[test]
    fn lifecycle_and_campaign_context_are_transactional() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let pool = crate::database::open(&dir.path().join("test.sqlite"))
                .await
                .unwrap();
            let mut ids = Vec::new();
            for name in ["Alpha", "Beta"] {
                let campaign = store_campaign(
                    &pool,
                    Entry {
                        id: None,
                        name: name.into(),
                        description: String::new(),
                    },
                )
                .await
                .unwrap();
                let session = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO sessions(id,campaign_id,title,status,created_at_ms,updated_at_ms) VALUES(?,?,'Test','ready',0,0)")
                    .bind(&session).bind(&campaign).execute(&pool).await.unwrap();
                ids.push((campaign, session));
            }
            let (a, first) = &ids[0];
            let (b, second) = &ids[1];
            assert!(change_session(&pool, b, first, "running", false)
                .await
                .is_err());
            change_session(&pool, a, first, "running", false)
                .await
                .unwrap();
            assert!(change_session(&pool, b, second, "running", false)
                .await
                .is_err());
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM session_state")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count, 1);
            change_session(&pool, a, first, "finished", false)
                .await
                .unwrap();
            assert!(change_session(&pool, a, first, "running", false)
                .await
                .is_err());
            change_session(&pool, a, first, "running", true)
                .await
                .unwrap();
            assert!(transition("running", "ready", false).is_err());
            pool.close().await;
        });
    }
}
