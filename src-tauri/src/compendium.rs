use crate::{
    contracts::{self, Error, Result},
    dnd2024::RULESET_ID,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{State, WebviewWindow};

const DATA: &str = include_str!("../data/srd-fr-5.2.1.json");

pub async fn seed(pool: &SqlitePool) -> Result<()> {
    use sha2::{Digest, Sha256};
    let fingerprint = format!("{:x}", Sha256::digest(DATA.as_bytes()));
    let installed: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(value_json,'$') FROM app_settings WHERE key='srd.fr.5.2.1.index'",
    )
    .fetch_optional(pool)
    .await?;
    let count: i64 = sqlx::query_scalar("SELECT json_array_length(?,'$.entries')")
        .bind(DATA)
        .fetch_one(pool)
        .await?;
    let present: i64 = sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE ruleset_id=? AND source_reference LIKE 'SRD-FR-521:p.%'")
        .bind(RULESET_ID).fetch_one(pool).await?;
    if present >= count && installed.as_deref() == Some(fingerprint.as_str()) {
        return Ok(());
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("UPDATE rulesets SET attribution=json_extract(?,'$.attribution') WHERE id=?")
        .bind(DATA)
        .bind(RULESET_ID)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO rule_entries(id,ruleset_id,kind,source_key,name,payload_json,source_reference)
        SELECT json_extract(value,'$.id'),?,json_extract(value,'$.kind'),json_extract(value,'$.key'),
        json_extract(value,'$.name'),value,'SRD-FR-521:p.' || json_extract(value,'$.page')
        FROM json_each(?,'$.entries') WHERE 1
        ON CONFLICT(ruleset_id,kind,source_key) DO UPDATE SET
          name=excluded.name,payload_json=excluded.payload_json,source_reference=excluded.source_reference
        WHERE rule_entries.source_reference LIKE 'SRD-FR-521:p.%' ")
        .bind(RULESET_ID).bind(DATA).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO app_settings(key,value_json,updated_at_ms) VALUES('srd.fr.5.2.1.index',json_quote(?),?)
        ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json,updated_at_ms=excluded.updated_at_ms")
        .bind(fingerprint).bind(contracts::now()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    id: String,
    name: String,
    kind: String,
    page: i64,
    text: String,
    classification: Option<String>,
    challenge: Option<String>,
    level: Option<i64>,
    school: Option<String>,
    casting_time: Option<String>,
    range: Option<String>,
    components: Option<String>,
    duration: Option<String>,
    concentration: Option<bool>,
    ritual: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    search: String,
    detail: String,
    kind: Option<String>,
    challenge: Option<String>,
    level: Option<i64>,
    offset: u32,
}

#[tauri::command]
pub async fn compendium_search(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    query: Search,
) -> Result<Vec<Entry>> {
    let Search {
        search,
        detail,
        kind,
        challenge,
        level,
        offset,
    } = query;
    contracts::gm(&window)?;
    let search = contracts::text(&search, 120, false)?;
    let detail = contracts::text(&detail, 120, false)?;
    if offset > 10_000 || level.is_some_and(|n| !(0..=9).contains(&n)) {
        return Err(Error::invalid("Filtres du compendium invalides."));
    }
    Ok(sqlx::query_as("SELECT id,name,kind,json_extract(payload_json,'$.page') AS page,
        json_extract(payload_json,'$.text') AS text,json_extract(payload_json,'$.classification') AS classification,
        json_extract(payload_json,'$.challenge') AS challenge,json_extract(payload_json,'$.level') AS level,
        json_extract(payload_json,'$.school') AS school,json_extract(payload_json,'$.castingTime') AS casting_time,
        json_extract(payload_json,'$.range') AS range,json_extract(payload_json,'$.components') AS components,
        json_extract(payload_json,'$.duration') AS duration,json_extract(payload_json,'$.concentration') AS concentration,
        json_extract(payload_json,'$.ritual') AS ritual
        FROM rule_entries WHERE ruleset_id=? AND source_reference LIKE 'SRD-FR-521:p.%'
        AND instr(json_extract(payload_json,'$.search'),?)>0 AND instr(lower(json_extract(payload_json,'$.text')),lower(?))>0 AND (? IS NULL OR kind=?)
        AND (? IS NULL OR json_extract(payload_json,'$.challenge')=?)
        AND (? IS NULL OR json_extract(payload_json,'$.level')=?)
        ORDER BY name,id LIMIT 30 OFFSET ?")
        .bind(RULESET_ID).bind(search).bind(detail).bind(&kind).bind(&kind).bind(&challenge).bind(&challenge).bind(level).bind(level).bind(offset)
        .fetch_all(&*pool).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_catalog_is_complete_enough_to_detect_extraction_regressions_and_idempotent() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("catalog.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            seed(&db).await.unwrap();
            let count: i64 =
                sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE kind='creature'")
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(count, 330);
            let broken:i64=sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE source_reference IS NULL OR length(name)=0").fetch_one(&db).await.unwrap();
            assert_eq!(broken, 0);
        });
    }
}

#[tauri::command]
pub async fn compendium_copy_creature(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    if !uuid::Uuid::parse_str(&id)
        .is_ok_and(|parsed| parsed.get_version_num() == 5 && parsed.to_string() == id)
    {
        return Err(Error::invalid("Identifiant de référence invalide."));
    }
    copy_creature(&pool, &campaign, &id).await
}

async fn copy_creature(pool: &SqlitePool, campaign: &str, id: &str) -> Result<String> {
    let (name, payload): (String, String) = sqlx::query_as(
        "SELECT name,payload_json FROM rule_entries
        WHERE id=? AND ruleset_id=? AND kind='creature' AND source_reference LIKE 'SRD-FR-521:p.%'",
    )
    .bind(id)
    .bind(RULESET_ID)
    .fetch_one(pool)
    .await?;
    let payload: serde_json::Value = serde_json::from_str(&payload)
        .map_err(|_| Error::invalid("Entrée de référence illisible."))?;
    let name: String = name.chars().take(105).collect::<String>() + " (variante)";
    let profile = serde_json::json!({
        "abilities": payload["abilities"],
        "saves": payload["saves"],
        "movementM": payload["movementM"],
        "proficiencyOverride": payload["proficiency"],
        "initiativeOverride": payload["initiative"],
        "creature": {
            "category": payload["classification"].as_str().unwrap_or_default(),
            "challenge": payload["challenge"].as_str().unwrap_or_default(),
            "hpFormula": payload["hpFormula"].as_str().unwrap_or_default(),
        }
    });
    let checked: crate::dnd2024::Profile = serde_json::from_value(profile.clone())
        .map_err(|_| Error::invalid("Profil de référence illisible."))?;
    checked.validate()?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = contracts::now();
    let note = format!(
        "Variante SRD 5.2.1 FR · p. {}\\n{}",
        payload["page"],
        payload["text"].as_str().unwrap_or_default()
    );
    let saved=sqlx::query("INSERT INTO creature_templates(id,campaign_id,name,source_entry_id,armor_class,hp_max,speed_m,statblock_json,private_notes,created_at_ms,updated_at_ms)
        SELECT ?,id,?,?,?,?,?,?,?,?,? FROM campaigns WHERE id=? AND archived=0 AND ruleset_id=?")
        .bind(&id).bind(name).bind(payload["id"].as_str()).bind(payload["armorClass"].as_i64()).bind(payload["hp"].as_i64()).bind(payload["walkM"].as_f64())
        .bind(serde_json::json!({"dnd2024V1":profile}).to_string()).bind(note).bind(now).bind(now)
        .bind(campaign).bind(RULESET_ID).execute(pool).await?;
    if saved.rows_affected() != 1 {
        return Err(Error::invalid("Choisissez une campagne D&D 2024 active."));
    }
    Ok(id)
}

#[cfg(test)]
mod variant_tests {
    use super::*;
    #[test]
    fn copy_preserves_official_source_and_structured_creature() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("variant.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            let (campaign, _) = crate::test_support::workspace(&db).await;
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            let source: String = sqlx::query_scalar(
                "SELECT id FROM rule_entries WHERE name='Aboleth' AND kind='creature'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            let id = copy_creature(&db, &campaign, &source).await.unwrap();
            let (link,armor,hp,strength,save):(String,i64,i64,i64,i64)=sqlx::query_as("SELECT source_entry_id,armor_class,hp_max,
                json_extract(statblock_json,'$.dnd2024V1.abilities.strength'),json_extract(statblock_json,'$.dnd2024V1.saves.wisdom.explicitBonus')
                FROM creature_templates WHERE id=?").bind(id).fetch_one(&db).await.unwrap();
            assert_eq!((link, armor, hp, strength, save), (source, 17, 150, 21, 6));
            let level:i64=sqlx::query_scalar("SELECT json_extract(payload_json,'$.level') FROM rule_entries WHERE name='Alarme' AND kind='spell'").fetch_one(&db).await.unwrap();
            assert_eq!(level, 1);
        });
    }
}
