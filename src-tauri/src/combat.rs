use crate::contracts::{self, Error, Result};
use crate::{combat_effects, projection};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use tauri::{AppHandle, State, WebviewWindow};
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fight {
    id: String,
    name: String,
    status: String,
    round_number: i32,
    active_participant_id: Option<String>,
    campaign_id: String,
    private_notes: String,
    audio_preset_id: Option<String>,
    #[sqlx(skip)]
    participants: Vec<Participant>,
    #[sqlx(skip)]
    concentration_reminder: Option<String>,
}

#[derive(Debug, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Participant {
    id: String,
    name: String,
    initiative: Option<i32>,
    armor_class: Option<i32>,
    speed_m: Option<f64>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    health: Health,
    can_undo_health: bool,
    character_id: Option<String>,
    is_public: bool,
    #[serde(skip)]
    sheet_snapshot_json: String,
    #[sqlx(skip)]
    #[serde(rename = "sheetSnapshotJson")]
    snapshot_view: serde_json::Value,
    #[serde(skip)]
    legacy_srd_source: Option<String>,
    #[sqlx(skip)]
    conditions: Vec<combat_effects::Effect>,
    #[sqlx(skip)]
    concentration: Option<combat_effects::Effect>,
}

fn serialize_snapshot<S: serde::Serializer>(
    value: &str,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    let snapshot: serde_json::Value =
        serde_json::from_str(value).map_err(serde::ser::Error::custom)?;
    snapshot.serialize(serializer)
}

#[derive(Debug, Default, PartialEq, Eq, FromRow, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Health {
    hp_current: Option<i32>,
    hp_max: Option<i32>,
    hp_temp: i32,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    Add {
        name: String,
        initiative: Option<i32>,
    },
    Initiative {
        participant: String,
        value: Option<i32>,
    },
    Reorder {
        ids: Vec<String>,
    },
    Sort,
    Remove {
        participant: String,
    },
    Start,
    Suspend,
    Finish,
    Next,
    Previous,
    Round {
        value: i32,
    },
    Choose {
        participant: String,
    },
    Health {
        participant: String,
        value: Health,
    },
    Adjust {
        participant: String,
        delta: i32,
    },
    UndoHealth {
        participant: String,
    },
    Visibility {
        participant: String,
        public: bool,
    },
    Effect {
        participant: String,
        draft: combat_effects::Draft,
    },
    Resource {
        participant: String,
        name: String,
        remaining: u16,
    },
    SpellSlot {
        participant: String,
        pact: bool,
        level: u8,
        used: u8,
    },
    RemoveEffect {
        participant: String,
        id: String,
        concentration: bool,
    },
}

const FIGHTS: &str =
    "SELECT c.id,c.name,c.status,c.round_number,c.active_participant_id,c.campaign_id,c.private_notes,e.audio_preset_id FROM combats c
    LEFT JOIN encounter_templates e ON e.id=c.encounter_id AND e.campaign_id=c.campaign_id
    JOIN sessions s ON s.id=c.session_id AND s.campaign_id=c.campaign_id WHERE s.status='running'";

async fn participants(db: &mut SqliteConnection, id: &str, round: i32) -> Result<Vec<Participant>> {
    let mut list: Vec<Participant> = sqlx::query_as("SELECT p.id,p.name,p.initiative,p.armor_class,p.speed_m,p.hp_current,p.hp_max,p.hp_temp,p.character_id,p.is_public,p.sheet_snapshot_json,
        (SELECT r.payload_json FROM creature_templates t JOIN rule_entries r ON r.id=t.source_entry_id
         WHERE t.id=p.creature_id AND t.campaign_id=p.campaign_id
         AND r.kind='creature' AND r.source_reference LIKE 'SRD-FR-521:p.%'
         AND json_type(p.sheet_snapshot_json,'$.srdSource') IS NULL) AS legacy_srd_source,
        EXISTS(SELECT 1 FROM combat_history h WHERE h.participant_id=p.id AND h.combat_id=p.combat_id
         AND h.kind='health' AND NOT EXISTS(SELECT 1 FROM combat_history u WHERE u.combat_id=h.combat_id
         AND u.kind='healthUndo' AND json_extract(u.payload_json,'$.entry')=h.id)) AS can_undo_health
        FROM combat_participants p WHERE p.combat_id=? ORDER BY p.sort_order")
        .bind(id).fetch_all(&mut *db).await?;
    for person in &mut list {
        let mut snapshot: serde_json::Value = serde_json::from_str(&person.sheet_snapshot_json)
            .map_err(|_| Error::invalid("Fiche illisible."))?;
        if let Some(source) = person
            .legacy_srd_source
            .take()
            .and_then(|payload| crate::sheets::SrdSource::from_payload(&payload))
        {
            if let Some(notes) = snapshot["privateNotes"]
                .as_str()
                .and_then(|notes| source.separate_legacy_notes(notes))
            {
                snapshot["privateNotes"] = notes.into();
                snapshot["srdSource"] = serde_json::to_value(source)
                    .map_err(|_| Error::invalid("Source SRD illisible."))?;
            }
        }
        person.snapshot_view = snapshot;
        (person.conditions, person.concentration) =
            combat_effects::list(db, &person.id, round).await?;
    }
    Ok(list)
}

#[tauri::command]
pub async fn combat_list(window: WebviewWindow, pool: State<'_, SqlitePool>) -> Result<Vec<Fight>> {
    contracts::gm(&window)?;
    let mut tx = pool.begin().await?;
    let mut fights: Vec<Fight> =
        sqlx::query_as(&format!("{FIGHTS} ORDER BY c.created_at_ms DESC,c.id"))
            .fetch_all(&mut *tx)
            .await?;
    for fight in &mut fights {
        fight.participants = participants(&mut tx, &fight.id, fight.round_number).await?;
    }
    tx.commit().await?;
    Ok(fights)
}

async fn create(pool: &SqlitePool, name: &str) -> Result<String> {
    let name = contracts::text(name, 120, true)?;
    let id = Uuid::new_v4().to_string();
    let now = contracts::now();
    let rows = sqlx::query(
        "INSERT INTO combats(id,campaign_id,session_id,name,created_at_ms,updated_at_ms)
        SELECT ?,campaign_id,id,?,?,? FROM sessions WHERE status='running'",
    )
    .bind(&id)
    .bind(name)
    .bind(now)
    .bind(now)
    .execute(pool)
    .await?;
    if rows.rows_affected() != 1 {
        return Err(Error::invalid(
            "Démarre une session avant de créer un combat.",
        ));
    }
    Ok(id)
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthEvent {
    id: String,
    participant: Option<String>,
    created_at_ms: i64,
    #[serde(serialize_with = "serialize_snapshot")]
    payload_json: String,
}

#[tauri::command]
pub async fn combat_health_history(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
) -> Result<Vec<HealthEvent>> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    Ok(sqlx::query_as(
        "SELECT h.id,p.name AS participant,h.created_at_ms,h.payload_json FROM combat_history h
        JOIN sessions s ON s.id=h.session_id AND s.campaign_id=h.campaign_id
        LEFT JOIN combat_participants p ON p.id=h.participant_id AND p.combat_id=h.combat_id
        WHERE h.combat_id=? AND s.status='running' AND h.kind IN ('health','healthUndo')
        ORDER BY h.rowid DESC LIMIT 50",
    )
    .bind(id)
    .fetch_all(&*pool)
    .await?)
}

#[tauri::command]
pub async fn combat_create(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    name: String,
) -> Result<String> {
    contracts::gm(&window)?;
    create(&pool, &name).await
}

fn position(fight: &Fight, id: &str) -> Result<usize> {
    contracts::id(id)?;
    fight
        .participants
        .iter()
        .position(|p| p.id == id)
        .ok_or_else(|| Error::invalid("Ce participant ne fait pas partie du combat."))
}

async fn reorder(db: &mut SqliteConnection, fight: &Fight, ids: &[String]) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    if ids.len() != fight.participants.len()
        || ids
            .iter()
            .any(|id| !seen.insert(id) || position(fight, id).is_err())
    {
        return Err(Error::invalid(
            "L’ordre doit contenir chaque participant une fois.",
        ));
    }
    let offset: i64 = sqlx::query_scalar(
        "SELECT coalesce(max(sort_order),0)+1 FROM combat_participants WHERE combat_id=?",
    )
    .bind(&fight.id)
    .fetch_one(&mut *db)
    .await?;
    sqlx::query("UPDATE combat_participants SET sort_order=sort_order+? WHERE combat_id=?")
        .bind(offset)
        .bind(&fight.id)
        .execute(&mut *db)
        .await?;
    for (index, id) in ids.iter().enumerate() {
        sqlx::query("UPDATE combat_participants SET sort_order=? WHERE combat_id=? AND id=?")
            .bind(index as i64)
            .bind(&fight.id)
            .bind(id)
            .execute(&mut *db)
            .await?;
    }
    Ok(())
}

async fn update_health(
    db: &mut SqliteConnection,
    fight: &Fight,
    participant: &str,
    replace: impl FnOnce(&Health) -> Result<Health>,
    undo: bool,
) -> Result<()> {
    let old = &fight.participants[position(fight, participant)?].health;
    let (kind, payload, value) = if undo {
        let (entry, payload): (String, String) = sqlx::query_as(
            "SELECT h.id,h.payload_json FROM combat_history h
            WHERE h.combat_id=? AND h.participant_id=? AND h.kind='health'
              AND NOT EXISTS(SELECT 1 FROM combat_history u WHERE u.combat_id=h.combat_id
              AND u.kind='healthUndo' AND json_extract(u.payload_json,'$.entry')=h.id)
            ORDER BY h.rowid DESC LIMIT 1",
        )
        .bind(&fight.id)
        .bind(participant)
        .fetch_one(&mut *db)
        .await?;
        let payload: serde_json::Value = serde_json::from_str(&payload)
            .map_err(|_| Error::invalid("Historique de sant? illisible."))?;
        let value = serde_json::from_value(payload["before"].clone())
            .map_err(|_| Error::invalid("Historique de sant? illisible."))?;
        ("healthUndo", serde_json::json!({ "entry": entry }), value)
    } else {
        let value = replace(old)?;
        if *old == value {
            return Ok(());
        }
        (
            "health",
            serde_json::json!({ "before": old, "after": value }),
            value,
        )
    };
    if value.hp_max.is_some_and(|max| max < 0) || value.hp_temp < 0 {
        return Err(Error::invalid(
            "Les PV maximum et temporaires doivent être positifs ou nuls.",
        ));
    }
    let now = contracts::now();
    sqlx::query("UPDATE combat_participants SET hp_current=?,hp_max=?,hp_temp=?,updated_at_ms=? WHERE id=? AND combat_id=?")
        .bind(value.hp_current).bind(value.hp_max).bind(value.hp_temp).bind(now).bind(participant).bind(&fight.id)
        .execute(&mut *db).await?;
    sqlx::query("UPDATE characters SET hp_current=?,hp_max=?,sheet_json=json_set(
        CASE WHEN json_type(sheet_json,'$.dnd2024V1.vitality')='object' THEN sheet_json
             ELSE json_set(sheet_json,'$.dnd2024V1.vitality',json('{}')) END, '$.dnd2024V1.vitality.tempHp',?),
        updated_at_ms=? WHERE id=(SELECT character_id FROM combat_participants WHERE id=? AND combat_id=?)
        AND campaign_id=? AND EXISTS(SELECT 1 FROM campaigns c WHERE c.id=characters.campaign_id AND c.ruleset_id=?)")
        .bind(value.hp_current).bind(value.hp_max).bind(value.hp_temp).bind(now).bind(participant)
        .bind(&fight.id).bind(&fight.campaign_id).bind(crate::dnd2024::RULESET_ID).execute(&mut *db).await?;
    sqlx::query("INSERT INTO combat_history(id,campaign_id,session_id,combat_id,participant_id,kind,payload_json,created_at_ms)
        SELECT ?,campaign_id,session_id,id,?,?,?,? FROM combats WHERE id=?")
        .bind(Uuid::new_v4().to_string()).bind(participant).bind(kind).bind(payload.to_string()).bind(now).bind(&fight.id)
        .execute(db).await?;
    Ok(())
}

async fn edit_dnd_profile(
    db: &mut SqliteConnection,
    fight: &Fight,
    participant: &str,
    edit: impl FnOnce(&mut crate::dnd2024::Profile) -> Result<()>,
) -> Result<()> {
    let item = &fight.participants[position(fight, participant)?];
    let mut snapshot: serde_json::Value = serde_json::from_str(&item.sheet_snapshot_json)
        .map_err(|_| Error::invalid("Instantané de fiche illisible."))?;
    let payload = snapshot["dnd2024"]["profile"].take();
    let mut profile: crate::dnd2024::Profile = serde_json::from_value(payload)
        .map_err(|_| Error::invalid("Ce combattant ne possède pas de profil D&D 2024."))?;
    edit(&mut profile)?;
    snapshot["dnd2024"]["profile"] =
        serde_json::to_value(profile).map_err(|_| Error::invalid("Profil de combat illisible."))?;
    sqlx::query("UPDATE combat_participants SET sheet_snapshot_json=?,updated_at_ms=? WHERE id=? AND combat_id=?")
        .bind(snapshot.to_string()).bind(contracts::now()).bind(participant).bind(&fight.id).execute(db).await?;
    Ok(())
}

async fn apply(pool: &SqlitePool, id: &str, action: Action) -> Result<Fight> {
    contracts::id(id)?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut fight: Fight = sqlx::query_as(&format!("{FIGHTS} AND c.id=?"))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    fight.participants = participants(&mut tx, id, fight.round_number).await?;
    if fight.status == "finished" {
        return Err(Error::invalid("Ce combat est termin?."));
    }

    match action {
        Action::Add { name, initiative } => {
            let name = contracts::text(&name, 120, true)?;
            let now = contracts::now();
            sqlx::query("INSERT INTO combat_participants(id,campaign_id,session_id,combat_id,name,initiative,sort_order,created_at_ms,updated_at_ms)
                SELECT ?,campaign_id,session_id,id,?,?,(SELECT coalesce(max(sort_order)+1,0) FROM combat_participants WHERE combat_id=?),?,? FROM combats WHERE id=?")
                .bind(Uuid::new_v4().to_string()).bind(name).bind(initiative).bind(id).bind(now).bind(now).bind(id)
                .execute(&mut *tx).await?;
        }
        Action::Initiative { participant, value } => {
            position(&fight, &participant)?;
            sqlx::query("UPDATE combat_participants SET initiative=?,updated_at_ms=? WHERE id=?")
                .bind(value)
                .bind(contracts::now())
                .bind(participant)
                .execute(&mut *tx)
                .await?;
        }
        Action::Reorder { ids } => reorder(&mut tx, &fight, &ids).await?,
        Action::Sort => {
            let mut ordered: Vec<_> = fight.participants.iter().collect();
            ordered.sort_by_key(|p| std::cmp::Reverse(p.initiative));
            let ids: Vec<_> = ordered.iter().map(|p| p.id.clone()).collect();
            reorder(&mut tx, &fight, &ids).await?;
        }
        Action::Remove { participant } => {
            let index = position(&fight, &participant)?;
            if fight.active_participant_id.as_deref() == Some(&participant) {
                let successor = fight
                    .participants
                    .get(index + 1)
                    .or_else(|| fight.participants.first().filter(|p| p.id != participant));
                fight.active_participant_id = successor.map(|p| p.id.clone());
                if successor.is_none() && fight.status == "running" {
                    fight.status = "suspended".into();
                }
            }
            // La FK de l’actif utilise RESTRICT, y compris dans une transaction différée.
            sqlx::query("UPDATE combats SET status=?,active_participant_id=? WHERE id=?")
                .bind(&fight.status)
                .bind(&fight.active_participant_id)
                .bind(id)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM combat_participants WHERE id=?")
                .bind(participant)
                .execute(&mut *tx)
                .await?;
        }
        Action::Start => {
            let first = fight
                .participants
                .first()
                .ok_or_else(|| Error::invalid("Ajoute au moins un participant."))?;
            fight
                .active_participant_id
                .get_or_insert_with(|| first.id.clone());
            fight.status = "running".into();
        }
        Action::Suspend => fight.status = "suspended".into(),
        Action::Finish => fight.status = "finished".into(),
        Action::Choose { participant } => {
            position(&fight, &participant)?;
            fight.active_participant_id = Some(participant);
        }
        Action::Round { value } => {
            if value < 0 {
                return Err(Error::invalid(
                    "Le numéro de round doit être positif ou nul.",
                ));
            }
            fight.round_number = value;
        }
        Action::Next | Action::Previous => {
            let active = fight
                .active_participant_id
                .as_deref()
                .filter(|_| fight.status == "running")
                .ok_or_else(|| Error::invalid("Démarre le combat pour avancer dans les tours."))?;
            let index = position(&fight, active)?;
            let count = fight.participants.len();
            let next = match action {
                Action::Next if index + 1 == count => {
                    fight.round_number = fight
                        .round_number
                        .checked_add(1)
                        .ok_or_else(|| Error::invalid("Numéro de round hors limites."))?;
                    0
                }
                Action::Next => index + 1,
                _ if index > 0 => index - 1,
                _ if fight.round_number > 0 => {
                    fight.round_number -= 1;
                    count - 1
                }
                _ => 0,
            };
            fight.active_participant_id = Some(fight.participants[next].id.clone());
        }
        Action::Health { participant, value } => {
            let person = &fight.participants[position(&fight, &participant)?];
            if person.concentration.is_some()
                && person
                    .health
                    .hp_current
                    .zip(value.hp_current)
                    .is_some_and(|(old, new)| new < old)
            {
                fight.concentration_reminder = Some(person.name.clone());
            }
            update_health(&mut tx, &fight, &participant, |_| Ok(value), false).await?;
        }
        Action::Adjust { participant, delta } => {
            let person = &fight.participants[position(&fight, &participant)?];
            if delta < 0 && person.concentration.is_some() {
                fight.concentration_reminder = Some(person.name.clone());
            }
            update_health(
                &mut tx,
                &fight,
                &participant,
                |old| {
                    let hp = old
                        .hp_current
                        .ok_or_else(|| Error::invalid("Renseigne d’abord les PV actuels."))?;
                    let hp = hp
                        .checked_add(delta)
                        .ok_or_else(|| Error::invalid("PV hors limites."))?;
                    Ok(Health {
                        hp_current: Some(hp),
                        ..*old
                    })
                },
                false,
            )
            .await?;
        }
        Action::UndoHealth { participant } => {
            update_health(&mut tx, &fight, &participant, |_| unreachable!(), true).await?
        }
        Action::Visibility {
            participant,
            public,
        } => {
            position(&fight, &participant)?;
            sqlx::query("UPDATE combat_participants SET is_public=?,updated_at_ms=? WHERE id=?")
                .bind(public)
                .bind(contracts::now())
                .bind(participant)
                .execute(&mut *tx)
                .await?;
        }
        Action::Effect { participant, draft } => {
            position(&fight, &participant)?;
            combat_effects::store(&mut tx, &participant, fight.round_number, draft).await?;
        }
        Action::Resource {
            participant,
            name,
            remaining,
        } => {
            edit_dnd_profile(&mut tx, &fight, &participant, |profile| {
                profile.set_resource(contracts::text(&name, 120, true)?, remaining)
            })
            .await?;
        }
        Action::SpellSlot {
            participant,
            pact,
            level,
            used,
        } => {
            edit_dnd_profile(&mut tx, &fight, &participant, |profile| {
                profile.set_slot_used(pact, level, used)
            })
            .await?;
        }
        Action::RemoveEffect {
            participant,
            id,
            concentration,
        } => {
            position(&fight, &participant)?;
            combat_effects::remove(&mut tx, &participant, &id, concentration).await?;
        }
    }

    sqlx::query("UPDATE combats SET status=?,round_number=?,active_participant_id=?,updated_at_ms=? WHERE id=?")
        .bind(&fight.status).bind(fight.round_number).bind(&fight.active_participant_id)
        .bind(contracts::now()).bind(id).execute(&mut *tx).await?;
    fight.participants = participants(&mut tx, id, fight.round_number).await?;
    tx.commit().await?;
    Ok(fight)
}

#[tauri::command]
pub async fn combat_action(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    id: String,
    action: Action,
) -> Result<Fight> {
    contracts::gm(&window)?;
    let fight = apply(&pool, &id, action).await?;
    projection::refresh_combat(&app, &pool, &id).await;
    Ok(fight)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_combat_separates_verified_srd_text_without_updating_snapshot() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let pool = crate::database::open(&folder.path().join("combat-srd.sqlite"))
                .await
                .unwrap();
            crate::compendium::seed(&pool).await.unwrap();
            let (campaign, _) = crate::test_support::workspace(&pool).await;
            let source: (String, i64, String) = sqlx::query_as(
                "SELECT id,json_extract(payload_json,'$.page'),json_extract(payload_json,'$.text')
                 FROM rule_entries WHERE name='Chef gobelin' AND kind='creature'",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            let template = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO creature_templates(id,campaign_id,name,source_entry_id,created_at_ms,updated_at_ms)
                 VALUES(?,?,'Chef gobelin (variante)',?,0,0)",
            )
            .bind(&template)
            .bind(campaign)
            .bind(source.0)
            .execute(&pool)
            .await
            .unwrap();
            let fight = create(&pool, "Patrouille").await.unwrap();
            let mut connection = pool.acquire().await.unwrap();
            let actor = crate::sheets::add_to_combat(
                &mut connection,
                &fight,
                crate::sheets::Kind::Creature,
                &template,
                None,
            )
            .await
            .unwrap();
            let personal = "Plan A\\nPlan B";
            let legacy = serde_json::json!({
                "name": "Chef gobelin (variante)",
                "privateNotes": format!("Variante SRD 5.2.1 FR · p. {}\\n{}\n{personal}", source.1, source.2),
            })
            .to_string();
            sqlx::query("UPDATE combat_participants SET sheet_snapshot_json=? WHERE id=?")
                .bind(&legacy)
                .bind(&actor)
                .execute(&mut *connection)
                .await
                .unwrap();
            let rows = participants(&mut connection, &fight, 0).await.unwrap();
            let view = serde_json::to_value(&rows[0]).unwrap();
            assert_eq!(view["sheetSnapshotJson"]["privateNotes"], personal);
            assert_eq!(view["sheetSnapshotJson"]["srdSource"]["page"], source.1);
            let stored: String = sqlx::query_scalar(
                "SELECT sheet_snapshot_json FROM combat_participants WHERE id=?",
            )
            .bind(actor)
            .fetch_one(&mut *connection)
            .await
            .unwrap();
            assert_eq!(stored, legacy);
        });
    }

    #[test]
    fn manual_order_rounds_and_targeted_health_survive_reopening() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("combat.sqlite");
            let pool = crate::database::open(&path).await.unwrap();
            assert!(create(&pool, "Patrouille").await.is_err());
            sqlx::query(
                "INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('c','C',0,0)",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query("INSERT INTO sessions(id,campaign_id,title,status,created_at_ms,updated_at_ms) VALUES('s','c','S','running',0,0)")
                .execute(&pool).await.unwrap();
            let id = create(&pool, "Patrouille").await.unwrap();
            assert!(create(&pool, "Concurrent").await.is_err());
            assert!(apply(&pool, &id, Action::Start).await.is_err());
            for (name, initiative) in [("A", Some(-2)), ("B", Some(0)), ("C", Some(0)), ("D", None)]
            {
                apply(
                    &pool,
                    &id,
                    Action::Add {
                        name: name.into(),
                        initiative,
                    },
                )
                .await
                .unwrap();
            }
            let started = apply(&pool, &id, Action::Start).await.unwrap();
            let a = started.participants[0].id.clone();
            let sorted = apply(&pool, &id, Action::Sort).await.unwrap();
            assert_eq!(sorted.active_participant_id.as_deref(), Some(a.as_str()));
            assert_eq!(
                sorted
                    .participants
                    .iter()
                    .map(|p| p.name.as_str())
                    .collect::<Vec<_>>(),
                ["B", "C", "A", "D"]
            );
            let b = sorted.participants[0].id.clone();
            let d = sorted.participants[3].id.clone();
            let c = sorted.participants[1].id.clone();
            assert!(apply(
                &pool,
                &id,
                Action::Reorder {
                    ids: vec![a.clone(); 4]
                }
            )
            .await
            .is_err());
            apply(
                &pool,
                &id,
                Action::Reorder {
                    ids: vec![d.clone(), b.clone(), c, a.clone()],
                },
            )
            .await
            .unwrap();
            let next = apply(&pool, &id, Action::Next).await.unwrap();
            assert_eq!(next.round_number, 2);
            assert_eq!(next.active_participant_id.as_ref(), Some(&d));
            for (participant, hp) in [(&d, i32::MAX), (&b, 0)] {
                apply(
                    &pool,
                    &id,
                    Action::Health {
                        participant: participant.clone(),
                        value: Health {
                            hp_current: Some(hp),
                            hp_max: Some(5),
                            hp_temp: 2,
                        },
                    },
                )
                .await
                .unwrap();
            }
            assert!(apply(
                &pool,
                &id,
                Action::Adjust {
                    participant: d.clone(),
                    delta: 1
                }
            )
            .await
            .is_err());
            assert!(apply(
                &pool,
                &id,
                Action::Health {
                    participant: b.clone(),
                    value: Health {
                        hp_current: Some(99),
                        hp_max: Some(-1),
                        hp_temp: 0
                    }
                }
            )
            .await
            .is_err());
            apply(
                &pool,
                &id,
                Action::Adjust {
                    participant: b.clone(),
                    delta: -7,
                },
            )
            .await
            .unwrap();
            let previous = apply(&pool, &id, Action::Previous).await.unwrap();
            assert_eq!(previous.round_number, 1);
            assert_eq!(previous.active_participant_id, Some(a.clone()));
            assert_eq!(previous.participants[1].health.hp_current, Some(-7));
            let removed = apply(&pool, &id, Action::Remove { participant: a })
                .await
                .unwrap();
            assert_eq!(removed.active_participant_id.as_ref(), Some(&d));
            apply(&pool, &id, Action::Suspend).await.unwrap();
            pool.close().await;
            let pool = crate::database::open(&path).await.unwrap();
            let resumed = apply(&pool, &id, Action::Start).await.unwrap();
            assert_eq!(resumed.active_participant_id, Some(d));
            let undone = apply(
                &pool,
                &id,
                Action::UndoHealth {
                    participant: b.clone(),
                },
            )
            .await
            .unwrap();
            assert_eq!(undone.participants[0].health.hp_current, Some(i32::MAX));
            assert_eq!(undone.participants[1].health.hp_current, Some(0));
            let undone = apply(
                &pool,
                &id,
                Action::UndoHealth {
                    participant: b.clone(),
                },
            )
            .await
            .unwrap();
            assert_eq!(undone.participants[1].health, Health::default());
            assert!(apply(&pool, &id, Action::UndoHealth { participant: b })
                .await
                .is_err());
        });
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicCombat {
    round: Option<i32>,
    actors: Vec<PublicActor>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
struct PublicActor {
    name: String,
    active: bool,
    conditions: Vec<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicOptions {
    round: bool,
    active: bool,
    conditions: bool,
}

pub async fn public_overlay(
    pool: &SqlitePool,
    session: &str,
    id: &str,
    options: &PublicOptions,
) -> Result<Option<PublicCombat>> {
    let mut tx = pool.begin().await?;
    let Some((round, active)): Option<(i32, Option<String>)> = sqlx::query_as(
        "SELECT c.round_number,c.active_participant_id
        FROM combats c JOIN sessions s ON s.id=c.session_id AND s.campaign_id=c.campaign_id
        WHERE c.id=? AND c.session_id=? AND c.status='running' AND s.status='running'",
    )
    .bind(id)
    .bind(session)
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(None);
    };
    let allowed: Vec<(String, String)> = sqlx::query_as(
        "SELECT id,name FROM combat_participants
        WHERE combat_id=? AND is_public=1 ORDER BY sort_order",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let mut actors = Vec::new();
    for (id, name) in allowed {
        let conditions = if options.conditions {
            sqlx::query_scalar("SELECT name FROM combat_conditions WHERE participant_id=? AND is_public=1
                AND (expires_on_round IS NULL OR expires_on_round>?)
                UNION ALL SELECT spell_name FROM combat_concentrations WHERE participant_id=? AND is_public=1
                AND (expires_on_round IS NULL OR expires_on_round>?) ORDER BY 1")
                .bind(&id).bind(round).bind(&id).bind(round).fetch_all(&mut *tx).await?
        } else {
            Vec::new()
        };
        actors.push(PublicActor {
            name,
            active: options.active && active.as_ref() == Some(&id),
            conditions,
        });
    }
    tx.commit().await?;
    Ok(Some(PublicCombat {
        round: options.round.then_some(round),
        actors,
    }))
}

#[cfg(test)]
mod public_tests {
    use super::*;

    #[test]
    fn public_snapshot_omits_hidden_actor_and_secret_conditions_and_never_resolves_concentration() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("overlay.sqlite"))
                .await
                .unwrap();
            let (_, session) = crate::test_support::workspace(&db).await;
            let id = create(&db, "Combat").await.unwrap();
            apply(
                &db,
                &id,
                Action::Add {
                    name: "Ennemi invisible".into(),
                    initiative: Some(19),
                },
            )
            .await
            .unwrap();
            let created = apply(
                &db,
                &id,
                Action::Add {
                    name: "Allié".into(),
                    initiative: Some(-3),
                },
            )
            .await
            .unwrap();
            let ally = &created.participants[1].id;
            apply(
                &db,
                &id,
                Action::Visibility {
                    participant: ally.clone(),
                    public: true,
                },
            )
            .await
            .unwrap();
            apply(&db, &id, Action::Start).await.unwrap();
            for (name, concentration, public) in [
                ("Indice confidentiel", false, false),
                ("Ralenti", false, true),
                ("Lumière", true, true),
                ("Lien", true, true),
            ] {
                apply(
                    &db,
                    &id,
                    Action::Effect {
                        participant: ally.clone(),
                        draft: combat_effects::Draft {
                            id: None,
                            concentration,
                            name: name.into(),
                            source: "Source confidentielle".into(),
                            notes: "Note secrète".into(),
                            remaining_rounds: Some(1),
                            public,
                        },
                    },
                )
                .await
                .unwrap();
            }
            apply(
                &db,
                &id,
                Action::Health {
                    participant: ally.clone(),
                    value: Health {
                        hp_current: Some(7),
                        hp_max: Some(10),
                        hp_temp: 0,
                    },
                },
            )
            .await
            .unwrap();
            let damage = apply(
                &db,
                &id,
                Action::Adjust {
                    participant: ally.clone(),
                    delta: -7,
                },
            )
            .await
            .unwrap();
            assert_eq!(damage.concentration_reminder.as_deref(), Some("Allié"));
            assert!(damage.participants[1].concentration.is_some());
            let opts = PublicOptions {
                round: true,
                active: true,
                conditions: true,
            };
            let overlay =
                serde_json::to_value(public_overlay(&db, &session, &id, &opts).await.unwrap())
                    .unwrap();
            assert_eq!(
                overlay,
                serde_json::json!({"round":1,"actors":[{"name":"Allié","active":false,"conditions":["Lien","Ralenti"]}]})
            );
            apply(
                &db,
                &id,
                Action::Choose {
                    participant: ally.clone(),
                },
            )
            .await
            .unwrap();
            let next = apply(&db, &id, Action::Next).await.unwrap();
            assert_eq!(next.round_number, 2);
            assert!(next.participants[1].concentration.is_some());
            let overlay =
                serde_json::to_value(public_overlay(&db, &session, &id, &opts).await.unwrap())
                    .unwrap();
            assert_eq!(
                overlay,
                serde_json::json!({"round":2,"actors":[{"name":"Allié","active":false,"conditions":[]}]})
            );
        });
    }
}

#[cfg(test)]
mod dnd_tests {
    use super::*;
    use crate::{dnd2024::RULESET_ID, sheets};
    #[test]
    fn dnd_player_health_and_two_creature_resources_stay_independent() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("instances.sqlite"))
                .await
                .unwrap();
            let (campaign, _) = crate::test_support::workspace(&db).await;
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            let hero = Uuid::new_v4().to_string();
            let monster = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO characters(id,campaign_id,name,hp_current,hp_max,created_at_ms,updated_at_ms) VALUES(?,?,'PJ',12,12,0,0)")
                .bind(&hero).bind(&campaign).execute(&db).await.unwrap();
            sqlx::query("INSERT INTO creature_templates(id,campaign_id,name,statblock_json,created_at_ms,updated_at_ms)
                VALUES(?,?,'Dragon','{\"dnd2024V1\":{\"resources\":[{\"name\":\"Souffle\",\"maximum\":1,\"remaining\":1,\"recovery\":\"manual\"}]}}',0,0)")
                .bind(&monster).bind(&campaign).execute(&db).await.unwrap();
            let combat = create(&db, "Groupe").await.unwrap();
            let mut connection = db.acquire().await.unwrap();
            let actor = sheets::add_to_combat(
                &mut connection,
                &combat,
                sheets::Kind::Character,
                &hero,
                None,
            )
            .await
            .unwrap();
            let a = sheets::add_to_combat(
                &mut connection,
                &combat,
                sheets::Kind::Creature,
                &monster,
                None,
            )
            .await
            .unwrap();
            let b = sheets::add_to_combat(
                &mut connection,
                &combat,
                sheets::Kind::Creature,
                &monster,
                None,
            )
            .await
            .unwrap();
            drop(connection);
            apply(
                &db,
                &combat,
                Action::Health {
                    participant: actor.clone(),
                    value: Health {
                        hp_current: Some(9),
                        hp_max: Some(12),
                        hp_temp: 4,
                    },
                },
            )
            .await
            .unwrap();
            let health:(i32,i32)=sqlx::query_as("SELECT hp_current,json_extract(sheet_json,'$.dnd2024V1.vitality.tempHp') FROM characters WHERE id=?")
                .bind(&hero).fetch_one(&db).await.unwrap();
            assert_eq!(health, (9, 4));
            let fight = apply(
                &db,
                &combat,
                Action::Resource {
                    participant: a.clone(),
                    name: "Souffle".into(),
                    remaining: 0,
                },
            )
            .await
            .unwrap();
            let remaining = |id: &str| {
                let item = fight
                    .participants
                    .iter()
                    .find(|item| item.id == id)
                    .unwrap();
                serde_json::from_str::<serde_json::Value>(&item.sheet_snapshot_json).unwrap()
                    ["dnd2024"]["profile"]["resources"][0]["remaining"]
                    .as_i64()
                    .unwrap()
            };
            assert_eq!((remaining(&a), remaining(&b)), (0, 1));
            apply(&db, &combat, Action::UndoHealth { participant: actor })
                .await
                .unwrap();
            assert_eq!(
                sqlx::query_scalar::<_, i32>("SELECT hp_current FROM characters WHERE id=?")
                    .bind(hero)
                    .fetch_one(&db)
                    .await
                    .unwrap(),
                12
            );
        });
    }
}
