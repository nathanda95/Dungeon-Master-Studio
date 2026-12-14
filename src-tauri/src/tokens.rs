use crate::{
    contracts::{self, Error, Result},
    maps, projection,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use tauri::{AppHandle, State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub id: String,
    pub image_asset_id: Option<String>,
    name: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    rotation_deg: f64,
    is_public: bool,
    locked: bool,
    marker: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicToken {
    pub id: String,
    #[serde(skip)]
    pub(crate) image_asset_id: Option<String>,
    has_image: bool,
    image_revision: Option<String>,
    name: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    rotation_deg: f64,
    marker: Option<String>,
}

impl From<Token> for PublicToken {
    fn from(t: Token) -> Self {
        Self {
            id: t.id,
            has_image: t.image_asset_id.is_some(),
            image_revision: t
                .image_asset_id
                .as_ref()
                .map(|id| format!("{:x}", Sha256::digest(id.as_bytes()))),
            image_asset_id: t.image_asset_id,
            name: t.name,
            x: t.x,
            y: t.y,
            width: t.width,
            height: t.height,
            rotation_deg: t.rotation_deg,
            marker: t.marker,
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct Annotation {
    id: String,
    x: f64,
    y: f64,
    text: String,
}

#[derive(FromRow)]
struct Scope {
    id: String,
    grid_json: String,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Edit {
    Save {
        id: Option<String>,
        name: String,
        image_asset_id: Option<String>,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        rotation: f64,
        snap: bool,
        public: bool,
        locked: bool,
        marker: String,
    },
    Move {
        id: String,
        x: f64,
        y: f64,
        snap: bool,
    },
    Remove {
        id: String,
    },
    Annotate {
        id: Option<String>,
        x: f64,
        y: f64,
        text: String,
    },
    RemoveAnnotation {
        id: String,
    },
}

#[derive(Serialize)]
pub struct PrivateLayer {
    tokens: Vec<Token>,
    annotations: Vec<Annotation>,
}

const TOKEN_QUERY: &str =
    "SELECT id,image_asset_id,name,x,y,width,height,rotation_deg,is_public,locked,
    json_extract(style_json,'$.marker') AS marker FROM tokens WHERE map_instance_id=?";

async fn scope(pool: &SqlitePool, scene: &str) -> Result<Scope> {
    contracts::id(scene)?;
    Ok(sqlx::query_as("SELECT m.id,m.grid_json,CAST(af.width_px AS REAL) AS width,CAST(af.height_px AS REAL) AS height
        FROM map_instances m JOIN sessions s ON s.id=m.session_id JOIN assets a ON a.id=m.image_asset_id
        JOIN asset_files af ON af.sha256=a.file_hash WHERE s.status='running' AND m.scene_id=?")
        .bind(scene).fetch_one(pool).await?)
}

pub async fn public_tokens(db: &mut sqlx::SqliteConnection, map: &str) -> Result<Vec<PublicToken>> {
    let list: Vec<Token> = sqlx::query_as(&format!(
        "{TOKEN_QUERY} AND is_public=1 ORDER BY z_index,created_at_ms,id"
    ))
    .bind(map)
    .fetch_all(db)
    .await?;
    Ok(list.into_iter().map(PublicToken::from).collect())
}

async fn private_layer(pool: &SqlitePool, map: &str) -> Result<PrivateLayer> {
    let mut tx = pool.begin().await?;
    let tokens = sqlx::query_as(&format!("{TOKEN_QUERY} ORDER BY z_index,created_at_ms,id"))
        .bind(map)
        .fetch_all(&mut *tx)
        .await?;
    let annotations = sqlx::query_as("SELECT id,CAST(json_extract(geometry_json,'$.x') AS REAL) AS x,
        CAST(json_extract(geometry_json,'$.y') AS REAL) AS y,private_text AS text FROM map_annotations
        WHERE map_instance_id=? AND kind='secret' AND private_text IS NOT NULL AND json_type(geometry_json,'$.x') IN ('real','integer')
        AND json_type(geometry_json,'$.y') IN ('real','integer') ORDER BY created_at_ms,id")
        .bind(map).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    Ok(PrivateLayer {
        tokens,
        annotations,
    })
}

fn position(map: &Scope, x: f64, y: f64, snap: bool) -> Result<(f64, f64)> {
    if !(0.0..=map.width).contains(&x) || !(0.0..=map.height).contains(&y) {
        return Err(Error::invalid("Position hors de la carte."));
    }
    if let Some(grid) = maps::decode_grid(&map.grid_json)?.filter(|_| snap) {
        let (x, y) = grid.snapped(x, y);
        return Ok((x.clamp(0.0, map.width), y.clamp(0.0, map.height)));
    }
    Ok((x, y))
}

#[tauri::command]
pub async fn map_tokens(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene_id: String,
) -> Result<PrivateLayer> {
    contracts::gm(&window)?;
    let map = scope(&pool, &scene_id).await?;
    private_layer(&pool, &map.id).await
}

pub(crate) async fn apply(pool: &SqlitePool, scene_id: &str, edit: Edit) -> Result<PrivateLayer> {
    let map = scope(pool, scene_id).await?;
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let active: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM map_instances m JOIN sessions s ON s.id=m.session_id WHERE m.id=? AND s.status='running')")
        .bind(&map.id).fetch_one(&mut *tx).await?;
    if !active {
        return Err(Error::invalid("La session a changé."));
    }
    let affected = match edit {
        Edit::Save {
            id,
            name,
            image_asset_id,
            x,
            y,
            width,
            height,
            rotation,
            snap,
            public,
            locked,
            marker,
        } => {
            let name = contracts::text(&name, 120, true)?;
            let marker = contracts::text(&marker, 32, false)?;
            if !(1.0..=8192.0).contains(&width)
                || !(1.0..=8192.0).contains(&height)
                || !(-180.0..=180.0).contains(&rotation)
            {
                return Err(Error::invalid("Dimensions ou rotation de jeton invalides."));
            }
            if let Some(asset_id) = &image_asset_id {
                contracts::id(asset_id)?;
                let valid: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM assets a JOIN asset_files f ON f.sha256=a.file_hash
                    WHERE a.id=? AND a.archived=0 AND f.mime_type LIKE 'image/%')").bind(asset_id).fetch_one(&mut *tx).await?;
                if !valid {
                    return Err(Error::invalid("Choisis un média image."));
                }
            }
            let (x, y) = position(&map, x, y, snap)?;
            if let Some(id) = id {
                contracts::id(&id)?;
                sqlx::query("UPDATE tokens SET name=?,image_asset_id=?,x=?,y=?,width=?,height=?,rotation_deg=?,is_public=?,locked=?,
                    style_json=json_set(style_json,'$.marker',?),updated_at_ms=? WHERE id=? AND map_instance_id=?")
                    .bind(name).bind(image_asset_id).bind(x).bind(y).bind(width).bind(height).bind(rotation)
                    .bind(public).bind(locked).bind(marker).bind(now).bind(id).bind(&map.id).execute(&mut *tx).await?
            } else {
                sqlx::query("INSERT INTO tokens(id,campaign_id,session_id,map_instance_id,name,image_asset_id,x,y,width,height,rotation_deg,is_public,locked,style_json,created_at_ms,updated_at_ms)
                    SELECT ?,campaign_id,session_id,id,?,?,?,?,?,?,?,?,?,json_object('marker',?),?,? FROM map_instances WHERE id=?")
                    .bind(Uuid::new_v4().to_string()).bind(name).bind(image_asset_id).bind(x).bind(y).bind(width).bind(height).bind(rotation)
                    .bind(public).bind(locked).bind(marker).bind(now).bind(now).bind(&map.id).execute(&mut *tx).await?
            }
        }
        Edit::Move { id, x, y, snap } => {
            contracts::id(&id)?;
            let (x, y) = position(&map, x, y, snap)?;
            sqlx::query("UPDATE tokens SET x=?,y=?,updated_at_ms=? WHERE id=? AND map_instance_id=? AND locked=0")
                .bind(x).bind(y).bind(now).bind(id).bind(&map.id).execute(&mut *tx).await?
        }
        Edit::Remove { id } => {
            contracts::id(&id)?;
            sqlx::query("UPDATE combat_participants SET token_id=NULL,updated_at_ms=? WHERE token_id=?
                AND EXISTS(SELECT 1 FROM tokens WHERE tokens.id=combat_participants.token_id AND map_instance_id=?)")
                .bind(now).bind(&id).bind(&map.id).execute(&mut *tx).await?;
            sqlx::query("DELETE FROM tokens WHERE id=? AND map_instance_id=?")
                .bind(id)
                .bind(&map.id)
                .execute(&mut *tx)
                .await?
        }
        Edit::Annotate { id, x, y, text } => {
            let (x, y) = position(&map, x, y, false)?;
            let text = contracts::text(&text, 2000, true)?;
            if let Some(id) = id {
                contracts::id(&id)?;
                sqlx::query("UPDATE map_annotations SET geometry_json=json_object('x',?,'y',?),private_text=?,updated_at_ms=?
                    WHERE id=? AND map_instance_id=? AND kind='secret'")
                    .bind(x).bind(y).bind(text).bind(now).bind(id).bind(&map.id).execute(&mut *tx).await?
            } else {
                sqlx::query("INSERT INTO map_annotations(id,campaign_id,session_id,map_instance_id,kind,geometry_json,private_text,created_at_ms,updated_at_ms)
                    SELECT ?,campaign_id,session_id,id,'secret',json_object('x',?,'y',?),?,?,? FROM map_instances WHERE id=?")
                    .bind(Uuid::new_v4().to_string()).bind(x).bind(y).bind(text).bind(now).bind(now).bind(&map.id).execute(&mut *tx).await?
            }
        }
        Edit::RemoveAnnotation { id } => {
            contracts::id(&id)?;
            sqlx::query(
                "DELETE FROM map_annotations WHERE id=? AND map_instance_id=? AND kind='secret'",
            )
            .bind(id)
            .bind(&map.id)
            .execute(&mut *tx)
            .await?
        }
    };
    if affected.rows_affected() != 1 {
        return Err(Error::invalid(
            "Élément introuvable, verrouillé ou hors de la carte.",
        ));
    }
    sqlx::query("UPDATE map_instances SET updated_at_ms=max(updated_at_ms+1,?) WHERE id=?")
        .bind(now)
        .bind(&map.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    private_layer(pool, &map.id).await
}

#[tauri::command]
pub async fn edit_map_token(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    scene_id: String,
    edit: Edit,
) -> Result<PrivateLayer> {
    contracts::gm(&window)?;
    let layer = apply(&pool, &scene_id, edit).await?;
    projection::refresh_map(&app, &pool, &scene_id).await;
    Ok(layer)
}
