use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Character,
    Creature,
}

impl Kind {
    pub fn table(self) -> &'static str {
        match self {
            Self::Character => "characters",
            Self::Creature => "creature_templates",
        }
    }

    fn columns(self) -> &'static str {
        match self {
            Self::Character => "id,name,portrait_asset_id,level,armor_class,hp_current,hp_max,speed_m,private_notes,NULL AS srd_payload,
                coalesce(json_extract(sheet_json,'$.traits'),'') AS traits,coalesce(json_extract(sheet_json,'$.actions'),'') AS actions",
            Self::Creature => "id,name,portrait_asset_id,NULL AS level,armor_class,hp_max AS hp_current,hp_max,speed_m,private_notes,
                (SELECT r.payload_json FROM rule_entries r WHERE r.id=creature_templates.source_entry_id
                 AND r.kind='creature' AND r.source_reference LIKE 'SRD-FR-521:p.%') AS srd_payload,
                coalesce(json_extract(statblock_json,'$.traits'),'') AS traits,coalesce(json_extract(statblock_json,'$.actions'),'') AS actions",
        }
    }
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sheet {
    id: String,
    name: String,
    portrait_asset_id: Option<String>,
    level: Option<i32>,
    armor_class: Option<i32>,
    hp_current: Option<i32>,
    hp_max: Option<i32>,
    speed_m: Option<f64>,
    private_notes: String,
    #[serde(skip)]
    srd_payload: Option<String>,
    #[sqlx(skip)]
    srd_source: Option<SrdSource>,
    traits: String,
    actions: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SrdSource {
    page: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page_end: Option<u32>,
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stat_block_review: Vec<String>,
}

impl SrdSource {
    pub(crate) fn from_payload(payload: &str) -> Option<Self> {
        serde_json::from_str(payload).ok()
    }

    pub(crate) fn separate_legacy_notes<'a>(&self, notes: &'a str) -> Option<&'a str> {
        if self.text.is_empty() {
            return None;
        }
        let marker = format!("Variante SRD 5.2.1 FR · p. {}\\n", self.page);
        let suffix = notes.strip_prefix(&marker)?.strip_prefix(&self.text)?;
        if suffix.is_empty() {
            return Some(suffix);
        }
        suffix
            .strip_prefix("\r\n")
            .or_else(|| suffix.strip_prefix('\n'))
    }
}

impl Sheet {
    fn prepare_for_reading(&mut self) {
        self.srd_source = self
            .srd_payload
            .take()
            .and_then(|payload| SrdSource::from_payload(&payload));
        if let Some(notes) = self
            .srd_source
            .as_ref()
            .and_then(|source| source.separate_legacy_notes(&self.private_notes))
        {
            self.private_notes = notes.to_owned();
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    id: Option<String>,
    source_id: Option<String>,
    name: String,
    portrait_asset_id: Option<String>,
    level: Option<i32>,
    armor_class: Option<i32>,
    hp_current: Option<i32>,
    hp_max: Option<i32>,
    speed_m: Option<f64>,
    private_notes: String,
    traits: String,
    actions: String,
}

async fn get(db: &mut SqliteConnection, campaign: &str, kind: Kind, id: &str) -> Result<Sheet> {
    contracts::id(id)?;
    let mut sheet: Sheet = sqlx::query_as(&format!(
        "SELECT {} FROM {} WHERE campaign_id=? AND id=? AND archived=0",
        kind.columns(),
        kind.table()
    ))
    .bind(campaign)
    .bind(id)
    .fetch_one(db)
    .await?;
    sheet.prepare_for_reading();
    Ok(sheet)
}

#[tauri::command]
pub async fn sheets_list(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    kind: Kind,
) -> Result<Vec<Sheet>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    let mut sheets: Vec<Sheet> = sqlx::query_as(&format!(
        "SELECT {} FROM {} WHERE campaign_id=? AND archived=0 ORDER BY name COLLATE NOCASE,id",
        kind.columns(),
        kind.table()
    ))
    .bind(campaign)
    .fetch_all(&*pool)
    .await?;
    for sheet in &mut sheets {
        sheet.prepare_for_reading();
    }
    Ok(sheets)
}

async fn save(pool: &SqlitePool, campaign: &str, kind: Kind, draft: Draft) -> Result<String> {
    contracts::id(campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    let name = contracts::text(&draft.name, 120, true)?;
    let notes = contracts::text(&draft.private_notes, 24_000, false)?;
    let traits = contracts::text(&draft.traits, 24_000, false)?;
    let actions = contracts::text(&draft.actions, 24_000, false)?;
    if draft.level.is_some_and(|level| level < 0)
        || draft.hp_max.is_some_and(|hp| hp < 0)
        || draft
            .speed_m
            .is_some_and(|speed| !(0.0..=100_000.0).contains(&speed))
    {
        return Err(Error::invalid(
            "Niveau, PV maximum ou vitesse hors limites.",
        ));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    if let Some(asset) = &draft.portrait_asset_id {
        contracts::id(asset)?;
        let valid: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM assets a JOIN asset_files f ON f.sha256=a.file_hash
            WHERE a.id=? AND a.archived=0 AND f.mime_type LIKE 'image/%')",
        )
        .bind(asset)
        .fetch_one(&mut *tx)
        .await?;
        if !valid {
            return Err(Error::invalid("Choisis un portrait image."));
        }
    }
    if let Some(source) = &draft.source_id {
        if draft.id.is_some() {
            return Err(Error::invalid(
                "Une variante doit créer une nouvelle fiche.",
            ));
        }
        contracts::id(source)?;
    }
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let now = contracts::now();
    if matches!(kind, Kind::Character) {
        let combat_health:Option<(Option<i32>,Option<i32>)>=sqlx::query_as("SELECT p.hp_current,p.hp_max FROM combat_participants p
            JOIN combats c ON c.id=p.combat_id JOIN sessions s ON s.id=c.session_id JOIN campaigns ca ON ca.id=c.campaign_id
            WHERE p.character_id=? AND c.campaign_id=? AND c.status IN ('preparing','running') AND s.status='running' AND ca.ruleset_id=? LIMIT 1")
            .bind(&id).bind(campaign).bind(crate::dnd2024::RULESET_ID).fetch_optional(&mut *tx).await?;
        if combat_health.is_some_and(|health| health != (draft.hp_current, draft.hp_max)) {
            return Err(Error::invalid("Modifiez les PV dans le combat en cours."));
        }
    }
    let upsert = match kind {
        Kind::Character => sqlx::query("INSERT INTO characters(id,campaign_id,name,portrait_asset_id,armor_class,hp_max,speed_m,private_notes,sheet_json,created_at_ms,updated_at_ms,level,hp_current)
            SELECT ?,id,?,?,?,?,?,?,json_object('traits',?,'actions',?),?,?,?,? FROM campaigns WHERE id=? AND archived=0
            ON CONFLICT(id) DO UPDATE SET name=excluded.name,portrait_asset_id=excluded.portrait_asset_id,armor_class=excluded.armor_class,
            hp_max=excluded.hp_max,speed_m=excluded.speed_m,private_notes=excluded.private_notes,level=excluded.level,hp_current=excluded.hp_current,
            sheet_json=json_patch(characters.sheet_json,excluded.sheet_json),updated_at_ms=excluded.updated_at_ms
            WHERE characters.campaign_id=excluded.campaign_id AND characters.archived=0"),
        Kind::Creature => sqlx::query("INSERT INTO creature_templates(id,campaign_id,name,portrait_asset_id,armor_class,hp_max,speed_m,private_notes,statblock_json,created_at_ms,updated_at_ms)
            SELECT ?,id,?,?,?,?,?,?,json_object('traits',?,'actions',?),?,? FROM campaigns WHERE id=? AND archived=0
            ON CONFLICT(id) DO UPDATE SET name=excluded.name,portrait_asset_id=excluded.portrait_asset_id,armor_class=excluded.armor_class,
            hp_max=excluded.hp_max,speed_m=excluded.speed_m,private_notes=excluded.private_notes,
            statblock_json=json_patch(creature_templates.statblock_json,excluded.statblock_json),updated_at_ms=excluded.updated_at_ms
            WHERE creature_templates.campaign_id=excluded.campaign_id AND creature_templates.archived=0"),
    };
    let upsert = upsert
        .bind(&id)
        .bind(name)
        .bind(draft.portrait_asset_id)
        .bind(draft.armor_class)
        .bind(draft.hp_max)
        .bind(draft.speed_m)
        .bind(notes)
        .bind(traits)
        .bind(actions)
        .bind(now)
        .bind(now);
    let upsert = if matches!(kind, Kind::Character) {
        upsert.bind(draft.level).bind(draft.hp_current)
    } else {
        upsert
    };
    if upsert
        .bind(campaign)
        .execute(&mut *tx)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    if let Some(source) = &draft.source_id {
        let doc = kind.document();
        let table = kind.table();
        let sql=format!("UPDATE {table} AS target SET {doc}=json_patch(source.{doc},target.{doc})
            FROM {table} source WHERE target.id=? AND source.id=? AND source.campaign_id=target.campaign_id AND source.archived=0");
        if sqlx::query(&sql)
            .bind(&id)
            .bind(source)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            != 1
        {
            return Err(Error::invalid(
                "La fiche source est introuvable dans cette campagne.",
            ));
        }
        if matches!(kind, Kind::Creature) {
            sqlx::query("UPDATE creature_templates SET source_entry_id=(SELECT source_entry_id FROM creature_templates WHERE id=?) WHERE id=?")
                .bind(source).bind(&id).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn sheet_save(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    kind: Kind,
    draft: Draft,
) -> Result<String> {
    contracts::gm(&window)?;
    save(&pool, &campaign, kind, draft).await
}

#[tauri::command]
pub async fn sheet_archive(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    kind: Kind,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    let query = format!(
        "UPDATE {} SET archived=1,updated_at_ms=? WHERE id=? AND campaign_id=? AND archived=0",
        kind.table()
    );
    if sqlx::query(&query)
        .bind(contracts::now())
        .bind(id)
        .bind(campaign)
        .execute(&*pool)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

pub async fn add_to_combat(
    db: &mut SqliteConnection,
    combat: &str,
    kind: Kind,
    sheet_id: &str,
    name_override: Option<&str>,
) -> Result<String> {
    let (campaign, session): (String, String) = sqlx::query_as("SELECT c.campaign_id,c.session_id FROM combats c
        JOIN sessions s ON s.id=c.session_id AND s.campaign_id=c.campaign_id WHERE c.id=? AND c.status<>'finished' AND s.status='running'")
        .bind(combat).fetch_one(&mut *db).await?;
    if matches!(kind, Kind::Character) {
        let duplicate:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM combat_participants p JOIN campaigns c ON c.id=p.campaign_id
            WHERE p.combat_id=? AND p.character_id=? AND c.ruleset_id=?)")
            .bind(combat).bind(sheet_id).bind(crate::dnd2024::RULESET_ID).fetch_one(&mut *db).await?;
        if duplicate {
            return Err(Error::invalid("Ce personnage participe déjà au combat."));
        }
    }
    let sheet = get(db, &campaign, kind, sheet_id).await?;
    let id = Uuid::new_v4().to_string();
    let name = name_override.unwrap_or(&sheet.name);
    let mut snapshot =
        serde_json::to_value(&sheet).map_err(|_| Error::invalid("Fiche illisible."))?;
    let mut temp = 0;
    if let Some(profile) = read_profile(db, &campaign, kind, sheet_id).await? {
        temp = profile.profile.initial_temp_hp().unwrap_or(0);
        snapshot["dnd2024"] =
            serde_json::to_value(profile).map_err(|_| Error::invalid("Profil illisible."))?;
    }
    let snapshot = snapshot.to_string();
    let (character, creature) = match kind {
        Kind::Character => (Some(sheet_id), None),
        Kind::Creature => (None, Some(sheet_id)),
    };
    let now = contracts::now();
    sqlx::query("INSERT INTO combat_participants(id,campaign_id,session_id,combat_id,character_id,creature_id,name,
        portrait_asset_id,sort_order,hp_current,hp_max,hp_temp,armor_class,speed_m,sheet_snapshot_json,created_at_ms,updated_at_ms)
        VALUES(?,?,?,?,?,?,?,?,(SELECT coalesce(max(sort_order)+1,0) FROM combat_participants WHERE combat_id=?),?,?,?,?,?,?,?,?)")
        .bind(&id).bind(campaign).bind(session).bind(combat).bind(character).bind(creature).bind(name)
        .bind(sheet.portrait_asset_id).bind(combat).bind(sheet.hp_current).bind(sheet.hp_max).bind(temp).bind(sheet.armor_class)
        .bind(sheet.speed_m).bind(snapshot).bind(now).bind(now).execute(db).await?;
    Ok(id)
}

#[tauri::command]
pub async fn sheet_add_to_combat(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    combat: String,
    kind: Kind,
    id: String,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&combat)?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    add_to_combat(&mut tx, &combat, kind, &id, None).await?;
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn sheet_commit_health(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    participant: String,
    confirmed: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&participant)?;
    if !confirmed {
        return Err(Error::invalid(
            "Confirme le report des PV vers la fiche PJ.",
        ));
    }
    let changed = sqlx::query("UPDATE characters SET hp_current=p.hp_current,updated_at_ms=? FROM combat_participants p
        JOIN sessions s ON s.id=p.session_id AND s.campaign_id=p.campaign_id WHERE p.id=? AND s.status='running'
        AND characters.id=p.character_id AND characters.campaign_id=p.campaign_id AND characters.archived=0")
        .bind(contracts::now()).bind(participant).execute(&*pool).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_srd_notes_require_exact_source_and_keep_personal_text() {
        let source = SrdSource {
            page: 316,
            page_end: None,
            stat_block_review: Vec::new(),
            text: "Fée\nCA 17\nActions".into(),
        };
        let original = format!("Variante SRD 5.2.1 FR · p. 316\\n{}", source.text);
        assert_eq!(source.separate_legacy_notes(&original), Some(""));
        let personal = "Plan A\\nPlan B\nDeuxième ligne";
        let annotated = format!("{original}\r\n{personal}");
        assert_eq!(source.separate_legacy_notes(&annotated), Some(personal));
        for ambiguous in [
            format!("{original} sans séparation"),
            original.replace("CA 17", "CA 19"),
            original.replace("316", "317"),
            format!("Préface personnelle\n{original}"),
        ] {
            assert_eq!(source.separate_legacy_notes(&ambiguous), None);
        }
    }

    #[test]
    fn sheet_copy_is_private_and_does_not_follow_template_changes() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("fiches.sqlite"))
                .await
                .unwrap();
            let (campaign, session) = crate::test_support::workspace(&db).await;
            let draft = |id, name: &str, hp| Draft {
                id,
                source_id: None,
                name: name.into(),
                portrait_asset_id: None,
                level: Some(1),
                armor_class: Some(10),
                hp_current: Some(hp),
                hp_max: Some(10),
                speed_m: Some(8.0),
                private_notes: "Secret de fiche".into(),
                traits: "Trait fictif".into(),
                actions: "Action sans jet".into(),
            };
            let original = save(&db, &campaign, Kind::Character, draft(None, "PJ", 9))
                .await
                .unwrap();
            sqlx::query("UPDATE characters SET sheet_json=json_set(sheet_json,'$.customTag','conservé') WHERE id=?")
                .bind(&original).execute(&db).await.unwrap();
            let variant = save(
                &db,
                &campaign,
                Kind::Character,
                Draft {
                    source_id: Some(original.clone()),
                    ..draft(None, "Variante", 7)
                },
            )
            .await
            .unwrap();
            let tag: String = sqlx::query_scalar(
                "SELECT json_extract(sheet_json,'$.customTag') FROM characters WHERE id=?",
            )
            .bind(&variant)
            .fetch_one(&db)
            .await
            .unwrap();
            assert_eq!(tag, "conservé");
            assert_ne!(original, variant);
            let combat = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO combats(id,campaign_id,session_id,name,created_at_ms,updated_at_ms) VALUES(?,?,?,'C',0,0)")
                .bind(&combat).bind(&campaign).bind(&session).execute(&db).await.unwrap();
            let mut connection = db.acquire().await.unwrap();
            let actor = add_to_combat(&mut connection, &combat, Kind::Character, &original, None)
                .await
                .unwrap();
            drop(connection);
            save(
                &db,
                &campaign,
                Kind::Character,
                draft(Some(original), "PJ remanié", 4),
            )
            .await
            .unwrap();
            let (name,hp,public,snapshot): (String,i32,bool,String) = sqlx::query_as(
                "SELECT name,hp_current,is_public,sheet_snapshot_json FROM combat_participants WHERE id=?")
                .bind(actor).fetch_one(&db).await.unwrap();
            assert_eq!(name, "PJ");
            assert_eq!(hp, 9);
            assert!(!public);
            assert!(snapshot.contains("Secret de fiche"));
        });
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetProfile {
    profile: crate::dnd2024::Profile,
    derived: crate::dnd2024::Derived,
}

impl Kind {
    fn document(self) -> &'static str {
        match self {
            Self::Character => "sheet_json",
            Self::Creature => "statblock_json",
        }
    }
}

async fn read_profile(
    db: &mut SqliteConnection,
    campaign: &str,
    kind: Kind,
    id: &str,
) -> Result<Option<SheetProfile>> {
    let level = match kind {
        Kind::Character => "s.level",
        Kind::Creature => "NULL",
    };
    let sql = format!("SELECT json_extract(s.{},'$.dnd2024V1'),{level},c.ruleset_id
        FROM {} s JOIN campaigns c ON c.id=s.campaign_id WHERE s.id=? AND s.campaign_id=? AND s.archived=0",
        kind.document(),kind.table());
    let (content, level, ruleset): (Option<String>, Option<i32>, Option<String>) =
        sqlx::query_as(&sql)
            .bind(id)
            .bind(campaign)
            .fetch_one(db)
            .await?;
    if ruleset.as_deref() != Some(crate::dnd2024::RULESET_ID) {
        return Ok(None);
    }
    content
        .map(|content| {
            let profile: crate::dnd2024::Profile = serde_json::from_str(&content)
                .map_err(|_| Error::invalid("Profil D&D 2024 illisible."))?;
            profile.validate()?;
            let derived = profile.derived(level);
            Ok(SheetProfile { profile, derived })
        })
        .transpose()
}

async fn save_profile(
    pool: &SqlitePool,
    campaign: &str,
    kind: Kind,
    id: &str,
    profile: crate::dnd2024::Profile,
) -> Result<()> {
    profile.validate()?;
    let payload = serde_json::to_string(&profile)
        .map_err(|_| Error::invalid("Profil D&D 2024 illisible."))?;
    let sql = format!(
        "UPDATE {table} SET {doc}=json_set({doc},'$.dnd2024V1',json(?)),updated_at_ms=?
        WHERE id=? AND campaign_id=? AND archived=0 AND EXISTS(
          SELECT 1 FROM campaigns WHERE id=? AND archived=0 AND ruleset_id=?
        )",
        table = kind.table(),
        doc = kind.document()
    );
    let result = sqlx::query(&sql)
        .bind(payload)
        .bind(contracts::now())
        .bind(id)
        .bind(campaign)
        .bind(campaign)
        .bind(crate::dnd2024::RULESET_ID)
        .execute(pool)
        .await?;
    if result.rows_affected() != 1 {
        return Err(Error::invalid(
            "Fiche absente ou campagne hors du référentiel D&D 2024.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn sheet_profile(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    kind: Kind,
    id: String,
) -> Result<Option<SheetProfile>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    let mut db = pool.acquire().await?;
    read_profile(&mut db, &campaign, kind, &id).await
}

#[tauri::command]
pub async fn sheet_save_profile(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    kind: Kind,
    id: String,
    profile: crate::dnd2024::Profile,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    save_profile(&pool, &campaign, kind, &id, profile).await
}

#[cfg(test)]
mod profile_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn profile_scoping_preservation_and_private_combat_snapshot() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("profiles.sqlite");
            let db = crate::database::open(&path).await.unwrap();
            let (campaign, session) = crate::test_support::workspace(&db).await;
            let sheet_id = Uuid::new_v4().to_string();
            let combat = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO characters(id,campaign_id,name,level,speed_m,hp_current,sheet_json,created_at_ms,updated_at_ms)
                VALUES(?,?,'PJ',5,9,7,'{\"traits\":\"ancien\"}',0,0)")
                .bind(&sheet_id).bind(&campaign).execute(&db).await.unwrap();
            let profile = || {
                serde_json::from_value(json!({"abilities":{"strength":9},"movementM":{"fly":6.0}}))
                    .unwrap()
            };
            assert!(
                save_profile(&db, &campaign, Kind::Character, &sheet_id, profile())
                    .await
                    .is_err()
            );
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(crate::dnd2024::RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            save_profile(&db, &campaign, Kind::Character, &sheet_id, profile())
                .await
                .unwrap();
            let invalid = serde_json::from_value(json!({"abilities":{"strength":0}})).unwrap();
            assert!(
                save_profile(&db, &campaign, Kind::Character, &sheet_id, invalid)
                    .await
                    .is_err()
            );
            sqlx::query("INSERT INTO combats(id,campaign_id,session_id,name,created_at_ms,updated_at_ms) VALUES(?,?,?,'C',0,0)")
                .bind(&combat).bind(&campaign).bind(&session).execute(&db).await.unwrap();
            let mut connection = db.acquire().await.unwrap();
            add_to_combat(&mut connection, &combat, Kind::Character, &sheet_id, None)
                .await
                .unwrap();
            drop(connection);
            let changed = serde_json::from_value(json!({"abilities":{"strength":17}})).unwrap();
            save_profile(&db, &campaign, Kind::Character, &sheet_id, changed)
                .await
                .unwrap();
            db.close().await;
            let db = crate::database::open(&path).await.unwrap();
            let snapshot: String = sqlx::query_scalar(
                "SELECT sheet_snapshot_json FROM combat_participants WHERE combat_id=?",
            )
            .bind(combat)
            .fetch_one(&db)
            .await
            .unwrap();
            let snapshot: serde_json::Value = serde_json::from_str(&snapshot).unwrap();
            assert_eq!(snapshot["dnd2024"]["derived"]["modifiers"]["strength"], -1);
            let mut connection = db.acquire().await.unwrap();
            let actual = get(&mut connection, &campaign, Kind::Character, &sheet_id)
                .await
                .unwrap();
            assert_eq!(
                (actual.hp_current, actual.speed_m, actual.traits.as_str()),
                (Some(7), Some(9.0), "ancien")
            );
            let profile = read_profile(&mut connection, &campaign, Kind::Character, &sheet_id)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(
                serde_json::to_value(profile).unwrap()["derived"]["modifiers"]["strength"],
                3
            );
        });
    }
}

#[derive(FromRow, Serialize)]
pub struct ItemDiscovery {
    id: String,
    name: String,
}

#[tauri::command]
pub async fn sheet_discoveries(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
) -> Result<Vec<ItemDiscovery>> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    Ok(sqlx::query_as(
        "SELECT d.id,coalesce(d.public_name,a.name) AS name FROM reveal_discoveries d
        JOIN assets a ON a.id=d.image_asset_id JOIN sessions s ON s.id=d.session_id
        WHERE d.campaign_id=? AND s.status='running' ORDER BY d.created_at_ms DESC,d.id",
    )
    .bind(campaign)
    .fetch_all(&*pool)
    .await?)
}

#[tauri::command]
pub async fn sheet_grant_discovery(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
    discovery: String,
    confirmed: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    for key in [&campaign, &id, &discovery] {
        contracts::id(key)?;
    }
    if !confirmed {
        return Err(Error::invalid("Confirmez l’attribution de la découverte."));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let name:String=sqlx::query_scalar("SELECT coalesce(d.public_name,a.name) FROM reveal_discoveries d
        JOIN assets a ON a.id=d.image_asset_id JOIN sessions s ON s.id=d.session_id WHERE d.id=? AND d.campaign_id=? AND s.status='running'")
        .bind(&discovery).bind(&campaign).fetch_one(&mut *tx).await?;
    let current = read_profile(&mut tx, &campaign, Kind::Character, &id).await?;
    let mut profile = match current {
        Some(current) => current.profile,
        None => serde_json::from_str("{}")
            .map_err(|_| Error::invalid("Profil de personnage invalide."))?,
    };
    profile.add_found_item(
        name.chars().take(120).collect(),
        format!("Découverte de session · {discovery}"),
    )?;
    let profile =
        serde_json::to_string(&profile).map_err(|_| Error::invalid("Profil illisible."))?;
    let changed=sqlx::query("UPDATE characters SET sheet_json=json_set(sheet_json,'$.dnd2024V1',json(?)),updated_at_ms=? 
        WHERE id=? AND campaign_id=? AND archived=0 AND EXISTS(SELECT 1 FROM campaigns WHERE id=? AND archived=0 AND ruleset_id=?)")
        .bind(profile).bind(contracts::now()).bind(&id).bind(&campaign).bind(&campaign).bind(crate::dnd2024::RULESET_ID)
        .execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(Error::invalid(
            "Le personnage doit appartenir à la campagne D&D 2024.",
        ));
    }
    tx.commit().await?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RestRequest {
    long: bool,
    eligible: bool,
    rolls: std::collections::BTreeMap<String, Vec<u8>>,
    expected: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestPlan {
    fingerprint: String,
    hp: i32,
    changes: Vec<String>,
}

#[tauri::command]
pub async fn sheet_rest(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
    request: RestRequest,
) -> Result<RestPlan> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    execute_rest(&pool, &campaign, &id, request).await
}

async fn execute_rest(
    pool: &SqlitePool,
    campaign: &str,
    id: &str,
    request: RestRequest,
) -> Result<RestPlan> {
    use sha2::{Digest, Sha256};
    if !request.eligible || (request.long && !request.rolls.is_empty()) {
        return Err(Error::invalid(
            "Confirmez l’éligibilité du repos et réservez les dés de vie au repos court.",
        ));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (hp,max,document):(Option<i32>,Option<i32>,String)=sqlx::query_as("SELECT p.hp_current,p.hp_max,p.sheet_json FROM characters p
        JOIN campaigns c ON c.id=p.campaign_id WHERE p.id=? AND c.id=? AND c.ruleset_id=? AND p.archived=0 AND c.archived=0
        AND NOT EXISTS(SELECT 1 FROM combat_participants b JOIN combats f ON f.id=b.combat_id JOIN sessions s ON s.id=f.session_id
            WHERE b.character_id=p.id AND f.status IN ('preparing','running') AND s.status='running')")
        .bind(id).bind(campaign).bind(crate::dnd2024::RULESET_ID).fetch_optional(&mut *tx).await?
        .ok_or_else(||Error::invalid("Terminez ou suspendez le combat actif avant le repos de ce PJ."))?;
    let (hp, max) = hp
        .zip(max)
        .filter(|(hp, max)| *hp > 0 && *max > 0)
        .ok_or_else(|| Error::invalid("Le repos exige au moins 1 PV et un maximum renseigné."))?;
    let stamp = serde_json::to_string(&(hp, max, &document, request.long, &request.rolls))
        .map_err(|_| Error::invalid("Aperçu de repos illisible."))?;
    let fingerprint = format!("{:x}", Sha256::digest(stamp.as_bytes()));
    if request
        .expected
        .as_ref()
        .is_some_and(|expected| expected != &fingerprint)
    {
        return Err(Error::invalid(
            "La fiche ou le repos a changé. Refaites la prévisualisation.",
        ));
    }
    let current = read_profile(&mut tx, campaign, Kind::Character, id).await?;
    let mut profile = match current {
        Some(current) => current.profile,
        None => serde_json::from_str("{}")
            .map_err(|_| Error::invalid("Profil de personnage invalide."))?,
    };
    let recovery = profile.spend_hit_dice(request.rolls)?;
    let preview = crate::dnd2024::preview_rest(profile, request.long)?;
    let next_hp = if request.long {
        hp.max(max)
    } else {
        hp.saturating_add(recovery).min(max).max(hp)
    };
    let mut changes = preview.changes;
    changes.push(format!("PV · {hp} → {next_hp}"));
    if request.expected.is_some() {
        let data = serde_json::to_string(&preview.profile)
            .map_err(|_| Error::invalid("Profil de repos illisible."))?;
        sqlx::query("UPDATE characters SET hp_current=?,sheet_json=json_set(sheet_json,'$.dnd2024V1',json(?)),updated_at_ms=? WHERE id=? AND campaign_id=?")
            .bind(next_hp).bind(data).bind(contracts::now()).bind(id).bind(campaign).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(RestPlan {
        fingerprint,
        hp: next_hp,
        changes,
    })
}

#[cfg(test)]
mod rest_tests {
    use super::*;
    #[test]
    fn short_rest_spends_physical_dice_only_after_confirmation() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("rest.sqlite"))
                .await
                .unwrap();
            let (campaign, _) = crate::test_support::workspace(&db).await;
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(crate::dnd2024::RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            let id = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO characters(id,campaign_id,name,hp_current,hp_max,sheet_json,created_at_ms,updated_at_ms)
                VALUES(?,?,'PJ',3,20,'{\"dnd2024V1\":{\"abilities\":{\"constitution\":14},\"identity\":{\"classes\":[{\"name\":\"Guerrier\",\"level\":2,\"hitDie\":10,\"hitDiceUsed\":0}]}}}',0,0)")
                .bind(&id).bind(&campaign).execute(&db).await.unwrap();
            let request = |expected| RestRequest {
                long: false,
                eligible: true,
                rolls: [("Guerrier".into(), vec![4, 5])].into(),
                expected,
            };
            let preview = execute_rest(&db, &campaign, &id, request(None))
                .await
                .unwrap();
            assert_eq!(preview.hp, 16);
            let before: i32 = sqlx::query_scalar("SELECT hp_current FROM characters WHERE id=?")
                .bind(&id)
                .fetch_one(&db)
                .await
                .unwrap();
            assert_eq!(before, 3);
            execute_rest(
                &db,
                &campaign,
                &id,
                request(Some(preview.fingerprint.clone())),
            )
            .await
            .unwrap();
            assert!(
                execute_rest(&db, &campaign, &id, request(Some(preview.fingerprint)))
                    .await
                    .is_err()
            );
            let (hp,used):(i32,i32)=sqlx::query_as("SELECT hp_current,json_extract(sheet_json,'$.dnd2024V1.identity.classes[0].hitDiceUsed') FROM characters WHERE id=?")
                .bind(id).fetch_one(&db).await.unwrap();
            assert_eq!((hp, used), (16, 2));
        });
    }
}
