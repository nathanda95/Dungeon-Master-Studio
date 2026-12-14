use crate::{
    contracts::{self, Error, Result},
    projection,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{AppHandle, State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Camera {
    pub center_x: f64,
    pub center_y: f64,
    pub zoom: f64,
    pub rotation_deg: f64,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Grid {
    size_px: f64,
    meters: f64,
    offset_x: f64,
    offset_y: f64,
    show_gm: bool,
    show_player: bool,
}

impl Grid {
    fn validate(self) -> Result<()> {
        if (8.0..=8192.0).contains(&self.size_px)
            && (0.01..=1000.0).contains(&self.meters)
            && (-8192.0..=8192.0).contains(&self.offset_x)
            && (-8192.0..=8192.0).contains(&self.offset_y)
        {
            Ok(())
        } else {
            Err(Error::invalid("La calibration de grille est hors limites."))
        }
    }

    pub(crate) fn snapped(self, x: f64, y: f64) -> (f64, f64) {
        let center = |value: f64, offset: f64| {
            let origin = offset + self.size_px / 2.0;
            origin + ((value - origin) / self.size_px).round() * self.size_px
        };
        (center(x, self.offset_x), center(y, self.offset_y))
    }
}

pub(crate) fn decode_grid(json: &str) -> Result<Option<Grid>> {
    if json == "{}" {
        return Ok(None);
    }
    let grid: Grid = serde_json::from_str(json).map_err(|_| bad_map())?;
    grid.validate()?;
    Ok(Some(grid))
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    mode: String,
    shape: String,
    points: Vec<[f64; 2]>,
    radius: Option<f64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    updated_at_ms: i64,
    width: u32,
    height: u32,
    camera: Camera,
    grid: Option<Grid>,
    #[serde(skip)]
    tokens: Vec<crate::tokens::PublicToken>,
    fog_ops: Vec<Stroke>,
    cursor: i64,
    count: i64,
    fog_enabled: bool,
    fog_base: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicView {
    width: u32,
    height: u32,
    camera: Camera,
    grid: Option<PublicGrid>,
    pub(crate) tokens: Vec<crate::tokens::PublicToken>,
    fog_ops: Vec<Stroke>,
    fog_enabled: bool,
    fog_base: String,
    #[serde(skip)]
    pub(crate) updated_at_ms: i64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PublicGrid {
    size_px: f64,
    offset_x: f64,
    offset_y: f64,
}

impl From<View> for PublicView {
    fn from(view: View) -> Self {
        Self {
            width: view.width,
            height: view.height,
            camera: view.camera,
            grid: view.grid.map(|grid| PublicGrid {
                size_px: grid.size_px,
                offset_x: grid.offset_x,
                offset_y: grid.offset_y,
            }),
            tokens: view.tokens,
            fog_ops: view.fog_ops,
            fog_enabled: view.fog_enabled,
            fog_base: view.fog_base,
            updated_at_ms: view.updated_at_ms,
        }
    }
}

#[derive(FromRow)]
struct MapRow {
    id: String,
    campaign_id: String,
    session_id: String,
    gm_camera_json: String,
    public_camera_json: String,
    grid_json: String,
    fog_cursor: i64,
    fog_enabled: bool,
    fog_base: String,
    updated_at_ms: i64,
    width: u32,
    height: u32,
}

const MAP: &str = "SELECT m.id,m.campaign_id,m.session_id,m.gm_camera_json,m.public_camera_json,m.grid_json,m.fog_cursor,m.fog_enabled,m.fog_base,m.updated_at_ms,
    f.width_px AS width,f.height_px AS height FROM map_instances m
    JOIN assets a ON a.id=m.image_asset_id JOIN asset_files f ON f.sha256=a.file_hash
    JOIN sessions s ON s.id=m.session_id WHERE m.scene_id=? AND s.status='running'";

fn bad_map() -> Error {
    Error::invalid("Carte, caméra ou brouillard invalide.")
}

fn validate_camera(camera: Camera, width: u32, height: u32) -> Result<()> {
    if (0.0..=f64::from(width)).contains(&camera.center_x)
        && (0.0..=f64::from(height)).contains(&camera.center_y)
        && (0.125..=16.0).contains(&camera.zoom)
        && (-180.0..=180.0).contains(&camera.rotation_deg)
    {
        Ok(())
    } else {
        Err(bad_map())
    }
}

fn validate_stroke(stroke: &Stroke, width: u32, height: u32) -> Result<()> {
    let points = &stroke.points;
    let coordinates_ok = points.len() <= 4096
        && points.iter().all(|[x, y]| {
            (0.0..=f64::from(width)).contains(x) && (0.0..=f64::from(height)).contains(y)
        });
    let geometry_ok = match stroke.shape.as_str() {
        "brush" => !points.is_empty() && stroke.radius.is_some_and(|r| (0.5..=1024.0).contains(&r)),
        "rectangle" => {
            stroke.radius.is_none()
                && points.len() == 2
                && points[0][0] != points[1][0]
                && points[0][1] != points[1][1]
        }
        "polygon" => {
            stroke.radius.is_none() && points.len() >= 3 && polygon_area(points).abs() >= 1.0
        }
        "all" => stroke.radius.is_none() && points.is_empty(),
        _ => false,
    };
    if coordinates_ok && geometry_ok && matches!(stroke.mode.as_str(), "hide" | "reveal") {
        Ok(())
    } else {
        Err(bad_map())
    }
}

fn polygon_area(points: &[[f64; 2]]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|([x, y], [nx, ny])| x * ny - nx * y)
        .sum::<f64>()
        / 2.0
}

pub async fn view(pool: &SqlitePool, scene_id: &str, public: bool) -> Result<View> {
    let mut tx = pool.begin().await?;
    let map: MapRow = sqlx::query_as(MAP)
        .bind(scene_id)
        .fetch_one(&mut *tx)
        .await?;
    if !(1..=8192).contains(&map.width) || !(1..=8192).contains(&map.height) {
        return Err(bad_map());
    }
    let camera_json = if public {
        &map.public_camera_json
    } else {
        &map.gm_camera_json
    };
    let camera = if camera_json == "{}" {
        Camera {
            center_x: f64::from(map.width) / 2.0,
            center_y: f64::from(map.height) / 2.0,
            zoom: 1.0,
            rotation_deg: 0.0,
        }
    } else {
        serde_json::from_str(camera_json).map_err(|_| bad_map())?
    };
    validate_camera(camera, map.width, map.height)?;
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM fog_operations WHERE map_instance_id=?")
            .bind(&map.id)
            .fetch_one(&mut *tx)
            .await?;
    if !(0..=count).contains(&map.fog_cursor) {
        return Err(bad_map());
    }
    let rows: Vec<(i64, String, String, String, Option<f64>)> = sqlx::query_as(
        "SELECT sequence,mode,shape,points_json,brush_radius FROM fog_operations WHERE map_instance_id=? AND sequence<=? ORDER BY sequence")
        .bind(&map.id).bind(map.fog_cursor).fetch_all(&mut *tx).await?;
    let tokens = if public {
        crate::tokens::public_tokens(&mut tx, &map.id).await?
    } else {
        Vec::new()
    };
    tx.commit().await?;
    let mut fog_ops = Vec::new();
    for (index, (sequence, mode, shape, points, radius)) in rows.into_iter().enumerate() {
        if sequence != (index + 1) as i64 {
            return Err(bad_map());
        }
        let item = Stroke {
            mode,
            shape,
            points: serde_json::from_str(&points).map_err(|_| bad_map())?,
            radius,
        };
        validate_stroke(&item, map.width, map.height)?;
        fog_ops.push(item);
    }
    if fog_ops.len() as i64 != map.fog_cursor {
        return Err(bad_map());
    }
    let grid = decode_grid(&map.grid_json)?.filter(|grid| !public || grid.show_player);
    Ok(View {
        width: map.width,
        height: map.height,
        camera,
        grid,
        tokens,
        fog_ops,
        cursor: map.fog_cursor,
        count,
        fog_enabled: map.fog_enabled,
        fog_base: map.fog_base,
        updated_at_ms: map.updated_at_ms,
    })
}

#[tauri::command]
pub async fn map_grid(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene_id: String,
    grid: Option<Grid>,
) -> Result<View> {
    contracts::gm(&window)?;
    contracts::id(&scene_id)?;
    if let Some(grid) = grid {
        grid.validate()?;
    }
    let encoded = grid
        .map(|grid| serde_json::to_string(&grid))
        .transpose()
        .map_err(|_| bad_map())?
        .unwrap_or_else(|| "{}".into());
    let changed = sqlx::query(
        "UPDATE map_instances SET grid_json=?,updated_at_ms=max(updated_at_ms+1,?)
        WHERE scene_id=? AND session_id=(SELECT id FROM sessions WHERE status='running')",
    )
    .bind(encoded)
    .bind(contracts::now())
    .bind(&scene_id)
    .execute(&*pool)
    .await?;
    if changed.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    view(&pool, &scene_id, false).await
}

#[tauri::command]
pub async fn map_view(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    scene_id: String,
) -> Result<View> {
    contracts::gm(&window)?;
    contracts::id(&scene_id)?;
    view(&pool, &scene_id, false).await
}

#[tauri::command]
pub async fn map_camera(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    scene_id: String,
    camera: Camera,
    send: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&scene_id)?;
    let map: MapRow = sqlx::query_as(MAP)
        .bind(&scene_id)
        .fetch_one(&*pool)
        .await?;
    validate_camera(camera, map.width, map.height)?;
    let json = serde_json::to_string(&camera).map_err(|_| bad_map())?;
    sqlx::query("UPDATE map_instances SET gm_camera_json=?,public_camera_json=CASE WHEN ? THEN ? ELSE public_camera_json END, updated_at_ms=MAX(updated_at_ms+1,?) WHERE id=?")
        .bind(&json).bind(send).bind(&json).bind(contracts::now()).bind(map.id).execute(&*pool).await?;
    if send {
        projection::refresh_map(&app, &pool, &scene_id).await;
    }
    Ok(())
}

#[tauri::command]
pub async fn map_fog(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    scene_id: String,
    edit: FogEdit,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&scene_id)?;
    edit_fog(&pool, &scene_id, edit, projection::is_live(&app, &scene_id)).await?;
    projection::refresh_map(&app, &pool, &scene_id).await;
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub enum FogEdit {
    Add { stroke: Stroke, confirmed: bool },
    Undo,
    Redo,
}

async fn edit_fog(pool: &SqlitePool, scene: &str, edit: FogEdit, live: bool) -> Result<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let map: MapRow = sqlx::query_as(MAP).bind(scene).fetch_one(&mut *tx).await?;
    let highest: Option<i64> =
        sqlx::query_scalar("SELECT max(sequence) FROM fog_operations WHERE map_instance_id=?")
            .bind(&map.id)
            .fetch_one(&mut *tx)
            .await?;
    let highest = highest.unwrap_or(0);
    let current = map.fog_cursor;
    if !(0..=highest).contains(&current) {
        return Err(bad_map());
    }
    let next = match edit {
        FogEdit::Undo => (current - 1).max(0),
        FogEdit::Redo => (current + 1).min(highest),
        FogEdit::Add { stroke, confirmed } => {
            validate_stroke(&stroke, map.width, map.height)?;
            if stroke.shape == "all" && live && !confirmed {
                return Err(Error::new(
                    "confirmationRequired",
                    "Confirmez l’action sur toute la carte diffusée.",
                ));
            }
            sqlx::query("DELETE FROM fog_operations WHERE map_instance_id=? AND sequence>?")
                .bind(&map.id)
                .bind(current)
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO fog_operations(id,campaign_id,session_id,map_instance_id,sequence,mode,shape,points_json,brush_radius,created_at_ms) VALUES(?,?,?,?,?,?,?,?,?,?)")
                .bind(Uuid::new_v4().to_string()).bind(map.campaign_id).bind(map.session_id).bind(&map.id)
                .bind(current + 1).bind(stroke.mode).bind(stroke.shape).bind(serde_json::to_string(&stroke.points).map_err(|_| bad_map())?)
                .bind(stroke.radius).bind(contracts::now()).execute(&mut *tx).await?;
            current + 1
        }
    };
    sqlx::query("UPDATE map_instances SET fog_cursor=?,fog_enabled=1,updated_at_ms=MAX(updated_at_ms+1,?) WHERE id=?")
        .bind(next).bind(contracts::now()).bind(map.id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_geometry_is_rejected() {
        let mut stroke = Stroke {
            mode: "reveal".into(),
            shape: "polygon".into(),
            points: vec![[0., 0.], [8., 8.], [20., 20.]],
            radius: None,
        };
        assert!(validate_stroke(&stroke, 100, 100).is_err());
        stroke.points[0][0] = 9.;
        assert!(validate_stroke(&stroke, 100, 100).is_ok());
        stroke.points[0][0] = f64::NAN;
        assert!(validate_stroke(&stroke, 100, 100).is_err());
    }

    #[test]
    fn history_replays_and_new_edit_truncates_redo() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("fog.sqlite");
            let pool = crate::database::open(&path).await.unwrap();
            let hash = "b".repeat(64);
            sqlx::query("INSERT INTO asset_files(sha256,relative_path,mime_type,byte_size,width_px,height_px,created_at_ms) VALUES(?,'map.png','image/png',0,1024,1024,0)")
                .bind(&hash).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO assets(id,file_hash,name,created_at_ms,updated_at_ms) VALUES('a',?,'Plan',0,0)").bind(hash).execute(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('c','C',0,0)",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query("INSERT INTO sessions(id,campaign_id,title,status,created_at_ms,updated_at_ms) VALUES('s','c','S','running',0,0)").execute(&pool).await.unwrap();
            for (index, scene) in ["a", "b"].into_iter().enumerate() {
                sqlx::query("INSERT INTO session_scenes(id,campaign_id,session_id,name,kind,sort_order,created_at_ms,updated_at_ms) VALUES(?,'c','s','Plan','map',?,0,0)")
                    .bind(scene).bind(index as i64).execute(&pool).await.unwrap();
                sqlx::query("INSERT INTO map_instances(id,campaign_id,session_id,scene_id,image_asset_id,created_at_ms,updated_at_ms) VALUES(?,'c','s',?,'a',0,0)")
                    .bind(scene).bind(scene).execute(&pool).await.unwrap();
            }
            let all = FogEdit::Add {
                stroke: Stroke {
                    mode: "reveal".into(),
                    shape: "all".into(),
                    points: vec![],
                    radius: None,
                },
                confirmed: false,
            };
            assert!(edit_fog(&pool, "a", all, true).await.is_err());
            let brush = |x| FogEdit::Add {
                stroke: Stroke {
                    mode: "reveal".into(),
                    shape: "brush".into(),
                    points: vec![[x, 20.]],
                    radius: Some(12.),
                },
                confirmed: false,
            };
            edit_fog(&pool, "a", brush(20.), false).await.unwrap();
            edit_fog(&pool, "a", brush(100.), false).await.unwrap();
            edit_fog(&pool, "a", FogEdit::Undo, false).await.unwrap();
            edit_fog(&pool, "a", brush(200.), false).await.unwrap();
            edit_fog(&pool, "a", FogEdit::Redo, false).await.unwrap();
            pool.close().await;
            let reopened = crate::database::open(&path).await.unwrap();
            let a = view(&reopened, "a", true).await.unwrap();
            assert_eq!(a.cursor, 2);
            assert_eq!(a.fog_ops[1].points, [[200., 20.]]);
            assert!(view(&reopened, "b", false)
                .await
                .unwrap()
                .fog_ops
                .is_empty());
            let public = serde_json::to_value(PublicView::from(a)).unwrap();
            assert!(public.get("count").is_none());
            assert!(public.get("updatedAtMs").is_none());
        });
    }
}
