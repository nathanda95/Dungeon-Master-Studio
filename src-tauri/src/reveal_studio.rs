use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Style {
    #[default]
    Raw,
    Shadow,
    Frame,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Animation {
    #[default]
    Drop,
    Instant,
    Fade,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub rotation: f64,
}

impl Placement {
    pub fn valid(self) -> Result<Self> {
        if (0.0..=1.0).contains(&self.x)
            && (0.0..=1.0).contains(&self.y)
            && (0.05..=1.5).contains(&self.size)
            && (-180.0..=180.0).contains(&self.rotation)
        {
            Ok(self)
        } else {
            Err(Error::invalid(
                "Position, taille ou rotation de découverte invalide.",
            ))
        }
    }
}

fn bounded(value: Option<i64>, low: i64, high: i64) -> Result<Option<i64>> {
    if value.is_some_and(|value| !(low..=high).contains(&value)) {
        return Err(Error::invalid("Durée hors limites."));
    }
    Ok(value)
}

fn optional_text(value: &str, max: usize) -> Result<Option<&str>> {
    let value = contracts::text(value, max, false)?;
    Ok((!value.is_empty()).then_some(value))
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Definition {
    pub id: String,
    internal_name: String,
    pub image_asset_id: String,
    pub sound_asset_id: Option<String>,
    pub public_name: Option<String>,
    pub public_description: Option<String>,
    pub title: Option<String>,
    private_notes: String,
    #[serde(serialize_with = "decoded_style")]
    pub style: String,
    #[serde(serialize_with = "decoded_animation")]
    pub animation: String,
    pub duration_ms: Option<i64>,
    pub title_ms: i64,
}

pub fn decode_style(value: &str) -> Style {
    serde_json::from_value(
        serde_json::from_str::<serde_json::Value>(value).unwrap_or_default()["kind"].clone(),
    )
    .unwrap_or_default()
}

pub fn decode_animation(value: &str) -> Animation {
    serde_json::from_value(
        serde_json::from_str::<serde_json::Value>(value).unwrap_or_default()["kind"].clone(),
    )
    .unwrap_or_default()
}

fn decoded_style<S: serde::Serializer>(
    value: &str,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    decode_style(value).serialize(serializer)
}

fn decoded_animation<S: serde::Serializer>(
    value: &str,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    decode_animation(value).serialize(serializer)
}

const DEFINITIONS: &str = "SELECT d.id,d.internal_name,d.image_asset_id,d.sound_asset_id,d.public_name,d.public_description,d.title,d.private_notes,
    d.style_json AS style,d.animation_json AS animation,d.duration_ms,coalesce(json_extract(d.animation_json,'$.titleMs'),3000) AS title_ms
    FROM reveal_definitions d WHERE d.campaign_id=?";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    id: Option<String>,
    internal_name: String,
    image_asset_id: String,
    sound_asset_id: Option<String>,
    public_name: String,
    public_description: String,
    title: String,
    private_notes: String,
    style: Style,
    animation: Animation,
    duration_ms: Option<i64>,
    title_ms: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupDraft {
    id: Option<String>,
    name: String,
    title: String,
    sound_asset_id: Option<String>,
    interval_ms: i64,
    title_ms: i64,
    definitions: Vec<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    name: String,
    pub title: Option<String>,
    pub sound_asset_id: Option<String>,
    pub interval_ms: i64,
    pub title_ms: i64,
    #[sqlx(skip)]
    pub definitions: Vec<String>,
}

const GROUPS: &str = "SELECT id,name,title,sound_asset_id,interval_ms,coalesce(json_extract(options_json,'$.titleMs'),3000) AS title_ms
    FROM reveal_groups WHERE campaign_id=? AND archived=0";

pub async fn group(db: &mut SqliteConnection, campaign: &str, id: &str) -> Result<Group> {
    let mut group: Group = sqlx::query_as(&format!("{GROUPS} AND id=?"))
        .bind(campaign)
        .bind(id)
        .fetch_one(&mut *db)
        .await?;
    group.definitions = group_members(db, &group.id).await?;
    Ok(group)
}

async fn group_members(db: &mut SqliteConnection, group: &str) -> Result<Vec<String>> {
    Ok(sqlx::query_scalar("SELECT i.definition_id FROM reveal_group_items i JOIN reveal_definitions d ON d.id=i.definition_id
        WHERE i.group_id=? AND d.archived=0 ORDER BY i.sort_order").bind(group).fetch_all(db).await?)
}

pub async fn definition(db: &mut SqliteConnection, campaign: &str, id: &str) -> Result<Definition> {
    Ok(
        sqlx::query_as(&format!("{DEFINITIONS} AND d.id=? AND d.archived=0"))
            .bind(campaign)
            .bind(id)
            .fetch_one(db)
            .await?,
    )
}

async fn validate_asset(
    db: &mut SqliteConnection,
    id: &str,
    image: bool,
) -> Result<(String, String)> {
    contracts::id(id)?;
    let (name,mime): (String,String) = sqlx::query_as("SELECT a.name,f.mime_type FROM assets a JOIN asset_files f ON f.sha256=a.file_hash
        WHERE a.id=? AND a.archived=0 AND (CASE WHEN ? THEN f.mime_type LIKE 'image/%' ELSE f.mime_type LIKE 'audio/%' AND f.byte_size<=4194304 END)")
        .bind(id).bind(image).fetch_one(db).await?;
    Ok((name, mime))
}

#[derive(Serialize)]
pub struct Catalog {
    definitions: Vec<Definition>,
    groups: Vec<Group>,
}

#[tauri::command]
pub async fn reveal_catalog(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
) -> Result<Catalog> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    let mut tx = pool.begin().await?;
    let definitions = sqlx::query_as(&format!(
        "{DEFINITIONS} AND d.archived=0 ORDER BY d.internal_name,d.id"
    ))
    .bind(&campaign)
    .fetch_all(&mut *tx)
    .await?;
    let mut groups: Vec<Group> = sqlx::query_as(&format!("{GROUPS} ORDER BY name,id"))
        .bind(campaign)
        .fetch_all(&mut *tx)
        .await?;
    for group in &mut groups {
        group.definitions = group_members(&mut tx, &group.id).await?;
    }
    tx.commit().await?;
    Ok(Catalog {
        definitions,
        groups,
    })
}

async fn save(pool: &SqlitePool, campaign: &str, draft: Draft) -> Result<String> {
    contracts::id(campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (asset_name, _) = validate_asset(&mut tx, &draft.image_asset_id, true).await?;
    if let Some(id) = &draft.sound_asset_id {
        validate_asset(&mut tx, id, false).await?;
    }
    let fallback_name: String = asset_name.chars().take(120).collect();
    let name = optional_text(&draft.internal_name, 120)?.unwrap_or(&fallback_name);
    let public = optional_text(&draft.public_name, 120)?;
    let description = optional_text(&draft.public_description, 500)?;
    let title = optional_text(&draft.title, 120)?;
    let notes = contracts::text(&draft.private_notes, 24000, false)?;
    let now = contracts::now();
    let duration = bounded(draft.duration_ms, 500, 3_600_000)?;
    bounded(Some(draft.title_ms), 500, 60000)?;
    let changed = sqlx::query("INSERT INTO reveal_definitions(id,campaign_id,internal_name,image_asset_id,sound_asset_id,public_name,
        public_description,title,private_notes,style_json,animation_json,duration_ms,created_at_ms,updated_at_ms)
        SELECT ?,id,?,?,?,?,?,?,?,?,?,?,?,? FROM campaigns WHERE id=? AND archived=0
        ON CONFLICT(id) DO UPDATE SET internal_name=excluded.internal_name,image_asset_id=excluded.image_asset_id,
        sound_asset_id=excluded.sound_asset_id,public_name=excluded.public_name,public_description=excluded.public_description,
        title=excluded.title,private_notes=excluded.private_notes,style_json=excluded.style_json,animation_json=excluded.animation_json,
        duration_ms=excluded.duration_ms,updated_at_ms=excluded.updated_at_ms
        WHERE reveal_definitions.campaign_id=excluded.campaign_id AND reveal_definitions.archived=0")
        .bind(&id).bind(name).bind(draft.image_asset_id).bind(draft.sound_asset_id).bind(public).bind(description).bind(title)
        .bind(notes).bind(serde_json::json!({"kind":draft.style}).to_string())
        .bind(serde_json::json!({"kind":draft.animation,"titleMs":draft.title_ms}).to_string())
        .bind(duration).bind(now).bind(now).bind(campaign).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn reveal_save(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    draft: Draft,
) -> Result<String> {
    contracts::gm(&window)?;
    save(&pool, &campaign, draft).await
}

#[tauri::command]
pub async fn reveal_save_group(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    draft: GroupDraft,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    if let Some(id) = &draft.id {
        contracts::id(id)?;
    }
    if draft.definitions.is_empty() || draft.definitions.len() > 60 {
        return Err(Error::invalid(
            "Choisis entre 1 et 60 images pour le groupe.",
        ));
    }
    bounded(Some(draft.interval_ms), 0, 10000)?;
    bounded(Some(draft.title_ms), 500, 60000)?;
    let name = contracts::text(&draft.name, 120, true)?;
    let title = optional_text(&draft.title, 120)?;
    let id = draft.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    if let Some(sound) = &draft.sound_asset_id {
        validate_asset(&mut tx, sound, false).await?;
    }
    let changed = sqlx::query("INSERT INTO reveal_groups(id,campaign_id,name,title,sound_asset_id,interval_ms,options_json,created_at_ms,updated_at_ms)
        SELECT ?,id,?,?,?,?,?,?,? FROM campaigns WHERE id=? AND archived=0
        ON CONFLICT(id) DO UPDATE SET name=excluded.name,title=excluded.title,sound_asset_id=excluded.sound_asset_id,
        interval_ms=excluded.interval_ms,options_json=excluded.options_json,updated_at_ms=excluded.updated_at_ms
        WHERE reveal_groups.campaign_id=excluded.campaign_id AND reveal_groups.archived=0")
        .bind(&id).bind(name).bind(title).bind(draft.sound_asset_id).bind(draft.interval_ms)
        .bind(serde_json::json!({"titleMs":draft.title_ms}).to_string()).bind(now).bind(now).bind(&campaign)
        .execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    sqlx::query("DELETE FROM reveal_group_items WHERE group_id=?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    for (index, definition_id) in draft.definitions.into_iter().enumerate() {
        contracts::id(&definition_id)?;
        definition(&mut tx, &campaign, &definition_id).await?;
        sqlx::query("INSERT INTO reveal_group_items(id,campaign_id,group_id,definition_id,sort_order) VALUES(?,?,?,?,?)")
            .bind(Uuid::new_v4().to_string()).bind(&campaign).bind(&id).bind(definition_id).bind(index as i64)
            .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn reveal_archive(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
    group: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    contracts::id(&id)?;
    let table = if group {
        "reveal_groups"
    } else {
        "reveal_definitions"
    };
    if sqlx::query(&format!(
        "UPDATE {table} SET archived=1,updated_at_ms=? WHERE id=? AND campaign_id=? AND archived=0"
    ))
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

#[derive(FromRow, Serialize)]
pub struct Link {
    id: String,
    group: bool,
}

#[tauri::command]
pub async fn reveal_scene_links(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene: String,
) -> Result<Vec<Link>> {
    contracts::gm(&window)?;
    contracts::id(&scene)?;
    let result = sqlx::query_as("SELECT coalesce(r.definition_id,r.group_id) AS id,r.group_id IS NOT NULL AS 'group'
        FROM session_scene_reveals r JOIN sessions s ON s.id=r.session_id WHERE r.scene_id=? AND s.status IN ('draft','ready','running','suspended')
        ORDER BY r.sort_order").bind(scene).fetch_all(&*pool).await?;
    Ok(result)
}

#[tauri::command]
pub async fn reveal_link_scene(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene: String,
    id: String,
    group: bool,
    linked: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&scene)?;
    contracts::id(&id)?;
    let (definition_id, group_id) = if group {
        (None, Some(id))
    } else {
        (Some(id), None)
    };
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (campaign,session): (String,String) = sqlx::query_as("SELECT p.campaign_id,p.session_id FROM session_scenes p
        JOIN sessions s ON s.id=p.session_id JOIN campaigns c ON c.id=p.campaign_id WHERE p.id=? AND c.archived=0
        AND s.status IN ('draft','ready','running','suspended')").bind(&scene).fetch_one(&mut *tx).await?;
    sqlx::query("DELETE FROM session_scene_reveals WHERE scene_id=? AND definition_id IS ? AND group_id IS ?")
        .bind(&scene).bind(&definition_id).bind(&group_id).execute(&mut *tx).await?;
    if linked {
        if let Some(id) = &definition_id {
            definition(&mut tx, &campaign, id).await?;
        }
        if let Some(id) = &group_id {
            self::group(&mut tx, &campaign, id).await?;
        }
        sqlx::query("INSERT INTO session_scene_reveals(id,campaign_id,session_id,scene_id,definition_id,group_id,sort_order)
            VALUES(?,?,?,?,?,?,(SELECT coalesce(max(sort_order)+1,0) FROM session_scene_reveals WHERE scene_id=?))")
            .bind(Uuid::new_v4().to_string()).bind(campaign).bind(session).bind(&scene).bind(definition_id).bind(group_id)
            .bind(&scene).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;

    #[test]
    fn image_only_preserves_private_notes_and_never_creates_a_discovery_during_preparation() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("reveals.sqlite"))
                .await
                .unwrap();
            let (campaign, _) = test_support::workspace(&db).await;
            let image = test_support::asset(&db, "image/png").await;
            let sound = test_support::asset(&db, "audio/wav").await;
            let draft = |id, image_asset_id, notes: &str| Draft {
                id,
                internal_name: String::new(),
                image_asset_id,
                sound_asset_id: None,
                public_name: String::new(),
                public_description: String::new(),
                title: String::new(),
                private_notes: notes.into(),
                style: Style::Raw,
                animation: Animation::Drop,
                title_ms: 3000,
                duration_ms: None,
            };
            let id = save(&db, &campaign, draft(None, image.clone(), "Privé"))
                .await
                .unwrap();
            assert!(
                save(&db, &campaign, draft(Some(id.clone()), sound, "Refusé"))
                    .await
                    .is_err()
            );
            let mut connection = db.acquire().await.unwrap();
            let item = definition(&mut connection, &campaign, &id).await.unwrap();
            assert_eq!(item.image_asset_id, image);
            assert_eq!(item.internal_name, "Média");
            assert_eq!(item.private_notes, "Privé");
            assert!(item.public_name.is_none());
            assert_eq!(decode_style(&item.style), Style::Raw);
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM reveal_discoveries")
                .fetch_one(&db)
                .await
                .unwrap();
            assert_eq!(count, 0);
        });
    }
}
