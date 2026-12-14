use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Context {
    session_id: String,
    scene_id: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    id: String,
    title: String,
    body: String,
    updated_at_ms: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    id: String,
    title: String,
    body: String,
}

fn validate(context: &Context) -> Result<()> {
    contracts::id(&context.session_id)?;
    if let Some(scene) = &context.scene_id {
        contracts::id(scene)?;
    }
    Ok(())
}

async fn list(pool: &SqlitePool, context: &Context) -> Result<Vec<Note>> {
    validate(context)?;
    Ok(sqlx::query_as("SELECT id,title,body,updated_at_ms FROM journal_notes WHERE session_id=? AND scene_id IS ? AND combat_id IS NULL ORDER BY updated_at_ms DESC,id")
        .bind(&context.session_id).bind(&context.scene_id).fetch_all(pool).await?)
}

async fn store(pool: &SqlitePool, context: &Context, draft: Draft) -> Result<()> {
    validate(context)?;
    contracts::id(&draft.id)?;
    let title = contracts::text(&draft.title, 120, true)?;
    if draft.body.len() > 262_144 || draft.body.contains('\0') {
        return Err(Error::invalid("Note trop longue ou invalide."));
    }
    let now = contracts::now();
    let changed = sqlx::query("INSERT INTO journal_notes(id,campaign_id,session_id,scene_id,title,body,created_at_ms,updated_at_ms)
        SELECT ?,s.campaign_id,s.id,?,?,?,?,? FROM sessions s WHERE s.id=?
        AND (? IS NULL OR EXISTS (SELECT 1 FROM session_scenes WHERE id=? AND session_id=s.id AND campaign_id=s.campaign_id))
        ON CONFLICT(id) DO UPDATE SET title=excluded.title,body=excluded.body,updated_at_ms=excluded.updated_at_ms
        WHERE journal_notes.session_id=excluded.session_id AND journal_notes.scene_id IS excluded.scene_id AND journal_notes.combat_id IS NULL")
        .bind(draft.id).bind(&context.scene_id).bind(title).bind(draft.body).bind(now).bind(now).bind(&context.session_id)
        .bind(&context.scene_id).bind(&context.scene_id).execute(pool).await?;
    if changed.rows_affected() != 1 {
        return Err(Error::invalid("Cette note ne correspond pas au contexte."));
    }
    Ok(())
}

#[tauri::command]
pub async fn journal_notes(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    context: Context,
) -> Result<Vec<Note>> {
    contracts::gm(&window)?;
    list(&pool, &context).await
}

#[tauri::command]
pub fn journal_new_id(window: WebviewWindow) -> Result<String> {
    contracts::gm(&window)?;
    Ok(Uuid::new_v4().to_string())
}

#[tauri::command]
pub async fn journal_save(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    context: Context,
    draft: Draft,
) -> Result<()> {
    contracts::gm(&window)?;
    store(&pool, &context, draft).await
}

async fn remove(pool: &SqlitePool, context: &Context, id: &str) -> Result<()> {
    validate(context)?;
    contracts::id(id)?;
    let changed = sqlx::query("DELETE FROM journal_notes WHERE id=? AND session_id=? AND scene_id IS ? AND combat_id IS NULL")
        .bind(id).bind(&context.session_id).bind(&context.scene_id).execute(pool).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

#[tauri::command]
pub async fn journal_delete(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    context: Context,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    remove(&pool, &context, &id).await
}

#[tauri::command]
pub fn close_gm_after_journal(window: WebviewWindow) -> Result<()> {
    contracts::gm(&window)?;
    window
        .destroy()
        .map_err(|_| Error::new("window", "Fermeture de la fenêtre MJ impossible."))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journal_keeps_context_and_body() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("journal.sqlite"))
                .await
                .unwrap();
            let session_id = Uuid::new_v4().to_string();
            let scene_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('c','C',0,0)",
            )
            .execute(&db)
            .await
            .unwrap();
            sqlx::query("INSERT INTO sessions(id,campaign_id,title,created_at_ms,updated_at_ms) VALUES(?,'c','Session',0,0)")
                .bind(&session_id).execute(&db).await.unwrap();
            sqlx::query("INSERT INTO session_scenes(id,campaign_id,session_id,name,kind,sort_order,created_at_ms,updated_at_ms) VALUES(?,'c',?,'Scène','empty',0,0,0)")
                .bind(&scene_id).bind(&session_id).execute(&db).await.unwrap();
            let session = Context {
                session_id: session_id.clone(),
                scene_id: None,
            };
            let scene = Context {
                session_id,
                scene_id: Some(scene_id),
            };
            let id = Uuid::new_v4().to_string();
            let draft = |body: &str| Draft {
                id: id.clone(),
                title: "Privé".into(),
                body: body.into(),
            };
            store(&db, &scene, draft("Première note")).await.unwrap();
            assert!(list(&db, &session).await.unwrap().is_empty());
            assert!(store(&db, &session, draft("Référence hors scène"))
                .await
                .is_err());
            store(&db, &scene, draft(" Texte privé\n")).await.unwrap();
            assert_eq!(list(&db, &scene).await.unwrap()[0].body, " Texte privé\n");
            remove(&db, &scene, &id).await.unwrap();
            assert!(list(&db, &scene).await.unwrap().is_empty());
        });
    }
}
