use crate::{
    contracts::{self, Error, Result},
    sheets,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Encounter {
    id: String,
    name: String,
    private_notes: String,
    audio_preset_id: Option<String>,
    #[sqlx(skip)]
    members: Vec<Member>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    id: String,
    name: String,
    character_id: Option<String>,
    creature_id: Option<String>,
    token_asset_id: Option<String>,
    quantity: i32,
    x: Option<f64>,
    y: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    id: Option<String>,
    name: String,
    private_notes: String,
    audio_preset_id: Option<String>,
    members: Vec<MemberDraft>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MemberDraft {
    id: Option<String>,
    name: String,
    character_id: Option<String>,
    creature_id: Option<String>,
    token_asset_id: Option<String>,
    quantity: u16,
    x: Option<f64>,
    y: Option<f64>,
}

const MEMBERS: &str = "SELECT id,name,character_id,creature_id,token_asset_id,
    coalesce(json_extract(initial_state_json,'$.quantity'),1) AS quantity,
    CAST(json_extract(initial_state_json,'$.x') AS REAL) AS x,
    CAST(json_extract(initial_state_json,'$.y') AS REAL) AS y FROM encounter_members WHERE encounter_id=? ORDER BY sort_order";

#[tauri::command]
pub async fn encounter_list(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
) -> Result<Vec<Encounter>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    let mut tx = pool.begin().await?;
    let mut encounters: Vec<Encounter> = sqlx::query_as(
        "SELECT id,name,private_notes,audio_preset_id FROM encounter_templates
        WHERE campaign_id=? ORDER BY name,id",
    )
    .bind(campaign)
    .fetch_all(&mut *tx)
    .await?;
    for encounter in &mut encounters {
        encounter.members = sqlx::query_as(MEMBERS)
            .bind(&encounter.id)
            .fetch_all(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(encounters)
}

async fn save(pool: &SqlitePool, campaign: &str, draft: Draft) -> Result<String> {
    contracts::id(campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    if let Some(preset) = &draft.audio_preset_id {
        contracts::id(preset)?;
    }
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let name = contracts::text(&draft.name, 120, true)?;
    let notes = contracts::text(&draft.private_notes, 24_000, false)?;
    let quantity: u32 = draft
        .members
        .iter()
        .map(|member| u32::from(member.quantity))
        .sum();
    if quantity > 120
        || draft.members.is_empty()
        || draft.members.iter().any(|member| member.quantity == 0)
    {
        return Err(Error::invalid(
            "Prévois entre 1 et 120 participants par rencontre.",
        ));
    }
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let changed = sqlx::query("INSERT INTO encounter_templates(id,campaign_id,name,audio_preset_id,private_notes,created_at_ms,updated_at_ms)
        SELECT ?,id,?,?,?,?,? FROM campaigns WHERE id=? AND archived=0
        ON CONFLICT(id) DO UPDATE SET name=excluded.name,audio_preset_id=excluded.audio_preset_id,
        private_notes=excluded.private_notes,updated_at_ms=excluded.updated_at_ms WHERE encounter_templates.campaign_id=excluded.campaign_id")
        .bind(&id).bind(name).bind(draft.audio_preset_id).bind(notes).bind(now).bind(now).bind(campaign).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    let existing: Vec<String> =
        sqlx::query_scalar("SELECT id FROM encounter_members WHERE encounter_id=?")
            .bind(&id)
            .fetch_all(&mut *tx)
            .await?;
    let offset: i64 = sqlx::query_scalar(
        "SELECT coalesce(max(sort_order),0)+1 FROM encounter_members WHERE encounter_id=?",
    )
    .bind(&id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("UPDATE encounter_members SET sort_order=sort_order+? WHERE encounter_id=?")
        .bind(offset)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let mut retained = std::collections::HashSet::new();
    for (index, member) in draft.members.into_iter().enumerate() {
        let name = contracts::text(&member.name, 100, true)?;
        for uuid in [
            &member.id,
            &member.character_id,
            &member.creature_id,
            &member.token_asset_id,
        ]
        .into_iter()
        .flatten()
        {
            contracts::id(uuid)?;
        }
        if member.x.is_some() != member.y.is_some()
            || [member.x, member.y]
                .into_iter()
                .flatten()
                .any(|value| !(0.0..=8192.0).contains(&value))
        {
            return Err(Error::invalid(
                "Le placement demande deux coordonnées valides.",
            ));
        }
        if let Some(asset) = &member.token_asset_id {
            let image: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM assets a JOIN asset_files f ON f.sha256=a.file_hash
                WHERE a.id=? AND f.mime_type LIKE 'image/%' AND a.archived=0)",
            )
            .bind(asset)
            .fetch_one(&mut *tx)
            .await?;
            if !image {
                return Err(Error::invalid("Choisis un média image pour le jeton."));
            }
        }
        let member_id = match member.id {
            Some(id) if existing.contains(&id) && retained.insert(id.clone()) => id,
            Some(_) => return Err(Error::invalid("Membre inconnu ou répété.")),
            None => Uuid::new_v4().to_string(),
        };
        sqlx::query("INSERT INTO encounter_members(id,campaign_id,encounter_id,creature_id,character_id,name,token_asset_id,initial_state_json,sort_order)
            VALUES(?,?,?,?,?,?,?,json_object('quantity',?,'x',?,'y',?),?)
            ON CONFLICT(id) DO UPDATE SET creature_id=excluded.creature_id,character_id=excluded.character_id,
                name=excluded.name,token_asset_id=excluded.token_asset_id,initial_state_json=excluded.initial_state_json,sort_order=excluded.sort_order")
            .bind(member_id).bind(campaign).bind(&id).bind(member.creature_id).bind(member.character_id)
            .bind(name).bind(member.token_asset_id).bind(i64::from(member.quantity)).bind(member.x).bind(member.y)
            .bind(index as i64).execute(&mut *tx).await?;
    }
    for id in existing.into_iter().filter(|id| !retained.contains(id)) {
        sqlx::query("DELETE FROM encounter_members WHERE id=?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn encounter_save(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    draft: Draft,
) -> Result<String> {
    contracts::gm(&window)?;
    save(&pool, &campaign, draft).await
}

async fn activate(
    pool: &SqlitePool,
    template: &str,
    scene: Option<&str>,
    place: bool,
) -> Result<String> {
    contracts::id(template)?;
    if let Some(scene) = scene {
        contracts::id(scene)?;
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (campaign, session): (String, String) = sqlx::query_as("SELECT s.campaign_id,s.id FROM sessions s
        JOIN encounter_templates e ON e.campaign_id=s.campaign_id WHERE s.status='running' AND e.id=?")
        .bind(template).fetch_one(&mut *tx).await?;
    let members: Vec<Member> = sqlx::query_as(MEMBERS)
        .bind(template)
        .fetch_all(&mut *tx)
        .await?;
    let total: i64 = members
        .iter()
        .map(|member| i64::from(member.quantity))
        .sum();
    if !(1..=120).contains(&total) || members.iter().any(|member| member.quantity <= 0) {
        return Err(Error::invalid("Quantités de la rencontre invalides."));
    }
    let map: Option<(String, f64, f64)> = if place {
        Some(sqlx::query_as("SELECT m.id,CAST(f.width_px AS REAL),CAST(f.height_px AS REAL) FROM map_instances m
            JOIN assets a ON a.id=m.image_asset_id JOIN asset_files f ON f.sha256=a.file_hash WHERE m.scene_id=? AND m.session_id=?")
            .bind(scene).bind(&session).fetch_one(&mut *tx).await?)
    } else {
        None
    };
    let now = contracts::now();
    let combat = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO combats(id,campaign_id,session_id,scene_id,encounter_id,name,private_notes,created_at_ms,updated_at_ms)
        SELECT ?,campaign_id,?,?,id,name,private_notes,?,? FROM encounter_templates WHERE id=?")
        .bind(&combat).bind(&session).bind(scene).bind(now).bind(now).bind(template).execute(&mut *tx).await?;
    for member in members {
        for index in 0..member.quantity {
            let name = if member.quantity == 1 {
                member.name.clone()
            } else {
                format!("{} {}", member.name, index + 1)
            };
            let participant = if let Some((kind, sheet)) = member
                .character_id
                .as_deref()
                .map(|id| (sheets::Kind::Character, id))
                .or_else(|| {
                    member
                        .creature_id
                        .as_deref()
                        .map(|id| (sheets::Kind::Creature, id))
                }) {
                sheets::add_to_combat(&mut tx, &combat, kind, sheet, Some(&name)).await?
            } else {
                let id = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO combat_participants(id,campaign_id,session_id,combat_id,name,sort_order,created_at_ms,updated_at_ms)
                    VALUES(?,?,?,?,?,(SELECT coalesce(max(sort_order)+1,0) FROM combat_participants WHERE combat_id=?),?,?)")
                    .bind(&id).bind(&campaign).bind(&session).bind(&combat).bind(&name).bind(&combat).bind(now).bind(now)
                    .execute(&mut *tx).await?;
                id
            };
            if let Some((map, width, height)) = &map {
                let size = 25.0_f64.min(*width).min(*height);
                let x =
                    (member.x.unwrap_or(width / 2.0) + f64::from(index) * size).clamp(0.0, *width);
                let y = member.y.unwrap_or(height / 2.0).clamp(0.0, *height);
                let token = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO tokens(id,campaign_id,session_id,map_instance_id,image_asset_id,encounter_member_id,name,x,y,width,height,created_at_ms,updated_at_ms)
                    VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)")
                    .bind(&token).bind(&campaign).bind(&session).bind(map).bind(&member.token_asset_id)
                    .bind(&member.id).bind(&name).bind(x).bind(y).bind(size).bind(size).bind(now).bind(now)
                    .execute(&mut *tx).await?;
                sqlx::query("UPDATE combat_participants SET token_id=? WHERE id=?")
                    .bind(token)
                    .bind(participant)
                    .execute(&mut *tx)
                    .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(combat)
}

#[tauri::command]
pub async fn encounter_activate(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    scene: Option<String>,
    place: bool,
) -> Result<String> {
    contracts::gm(&window)?;
    activate(&pool, &id, scene.as_deref(), place).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{projection, test_support};

    #[test]
    fn catalog_reimport_and_reopening_preserve_an_active_encounter_and_its_private_profile() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("compendium-recette.sqlite");
            let db = crate::database::open(&path).await.unwrap();
            crate::compendium::seed(&db).await.unwrap();
            let (campaign, session) = test_support::workspace(&db).await;
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(crate::dnd2024::RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            let source: String = sqlx::query_scalar(
                "SELECT id FROM rule_entries WHERE name='Chef gobelin' AND kind='creature'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            let model = crate::compendium::copy_creature(&db, &campaign, &source)
                .await
                .unwrap();
            let notes = "Secret de recette";
            sqlx::query("UPDATE creature_templates SET private_notes=? WHERE id=?")
                .bind(notes)
                .bind(&model)
                .execute(&db)
                .await
                .unwrap();
            let encounter = save(
                &db,
                &campaign,
                Draft {
                    id: None,
                    name: "Patrouille de recette".into(),
                    private_notes: String::new(),
                    audio_preset_id: None,
                    members: vec![MemberDraft {
                        id: None,
                        name: "Chef gobelin".into(),
                        character_id: None,
                        creature_id: Some(model.clone()),
                        token_asset_id: None,
                        quantity: 3,
                        x: None,
                        y: None,
                    }],
                },
            )
            .await
            .unwrap();
            let combat = activate(&db, &encounter, None, false).await.unwrap();
            let before: Vec<(String, Option<i32>, String, bool)> = sqlx::query_as(
                "SELECT id,hp_current,sheet_snapshot_json,is_public
                 FROM combat_participants WHERE combat_id=? ORDER BY sort_order",
            )
            .bind(&combat)
            .fetch_all(&db)
            .await
            .unwrap();
            assert_eq!(before.len(), 3);
            assert!(before.iter().all(|actor| actor.1 == Some(21)
                && !actor.3
                && actor.2.contains(notes)
                && actor.2.contains("Attaque redirigée")));
            sqlx::query("UPDATE combat_participants SET hp_current=4,is_public=1 WHERE id=?")
                .bind(&before[0].0)
                .execute(&db)
                .await
                .unwrap();
            sqlx::query("UPDATE combats SET status='running',active_participant_id=? WHERE id=?")
                .bind(&before[0].0)
                .bind(&combat)
                .execute(&db)
                .await
                .unwrap();
            sqlx::query("DELETE FROM app_settings WHERE key='srd.fr.5.2.1.index'")
                .execute(&db)
                .await
                .unwrap();
            db.close().await;

            let db = crate::database::open(&path).await.unwrap();
            crate::compendium::seed(&db).await.unwrap();
            let persisted: (String, String) = sqlx::query_as(
                "SELECT source_entry_id,private_notes FROM creature_templates WHERE id=?",
            )
            .bind(&model)
            .fetch_one(&db)
            .await
            .unwrap();
            assert_eq!(persisted, (source, notes.to_owned()));
            let after: Vec<(String, Option<i32>, String, bool)> = sqlx::query_as(
                "SELECT id,hp_current,sheet_snapshot_json,is_public
                 FROM combat_participants WHERE combat_id=? ORDER BY sort_order",
            )
            .bind(&combat)
            .fetch_all(&db)
            .await
            .unwrap();
            let mut expected = before;
            expected[0].1 = Some(4);
            expected[0].3 = true;
            assert_eq!(after, expected);
            let options = serde_json::from_value(serde_json::json!({
                "round": true, "active": true, "conditions": true,
            }))
            .unwrap();
            let public = crate::combat::public_overlay(&db, &session, &combat, &options)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(
                serde_json::to_value(public).unwrap(),
                serde_json::json!({"round":1,"actors":[{"name":"Chef gobelin 1","active":true,"conditions":[]}]})
            );
        });
    }

    #[test]
    fn three_distinct_members_and_reusable_encounters_protect_active_combat() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("encounters.sqlite"))
                .await
                .unwrap();
            let (campaign, _) = test_support::workspace(&db).await;
            let asset = test_support::asset(&db, "image/png").await;
            let scene = projection::store_scene(&db, &asset, "Forêt", "map")
                .await
                .unwrap();
            let id = save(
                &db,
                &campaign,
                Draft {
                    id: None,
                    name: "Patrouille".into(),
                    private_notes: "Juste un exemple".into(),
                    audio_preset_id: None,
                    members: vec![MemberDraft {
                        id: None,
                        name: "Gobelin".into(),
                        character_id: None,
                        creature_id: None,
                        token_asset_id: Some(asset),
                        quantity: 3,
                        x: Some(5.0),
                        y: Some(17.0),
                    }],
                },
            )
            .await
            .unwrap();
            let first = activate(&db, &id, Some(&scene), true).await.unwrap();
            assert!(activate(&db, &id, Some(&scene), true).await.is_err());
            let members: Vec<(String,Option<i32>,Option<String>,bool)> = sqlx::query_as("SELECT name,initiative,token_id,is_public FROM combat_participants WHERE combat_id=? ORDER BY sort_order")
                .bind(&first).fetch_all(&db).await.unwrap();
            assert_eq!(
                members
                    .iter()
                    .map(|member| member.0.as_str())
                    .collect::<Vec<_>>(),
                ["Gobelin 1", "Gobelin 2", "Gobelin 3"]
            );
            assert!(members
                .iter()
                .all(|member| member.1.is_none() && member.2.is_some() && !member.3));
            let tokens: i64 = sqlx::query_scalar("SELECT count(*) FROM tokens WHERE is_public=0")
                .fetch_one(&db)
                .await
                .unwrap();
            assert_eq!(tokens, 3);
            sqlx::query("UPDATE combats SET status='finished' WHERE id=?")
                .bind(&first)
                .execute(&db)
                .await
                .unwrap();
            let second = activate(&db, &id, None, false).await.unwrap();
            assert_ne!(first, second);
        });
    }
}
