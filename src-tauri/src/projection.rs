use crate::{
    assets::{self, Media},
    combat::{self, PublicCombat, PublicOptions},
    contracts::{self, Error, Result},
    maps,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{ipc::Response, AppHandle, Emitter, EventTarget, Manager, State, WebviewWindow};
use uuid::Uuid;

#[path = "projection_reveals.rs"]
pub mod reveals;

const DELTA: &str = "dms-projection";
const SECURITY: &str = "dms-projection-black";

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    id: String,
    name: String,
    kind: String,
    image_asset_id: String,
}

#[derive(Clone)]
struct Live {
    token: String,
    scene: Scene,
    mime: String,
    image: Arc<[u8]>,
    map: Option<maps::PublicView>,
}

#[derive(Default)]
struct Workspace {
    prepared: Option<Scene>,
    live: Option<Arc<Live>>,
    published: Option<Arc<Live>>,
    combat: Option<(String, PublicOptions)>,
    combat_overlay: Option<PublicCombat>,
    reveals: reveals::Layer,
    session: Option<String>,
    frozen: bool,
    masked: bool,
    revision: u64,
    stream_id: u64,
}

#[derive(Default)]
pub struct Projection(Mutex<Workspace>);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    stream_id: u64,
    revision: u64,
    black: bool,
    image_mime: Option<String>,
    image_token: Option<String>,
    combat: Option<PublicCombat>,
    map: Option<maps::PublicView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    map_version: Option<i64>,
    reveals: Vec<reveals::PublicImage>,
    title: Option<reveals::Title>,
    frozen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    entrance: Option<reveals::Entrance>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    scene_fade: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GmProjection {
    campaign: Option<String>,
    prepared_preset: Option<String>,
    session: Option<String>,
    session_title: Option<String>,
    scenes: Vec<Scene>,
    prepared: Option<Scene>,
    live_id: Option<String>,
    mode: &'static str,
    player_open: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Control {
    Freeze,
    Unfreeze,
    Blackout,
    Restore,
}

impl Workspace {
    fn snapshot(&self) -> Snapshot {
        let visible = self.published.as_ref().filter(|_| !self.masked);
        Snapshot {
            stream_id: self.stream_id,
            revision: self.revision,
            black: visible.is_none(),
            image_mime: visible.map(|frame| frame.mime.clone()),
            image_token: visible.map(|frame| frame.token.clone()),
            combat: visible.and(self.combat_overlay.as_ref()).cloned(),
            map: visible.and_then(|frame| frame.map.clone()),
            map_version: visible
                .and_then(|frame| frame.map.as_ref())
                .map(|map| map.updated_at_ms),
            reveals: if visible.is_some() {
                self.reveals.public_images()
            } else {
                Vec::new()
            },
            title: visible.and(self.reveals.title.as_ref()).cloned(),
            frozen: self.frozen,
            entrance: None,
            scene_fade: false,
        }
    }

    fn mode(&self) -> &'static str {
        if self.masked {
            "masked"
        } else if self.frozen {
            "frozen"
        } else if self.published.is_some() {
            "live"
        } else {
            "waiting"
        }
    }

    fn invalidate(&mut self) {
        let stream_id = self.stream_id + 1;
        *self = Self {
            stream_id,
            ..Self::default()
        };
    }

    fn control(&mut self, control: Control) -> Result<()> {
        match control {
            Control::Blackout => self.masked = true,
            Control::Restore => self.masked = false,
            Control::Freeze if !self.masked && self.published.is_some() => self.frozen = true,
            Control::Unfreeze if self.frozen => self.frozen = false,
            _ => {
                return Err(unavailable(
                    "Cette transition de diffusion est indisponible.",
                ))
            }
        }
        self.reveals.epoch += 1;
        self.reveals
            .pause(self.frozen || self.masked || self.published.is_none());
        self.revision += 1;
        Ok(())
    }

    fn allow_publish(&self) -> Result<()> {
        if self.frozen || self.masked {
            Err(unavailable(
                "Rétablissez la diffusion avant de publier une scène.",
            ))
        } else {
            Ok(())
        }
    }

    fn check_publication(&self, stamp: (u64, u64), scene: &Scene) -> Result<()> {
        if (self.stream_id, self.revision) == stamp
            && self.prepared.as_ref().map(|item| &item.id) == Some(&scene.id)
        {
            Ok(())
        } else {
            Err(unavailable(
                "La préparation ou l’état de diffusion a changé. Relancez la diffusion.",
            ))
        }
    }
}

impl Projection {
    fn lock(&self) -> Result<MutexGuard<'_, Workspace>> {
        self.0
            .lock()
            .map_err(|_| unavailable("État de diffusion inaccessible."))
    }

    pub fn is_black(&self) -> Result<bool> {
        Ok(self.lock()?.snapshot().black)
    }
}

fn unavailable(message: &str) -> Error {
    Error::new("conflict", message)
}

fn emit(app: &AppHandle, snapshot: Snapshot) {
    if snapshot.black {
        let _ = app.emit_to(EventTarget::webview_window("player"), SECURITY, &snapshot);
    }
    let _ = app.emit_to(EventTarget::webview_window("player"), DELTA, &snapshot);
}

pub fn invalidate(app: &AppHandle, session: Option<&str>) {
    if let Some(state) = app.try_state::<Projection>() {
        let next = state.lock().ok().and_then(|mut data| {
            if session.is_some() && data.session.as_deref() != session {
                return None;
            }
            data.invalidate();
            Some(data.snapshot())
        });
        if let Some(next) = next {
            let _ = app.emit_to(
                EventTarget::webview_window("gm"),
                "dms-reveal-interrupt",
                (),
            );
            emit(app, next);
        }
    }
}

pub fn is_live(app: &AppHandle, scene_id: &str) -> bool {
    app.try_state::<Projection>()
        .and_then(|state| {
            state.lock().ok().map(|data| {
                data.live
                    .as_ref()
                    .is_some_and(|frame| frame.scene.id == scene_id)
            })
        })
        .unwrap_or(false)
}

pub async fn refresh_map(app: &AppHandle, pool: &SqlitePool, scene_id: &str) {
    let Some(state) = app.try_state::<Projection>() else {
        return;
    };
    let token = state.lock().ok().and_then(|data| {
        data.published
            .as_ref()
            .filter(|frame| !data.frozen && !data.masked && frame.scene.id == scene_id)
            .map(|frame| frame.token.clone())
    });
    let Some(token) = token else {
        return;
    };
    let map = maps::view(pool, scene_id, true)
        .await
        .map(maps::PublicView::from);
    let snapshot = state.lock().ok().and_then(|mut data| {
        let frame = data.published.as_ref()?.clone();
        if data.frozen || data.masked || frame.token != token {
            return None;
        }
        if let Ok(map) = map {
            if frame
                .map
                .as_ref()
                .is_some_and(|old| old.updated_at_ms >= map.updated_at_ms)
            {
                return None;
            }
            let frame = Arc::new(Live {
                map: Some(map),
                ..frame.as_ref().clone()
            });
            data.live = Some(frame.clone());
            data.published = Some(frame);
        } else {
            data.masked = true;
            data.reveals.epoch += 1;
            data.reveals.pause(true);
            data.published = None;
        }
        data.revision += 1;
        Some(data.snapshot())
    });
    if let Some(snapshot) = snapshot {
        emit(app, snapshot);
    }
}

#[tauri::command]
pub fn projection_snapshot(
    window: WebviewWindow,
    state: State<'_, Projection>,
) -> Result<Snapshot> {
    contracts::role(window.label(), "player")?;
    Ok(state.lock()?.snapshot())
}

#[tauri::command]
pub fn projection_image(
    window: WebviewWindow,
    state: State<'_, Projection>,
    token: String,
) -> Result<Response> {
    contracts::role(window.label(), "player")?;
    let content = {
        let data = state.lock()?;
        if data.masked {
            return Err(unavailable("Cette image n’est plus publiée."));
        }
        data.published
            .as_ref()
            .filter(|live| live.token == token)
            .map(|live| live.image.clone())
            .ok_or_else(|| unavailable("Aucune image publiée."))?
    };
    Ok(Response::new(content.as_ref().to_vec()))
}

fn published_token(state: &Projection, frame: &str, token_id: &str) -> Result<String> {
    let data = state.lock()?;
    data.published
        .as_ref()
        .filter(|live| !data.masked && live.token == frame)
        .and_then(|live| live.map.as_ref())
        .and_then(|map| map.tokens.iter().find(|token| token.id == token_id))
        .and_then(|token| token.image_asset_id.clone())
        .ok_or_else(|| unavailable("Image de jeton indisponible."))
}

#[tauri::command]
pub async fn projection_token_image(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    state: State<'_, Projection>,
    frame: String,
    token_id: String,
) -> Result<Response> {
    contracts::role(window.label(), "player")?;
    contracts::id(&frame)?;
    contracts::id(&token_id)?;
    let asset = published_token(&state, &frame, &token_id)?;
    let (mime, bytes) = assets::load_asset(&pool, &media, &asset).await?;
    if !mime.starts_with("image/") || published_token(&state, &frame, &token_id)? != asset {
        return Err(unavailable("Image de jeton indisponible."));
    }
    Ok(Response::new(bytes))
}

#[tauri::command]
pub async fn projection_combat(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
    id: Option<String>,
    options: PublicOptions,
) -> Result<()> {
    contracts::gm(&window)?;
    let (session, stamp) = {
        let data = state.lock()?;
        data.allow_publish()?;
        let session = data
            .session
            .clone()
            .filter(|_| data.published.is_some())
            .ok_or_else(|| unavailable("Diffusez une scène avant d’afficher le combat."))?;
        (session, (data.stream_id, data.revision))
    };
    let overlay = if let Some(id) = &id {
        contracts::id(id)?;
        Some(
            combat::public_overlay(&pool, &session, id, &options)
                .await?
                .ok_or_else(|| unavailable("Démarrez le combat avant de l’afficher."))?,
        )
    } else {
        None
    };
    let next = {
        let mut data = state.lock()?;
        if (data.stream_id, data.revision) != stamp {
            return Err(unavailable(
                "La diffusion a changé. Relancez l’affichage du combat.",
            ));
        }
        data.combat = id.map(|id| (id, options));
        data.combat_overlay = overlay;
        data.revision += 1;
        data.snapshot()
    };
    emit(&app, next);
    Ok(())
}

pub async fn refresh_combat(app: &AppHandle, pool: &SqlitePool, id: &str) {
    let Some(state) = app.try_state::<Projection>() else {
        return;
    };
    let config = state.lock().ok().and_then(|data| {
        let (combat, options) = data.combat.as_ref()?;
        if combat != id || data.allow_publish().is_err() {
            return None;
        }
        Some((
            data.session.clone()?,
            options.clone(),
            (data.stream_id, data.revision),
        ))
    });
    let Some((session, options, stamp)) = config else {
        return;
    };
    let overlay = combat::public_overlay(pool, &session, id, &options)
        .await
        .unwrap_or_default();
    let next = state.lock().ok().and_then(|mut data| {
        if (data.stream_id, data.revision) != stamp || data.combat_overlay == overlay {
            return None;
        }
        data.combat_overlay = overlay;
        if data.combat_overlay.is_none() {
            data.combat = None;
        }
        data.revision += 1;
        Some(data.snapshot())
    });
    if let Some(next) = next {
        emit(app, next);
    }
}

#[tauri::command]
pub fn projection_control(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, Projection>,
    control: Control,
) -> Result<()> {
    contracts::gm(&window)?;
    let next = {
        let mut data = state.lock()?;
        data.control(control)?;
        data.snapshot()
    };
    let _ = app.emit_to(
        EventTarget::webview_window("gm"),
        "dms-reveal-interrupt",
        (),
    );
    emit(&app, next);
    Ok(())
}

async fn running(pool: &SqlitePool) -> Result<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM sessions WHERE status='running'")
            .fetch_optional(pool)
            .await?,
    )
}

#[tauri::command]
pub async fn gm_projection(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
) -> Result<GmProjection> {
    contracts::gm(&window)?;
    let session = running(&pool).await?;
    let scenes = if let Some(id) = &session {
        sqlx::query_as("SELECT s.id,s.name,s.kind,COALESCE(s.image_asset_id,m.image_asset_id) AS image_asset_id FROM session_scenes s
            LEFT JOIN map_instances m ON m.scene_id=s.id
            WHERE s.session_id=? AND COALESCE(s.image_asset_id,m.image_asset_id) IS NOT NULL ORDER BY s.sort_order")
            .bind(id).fetch_all(&*pool).await?
    } else {
        Vec::new()
    };
    let saved: Option<String> = if let Some(id) = &session {
        sqlx::query_scalar("SELECT live_scene_id FROM session_state WHERE session_id=?")
            .bind(id)
            .fetch_optional(&*pool)
            .await?
            .flatten()
    } else {
        None
    };
    let running_info: Option<(String, String)> =
        sqlx::query_as("SELECT campaign_id,title FROM sessions WHERE id=?")
            .bind(&session)
            .fetch_optional(&*pool)
            .await?;
    let (campaign, session_title) = running_info.map_or((None, None), |(campaign, title)| {
        (Some(campaign), Some(title))
    });
    let prepared_id = state
        .lock()?
        .prepared
        .as_ref()
        .map(|scene| scene.id.clone());
    let preset: Option<Option<String>> = sqlx::query_scalar(
        "SELECT audio_preset_id FROM session_scenes WHERE id=? AND session_id=?",
    )
    .bind(&prepared_id)
    .bind(&session)
    .fetch_optional(&*pool)
    .await?;
    let data = state.lock()?;
    let prepared_preset = if data.prepared.as_ref().map(|scene| &scene.id) == prepared_id.as_ref() {
        preset.flatten()
    } else {
        None
    };
    Ok(GmProjection {
        campaign,
        session_title,
        prepared_preset,
        session: session.clone(),
        scenes,
        prepared: data.prepared.clone().filter(|_| data.session == session),
        live_id: data
            .live
            .as_ref()
            .map(|live| live.scene.id.clone())
            .or(saved),
        mode: data.mode(),
        player_open: app.get_webview_window("player").is_some(),
    })
}

#[tauri::command]
pub async fn create_image_scene(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    asset_id: String,
    name: String,
    kind: String,
) -> Result<String> {
    contracts::gm(&window)?;
    store_scene(&pool, &asset_id, &name, &kind).await
}

pub(crate) async fn store_scene(
    pool: &SqlitePool,
    asset_id: &str,
    name: &str,
    kind: &str,
) -> Result<String> {
    store_scene_in(pool, asset_id, name, kind, None).await
}

pub(crate) async fn store_scene_in(
    pool: &SqlitePool,
    asset_id: &str,
    name: &str,
    kind: &str,
    session: Option<&str>,
) -> Result<String> {
    contracts::id(asset_id)?;
    let name = contracts::text(name, 120, true)?;
    if !matches!(kind, "illustration" | "portrait" | "document" | "map") {
        return Err(Error::invalid("Type de scène image invalide."));
    }
    let id = Uuid::new_v4().to_string();
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let result = sqlx::query("INSERT INTO session_scenes(id,campaign_id,session_id,name,kind,image_asset_id,sort_order,created_at_ms,updated_at_ms)
        SELECT ?, s.campaign_id, s.id, ?, ?, CASE WHEN ?='map' THEN NULL ELSE a.id END,
          COALESCE((SELECT MAX(sort_order)+1 FROM session_scenes WHERE session_id=s.id),0), ?, ?
        FROM sessions s JOIN assets a ON a.id=? JOIN asset_files f ON f.sha256=a.file_hash
        WHERE ((? IS NULL AND s.status='running') OR (s.id=? AND s.status IN ('draft','ready','running','suspended')))
            AND EXISTS(SELECT 1 FROM campaigns c WHERE c.id=s.campaign_id AND c.archived=0)
            AND a.archived=0 AND f.mime_type LIKE 'image/%'")
        .bind(&id).bind(name).bind(kind).bind(kind).bind(now).bind(now).bind(asset_id).bind(session).bind(session).execute(&mut *tx).await?;
    if result.rows_affected() != 1 {
        return Err(unavailable(
            "Une session modifiable et une image valide sont requises.",
        ));
    }
    if kind == "map" {
        let reference: Option<String> = sqlx::query_scalar("SELECT m.id FROM maps m JOIN session_scenes s ON s.campaign_id=m.campaign_id WHERE s.id=? AND m.image_asset_id=? ORDER BY m.created_at_ms,m.id LIMIT 1")
            .bind(&id).bind(asset_id).fetch_optional(&mut *tx).await?;
        let reference = match reference {
            Some(id) => id,
            None => sqlx::query_scalar(
                "INSERT INTO maps(id,campaign_id,name,image_asset_id,created_at_ms,updated_at_ms)
                SELECT ?,campaign_id,name,?,?,? FROM session_scenes WHERE id=? RETURNING id",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(asset_id)
            .bind(now)
            .bind(now)
            .bind(&id)
            .fetch_one(&mut *tx)
            .await?,
        };
        sqlx::query("INSERT INTO map_instances(id,campaign_id,session_id,scene_id,image_asset_id,map_id,grid_json,gm_camera_json,created_at_ms,updated_at_ms)
            SELECT ?,s.campaign_id,s.session_id,s.id,m.image_asset_id,m.id,m.grid_json,m.camera_json,?,?
            FROM session_scenes s JOIN maps m ON m.campaign_id=s.campaign_id AND m.id=? WHERE s.id=?")
            .bind(Uuid::new_v4().to_string()).bind(now).bind(now).bind(reference).bind(&id)
            .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn prepare_scene(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
    scene_id: String,
    confirmed: Option<bool>,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&scene_id)?;
    let stream = state.lock()?.stream_id;
    let session = running(&pool)
        .await?
        .ok_or_else(|| unavailable("Aucune session en cours."))?;
    if !confirmed.unwrap_or(false) {
        let combat: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM combats WHERE session_id=? AND status='running')",
        )
        .bind(&session)
        .fetch_one(&*pool)
        .await?;
        if combat {
            return Err(Error::new(
                "confirmationRequired",
                "Un combat est en cours. Confirmez le changement de préparation.",
            ));
        }
    }
    let scene = sqlx::query_as("SELECT s.id,s.name,s.kind,COALESCE(s.image_asset_id,m.image_asset_id) AS image_asset_id FROM session_scenes s
        LEFT JOIN map_instances m ON m.scene_id=s.id
        WHERE s.id=? AND s.session_id=? AND COALESCE(s.image_asset_id,m.image_asset_id) IS NOT NULL")
        .bind(scene_id).bind(&session).fetch_one(&*pool).await?;
    let mut data = state.lock()?;
    if data.stream_id != stream || data.session.as_ref().is_some_and(|id| id != &session) {
        return Err(unavailable("La session a changé."));
    }
    data.session = Some(session);
    data.prepared = Some(scene);
    Ok(())
}

#[tauri::command]
pub async fn broadcast_scene(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    state: State<'_, Projection>,
    fade: Option<bool>,
) -> Result<()> {
    contracts::gm(&window)?;
    if app.get_webview_window("player").is_none() {
        return Err(unavailable("Ouvrez l’écran joueurs avant de diffuser."));
    }
    let (scene, session, stamp, changing_scene) = {
        let data = state.lock()?;
        data.allow_publish()?;
        let scene = data
            .prepared
            .clone()
            .ok_or_else(|| unavailable("Préparez d’abord une scène."))?;
        let session = data
            .session
            .clone()
            .ok_or_else(|| unavailable("Aucune session en cours."))?;
        let changing_scene = data
            .published
            .as_ref()
            .is_some_and(|frame| frame.scene.id != scene.id);
        (
            scene,
            session,
            (data.stream_id, data.revision),
            changing_scene,
        )
    };
    let media_result = async {
        let (mime, bytes) = assets::load_asset(&pool, &media, &scene.image_asset_id).await?;
        let map = if scene.kind == "map" {
            Some(maps::view(&pool, &scene.id, true).await?.into())
        } else {
            None
        };
        Ok::<_, Error>((mime, bytes, map))
    }
    .await;
    if let Err(cause) = media_result {
        let next = {
            let mut data = state.lock()?;
            if (data.stream_id, data.revision) != stamp {
                return Err(cause);
            }
            data.published = None;
            data.revision += 1;
            data.snapshot()
        };
        emit(&app, next);
        return Err(cause);
    }
    let (mime, bytes, map) = media_result?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    state.lock()?.check_publication(stamp, &scene)?;
    let changed = sqlx::query("UPDATE session_state SET live_scene_id=?,revision=revision+1,updated_at_ms=? WHERE session_id=? AND EXISTS (SELECT 1 FROM sessions WHERE id=? AND status='running')")
        .bind(&scene.id).bind(contracts::now()).bind(&session).bind(&session).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Err(unavailable("La session a changé."));
    }
    state.lock()?.check_publication(stamp, &scene)?;
    if changing_scene {
        sqlx::query("UPDATE reveal_instances SET visibility='removed',updated_at_ms=? WHERE session_id=? AND pinned=0 AND visibility<>'removed'")
            .bind(contracts::now()).bind(&session).execute(&mut *tx).await?;
    }
    tx.commit().await?;

    let next = {
        let mut data = state.lock()?;
        data.check_publication(stamp, &scene)?;
        let frame = Arc::new(Live {
            token: Uuid::new_v4().to_string(),
            scene,
            mime,
            image: bytes.into(),
            map,
        });
        if changing_scene {
            data.reveals.scene_changed();
        } else {
            data.reveals.epoch += 1;
        }
        data.reveals.pause(false);
        data.live = Some(frame.clone());
        data.published = Some(frame);
        data.revision += 1;
        let mut frame = data.snapshot();
        frame.scene_fade = fade.unwrap_or(false);
        frame
    };
    let _ = app.emit_to(
        EventTarget::webview_window("gm"),
        "dms-reveal-interrupt",
        (),
    );
    emit(&app, next);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(id: &str) -> Scene {
        Scene {
            id: id.into(),
            name: "Privé".into(),
            kind: "illustration".into(),
            image_asset_id: "asset".into(),
        }
    }

    #[test]
    fn preview_freeze_blackout_and_session_are_separate() {
        let first = Arc::new(Live {
            token: "opaque".into(),
            scene: scene("a"),
            mime: "image/png".into(),
            image: Arc::from([1]),
            map: None,
        });
        let mut ws = Workspace {
            prepared: Some(scene("b")),
            live: Some(first.clone()),
            published: Some(first),
            ..Workspace::default()
        };
        assert_eq!(ws.published.as_ref().unwrap().scene.id, "a");
        ws.control(Control::Freeze).unwrap();
        ws.control(Control::Blackout).unwrap();
        assert!(ws.snapshot().black);
        assert!(ws.allow_publish().is_err());
        ws.control(Control::Restore).unwrap();
        assert_eq!(ws.mode(), "frozen");
        assert_eq!(ws.published.as_ref().unwrap().scene.id, "a");
        let wire = serde_json::to_value(ws.snapshot()).unwrap();
        assert_eq!(wire.as_object().unwrap().len(), 10);
        assert!(wire["combat"].is_null());
        assert!(!wire.to_string().contains("Privé"));
        ws.invalidate();
        assert!(ws.snapshot().black);
        assert_eq!(ws.snapshot().stream_id, 1);
        assert!(ws.prepared.is_none());
    }

    #[test]
    fn basic_maps_keep_distinct_scene_instances_and_require_running_session() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let pool = crate::database::open(&folder.path().join("projection.sqlite"))
                .await
                .unwrap();
            let asset = Uuid::new_v4().to_string();
            let hash = "a".repeat(64);
            sqlx::query("INSERT INTO asset_files(sha256,relative_path,mime_type,byte_size,created_at_ms) VALUES(?, 'map.png','image/png',0,0)")
                .bind(&hash).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO assets(id,file_hash,name,created_at_ms,updated_at_ms) VALUES(?,?,'Plan',0,0)")
                .bind(&asset).bind(hash).execute(&pool).await.unwrap();
            assert!(store_scene(&pool, &asset, "Plan", "map").await.is_err());
            sqlx::query(
                "INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES('c','C',0,0)",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query("INSERT INTO sessions(id,campaign_id,title,status,created_at_ms,updated_at_ms) VALUES('s','c','S','running',0,0)").execute(&pool).await.unwrap();
            let first = store_scene(&pool, &asset, "Plan A", "map").await.unwrap();
            let second = store_scene(&pool, &asset, "Plan B", "map").await.unwrap();
            assert_ne!(first, second);
            let count: i64 = sqlx::query_scalar("SELECT count(DISTINCT id) FROM map_instances WHERE image_asset_id=? AND fog_enabled=1")
                .bind(asset).fetch_one(&pool).await.unwrap();
            assert_eq!(count, 2);
            let references: i64 =
                sqlx::query_scalar("SELECT count(DISTINCT map_id) FROM map_instances")
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert_eq!(references, 1);
            pool.close().await;
        });
    }
}
