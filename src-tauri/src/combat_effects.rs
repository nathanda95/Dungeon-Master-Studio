use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection};
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Effect {
    id: String,
    name: String,
    source: Option<String>,
    notes: String,
    is_public: bool,
    remaining_rounds: Option<i32>,
    expired: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    pub id: Option<String>,
    pub concentration: bool,
    pub name: String,
    pub source: String,
    pub notes: String,
    pub remaining_rounds: Option<i32>,
    pub public: bool,
}

pub async fn list(
    db: &mut SqliteConnection,
    participant: &str,
    round: i32,
) -> Result<(Vec<Effect>, Option<Effect>)> {
    let conditions = sqlx::query_as("SELECT id,name,source,notes,is_public,
        CASE WHEN expires_on_round IS NULL THEN remaining_rounds ELSE max(0,expires_on_round-?) END AS remaining_rounds,
        coalesce(expires_on_round<=?,0) AS expired FROM combat_conditions WHERE participant_id=? ORDER BY created_at_ms,id")
        .bind(round).bind(round).bind(participant).fetch_all(&mut *db).await?;
    let concentration = sqlx::query_as("SELECT id,spell_name AS name,source,'' AS notes,is_public,
        CASE WHEN expires_on_round IS NULL THEN remaining_rounds ELSE max(0,expires_on_round-?) END AS remaining_rounds,
        coalesce(expires_on_round<=?,0) AS expired FROM combat_concentrations WHERE participant_id=?")
        .bind(round).bind(round).bind(participant).fetch_optional(db).await?;
    Ok((conditions, concentration))
}

pub async fn store(
    db: &mut SqliteConnection,
    participant: &str,
    round: i32,
    draft: Draft,
) -> Result<()> {
    let name = contracts::text(&draft.name, 120, true)?;
    let source = contracts::text(&draft.source, 120, false)?;
    let notes = contracts::text(&draft.notes, 2000, false)?;
    let deadline = draft
        .remaining_rounds
        .map(|count| {
            if count < 0 {
                None
            } else {
                round.checked_add(count)
            }
            .ok_or_else(|| Error::invalid("Durée hors limites."))
        })
        .transpose()?;
    let now = contracts::now();
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    let affected = if draft.concentration {
        let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
        sqlx::query("INSERT INTO combat_concentrations(id,campaign_id,session_id,participant_id,spell_name,source,
            is_public,remaining_rounds,expires_on_round,created_at_ms,updated_at_ms)
            SELECT ?,campaign_id,session_id,id,?,?,?,?,?,?,? FROM combat_participants WHERE id=?
            ON CONFLICT(participant_id) DO UPDATE SET spell_name=excluded.spell_name,source=excluded.source,
            is_public=excluded.is_public,remaining_rounds=excluded.remaining_rounds,expires_on_round=excluded.expires_on_round,updated_at_ms=excluded.updated_at_ms")
            .bind(id).bind(name).bind(source).bind(draft.public).bind(draft.remaining_rounds).bind(deadline)
            .bind(now).bind(now).bind(participant).execute(db).await?
    } else if let Some(id) = draft.id {
        sqlx::query(
            "UPDATE combat_conditions SET name=?,source=?,notes=?,is_public=?,remaining_rounds=?,
            expires_on_round=?,updated_at_ms=? WHERE id=? AND participant_id=?",
        )
        .bind(name)
        .bind(source)
        .bind(notes)
        .bind(draft.public)
        .bind(draft.remaining_rounds)
        .bind(deadline)
        .bind(now)
        .bind(id)
        .bind(participant)
        .execute(db)
        .await?
    } else {
        sqlx::query("INSERT INTO combat_conditions(id,campaign_id,session_id,participant_id,name,source,notes,
            is_public,remaining_rounds,expires_on_round,created_at_ms,updated_at_ms)
            SELECT ?,campaign_id,session_id,id,?,?,?,?,?,?,?,? FROM combat_participants WHERE id=?")
            .bind(Uuid::new_v4().to_string()).bind(name).bind(source).bind(notes).bind(draft.public)
            .bind(draft.remaining_rounds).bind(deadline).bind(now).bind(now).bind(participant).execute(db).await?
    };
    if affected.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

pub async fn remove(
    db: &mut SqliteConnection,
    participant: &str,
    id: &str,
    concentration: bool,
) -> Result<()> {
    contracts::id(id)?;
    let table = if concentration {
        "combat_concentrations"
    } else {
        "combat_conditions"
    };
    let changed = sqlx::query(&format!(
        "DELETE FROM {table} WHERE id=? AND participant_id=?"
    ))
    .bind(id)
    .bind(participant)
    .execute(db)
    .await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}
