use super::{emit, unavailable, Projection, Workspace};
use crate::{
    assets::{self, Media},
    contracts::{self, Error, Result},
    reveal_studio::{self, Animation, Placement, Style},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::time::{Duration, Instant};
use tauri::{ipc::Response, AppHandle, Manager, State, WebviewWindow};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicImage {
    pub id: String,
    name: Option<String>,
    description: Option<String>,
    #[serde(flatten)]
    pub placement: Placement,
    depth: i32,
    style: Style,
    #[serde(skip)]
    asset: String,
}

#[derive(Clone, Serialize)]
pub struct Title {
    text: String,
    #[serde(skip)]
    until: u64,
}

pub struct Displayed {
    image: PublicImage,
    pinned: bool,
    visible: bool,
    expires_at: Option<u64>,
}

#[derive(Default)]
pub struct Layer {
    pub epoch: u64,
    pub images: Vec<Displayed>,
    hidden: bool,
    pub title: Option<Title>,
    elapsed: u64,
    start: Option<Instant>,
}

impl Layer {
    pub fn time(&self) -> u64 {
        self.elapsed
            + self
                .start
                .map_or(0, |tick| tick.elapsed().as_millis() as u64)
    }

    pub fn pause(&mut self, pause: bool) {
        if pause {
            self.elapsed = self.time();
            self.start = None;
        } else if self.start.is_none() {
            self.start = Some(Instant::now());
        }
    }

    pub fn public_images(&self) -> Vec<PublicImage> {
        if self.hidden {
            return Vec::new();
        }
        self.images
            .iter()
            .filter(|item| item.visible)
            .map(|item| item.image.clone())
            .collect()
    }

    pub fn scene_changed(&mut self) {
        self.epoch += 1;
        self.images.retain(|item| item.pinned);
        self.title = None;
    }

    fn expire(&mut self, now: u64) -> (Vec<String>, bool) {
        let removed = self
            .images
            .iter()
            .filter(|item| item.expires_at.is_some_and(|time| time <= now))
            .map(|item| item.image.id.clone())
            .collect::<Vec<_>>();
        let clear = self.title.as_ref().is_some_and(|title| title.until <= now);
        if clear {
            self.title = None;
        }
        self.images
            .retain(|item| !item.expires_at.is_some_and(|time| time <= now));
        (removed, clear)
    }
}

fn placement(existing: &[Displayed]) -> Placement {
    const SLOTS: [(f64, f64); 9] = [
        (0.5, 0.5),
        (0.24, 0.34),
        (0.76, 0.34),
        (0.24, 0.68),
        (0.76, 0.68),
        (0.50, 0.23),
        (0.50, 0.77),
        (0.14, 0.51),
        (0.86, 0.51),
    ];
    let available = SLOTS.into_iter().find(|&(x, y)| {
        existing.iter().all(|other| {
            let other = other.image.placement;
            (other.x - x).hypot(other.y - y) >= 0.21
        })
    });
    let (x, y) = available.unwrap_or_else(|| {
        let n = existing.len() % 9;
        (0.30 + n as f64 * 0.05, 0.48 + (n as f64 - 4.0).abs() * 0.03)
    });
    Placement {
        x,
        y,
        size: 0.31,
        rotation: 0.0,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    campaign: Option<String>,
    session: Option<String>,
    scene: Option<String>,
    epoch: String,
    available: bool,
    hidden: bool,
    active_ids: Vec<String>,
}

fn epoch(workspace: &Workspace) -> String {
    format!("{}:{}", workspace.stream_id, workspace.reveals.epoch)
}

#[tauri::command]
pub async fn reveal_context(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
) -> Result<Context> {
    contracts::gm(&window)?;
    let running: Option<(String, String)> =
        sqlx::query_as("SELECT id,campaign_id FROM sessions WHERE status='running'")
            .fetch_optional(&*pool)
            .await?;
    let data = state.lock()?;
    let (session, campaign) = running.map_or((None, None), |(session, campaign)| {
        (Some(session), Some(campaign))
    });
    let ready = data.session.is_some()
        && data.session == session
        && data.published.is_some()
        && !data.masked
        && !data.frozen;
    Ok(Context {
        session,
        campaign,
        scene: data.prepared.as_ref().map(|scene| scene.id.clone()),
        epoch: epoch(&data),
        available: ready && app.get_webview_window("player").is_some(),
        hidden: data.reveals.hidden,
        active_ids: data
            .reveals
            .images
            .iter()
            .map(|item| item.image.id.clone())
            .collect(),
    })
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Source {
    Definition {
        id: String,
    },
    History {
        id: String,
    },
    Group {
        id: String,
        selected: Vec<usize>,
        index: usize,
    },
}

#[derive(FromRow)]
struct Stored {
    definition_id: Option<String>,
    image_asset_id: String,
    public_name: Option<String>,
    public_description: Option<String>,
    style_json: String,
    #[sqlx(rename = "animation_json")]
    animation: String,
    remaining_ms: Option<i64>,
}

struct RevealDraft {
    definition: Option<String>,
    group: Option<String>,
    asset: String,
    name: Option<String>,
    description: Option<String>,
    style_json: String,
    animation_json: String,
    duration: Option<i64>,
    title: Option<String>,
    title_ms: i64,
    sound: Option<String>,
}

struct Publication<'a> {
    id: &'a str,
    campaign: &'a str,
    session: &'a str,
    scene: &'a str,
    position: Placement,
    depth: i32,
    now: i64,
}

async fn insert_discovery(
    db: &mut sqlx::SqliteConnection,
    draft: &RevealDraft,
    row: Publication<'_>,
) -> Result<()> {
    let Publication {
        id,
        campaign,
        session,
        scene,
        position,
        depth,
        now,
    } = row;
    sqlx::query("INSERT INTO reveal_instances(id,campaign_id,session_id,source_scene_id,definition_id,group_id,image_asset_id,public_name,
        public_description,style_json,animation_json,x,y,size_relative,rotation_deg,z_index,remaining_ms,created_at_ms,updated_at_ms)
        VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(id).bind(campaign).bind(session).bind(scene).bind(draft.definition.as_deref()).bind(draft.group.as_deref())
        .bind(&draft.asset).bind(&draft.name).bind(&draft.description).bind(&draft.style_json).bind(&draft.animation_json)
        .bind(position.x).bind(position.y).bind(position.size).bind(position.rotation).bind(depth).bind(draft.duration).bind(now).bind(now)
        .execute(&mut *db).await?;
    sqlx::query("INSERT INTO reveal_discoveries(id,campaign_id,session_id,instance_id,scene_id,definition_id,image_asset_id,public_name,created_at_ms)
        VALUES(?,?,?,?,?,?,?,?,?)")
        .bind(Uuid::new_v4().to_string()).bind(campaign).bind(session).bind(id).bind(scene).bind(&draft.definition)
        .bind(&draft.asset).bind(&draft.name).bind(now).execute(&mut *db).await?;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    id: String,
    sound_asset_id: Option<String>,
    epoch: String,
}

fn accepted(data: &Workspace, expected: &str) -> Result<(String, String)> {
    data.allow_publish()?;
    if epoch(data) != expected {
        return Err(unavailable(
            "La diffusion a changé. Relancez la révélation.",
        ));
    }
    let scene = data
        .published
        .as_ref()
        .ok_or_else(|| unavailable("Diffusez une scène avant de révéler une image."))?;
    let session = data
        .session
        .as_ref()
        .ok_or_else(|| unavailable("Aucune session en cours."))?;
    Ok((session.clone(), scene.scene.id.clone()))
}

#[tauri::command]
pub async fn reveal_publish(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    state: State<'_, Projection>,
    expected: String,
    source: Source,
    reduced: bool,
) -> Result<Receipt> {
    contracts::gm(&window)?;
    let app = window.app_handle().clone();
    if app.get_webview_window("player").is_none() {
        return Err(unavailable(
            "Ouvrez l’écran joueurs avant de révéler une image.",
        ));
    }
    let (session, scene) = {
        let data = state.lock()?;
        if data.reveals.hidden {
            return Err(unavailable(
                "Rétablissez le calque avant de révéler une image.",
            ));
        }
        accepted(&data, &expected)?
    };
    let campaign: String =
        sqlx::query_scalar("SELECT campaign_id FROM sessions WHERE id=? AND status='running'")
            .bind(&session)
            .fetch_one(&*pool)
            .await?;
    let mut connection = pool.acquire().await?;
    let draft = match source {
        Source::History { id } => {
            contracts::id(&id)?;
            let previous: Stored = sqlx::query_as(
                "SELECT r.id,r.definition_id,r.image_asset_id,r.public_name,r.public_description,
                r.style_json,r.animation_json,r.remaining_ms FROM reveal_instances r
                JOIN reveal_discoveries d ON d.instance_id=r.id WHERE r.id=? AND r.session_id=?",
            )
            .bind(id)
            .bind(&session)
            .fetch_one(&mut *connection)
            .await?;
            RevealDraft {
                definition: previous.definition_id,
                group: None,
                asset: previous.image_asset_id,
                name: previous.public_name,
                description: previous.public_description,
                style_json: previous.style_json,
                animation_json: previous.animation,
                duration: previous.remaining_ms.filter(|ms| *ms > 0),
                title: None,
                title_ms: 0,
                sound: None,
            }
        }
        other => {
            let (id, group) = match other {
                Source::Definition { id } => (id, None),
                Source::Group {
                    id,
                    selected,
                    index,
                } => {
                    contracts::id(&id)?;
                    let group = reveal_studio::group(&mut connection, &campaign, &id).await?;
                    if selected.is_empty()
                        || selected.len() > group.definitions.len()
                        || !selected.windows(2).all(|pair| pair[0] < pair[1])
                    {
                        return Err(Error::invalid("Sélection du groupe invalide."));
                    }
                    let source = selected
                        .get(index)
                        .and_then(|&position| group.definitions.get(position))
                        .cloned()
                        .ok_or_else(|| Error::invalid("Image absente du groupe."))?;
                    (source, Some((group, index == 0)))
                }
                Source::History { .. } => unreachable!(),
            };
            contracts::id(&id)?;
            let item = reveal_studio::definition(&mut connection, &campaign, &id).await?;
            let (group_id, title, title_ms, sound) = match group {
                Some((group, true)) => (
                    Some(group.id),
                    group.title,
                    group.title_ms,
                    group.sound_asset_id,
                ),
                Some((group, false)) => (Some(group.id), None, 0, None),
                None => (None, item.title, item.title_ms, item.sound_asset_id),
            };
            RevealDraft {
                definition: Some(id),
                group: group_id,
                asset: item.image_asset_id,
                name: item.public_name,
                description: item.public_description,
                style_json: item.style,
                animation_json: item.animation,
                duration: item.duration_ms,
                title,
                title_ms,
                sound,
            }
        }
    };
    drop(connection);
    let (path, mime) = assets::asset_path(&pool, &media, &draft.asset).await?;
    if !mime.starts_with("image/")
        || !std::fs::symlink_metadata(path).is_ok_and(|value| value.is_file())
    {
        return Err(Error::invalid(
            "L’image locale de la révélation est indisponible.",
        ));
    }
    let id = Uuid::new_v4().to_string();
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (position, depth) = {
        let data = state.lock()?;
        accepted(&data, &expected)?;
        if data.reveals.images.len() >= 120 {
            return Err(Error::invalid(
                "Retirez une image avant d’en ajouter davantage.",
            ));
        }
        let depth = data
            .reveals
            .images
            .iter()
            .map(|r| r.image.depth)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        (placement(&data.reveals.images), depth)
    };
    insert_discovery(
        &mut tx,
        &draft,
        Publication {
            id: &id,
            campaign: &campaign,
            session: &session,
            scene: &scene,
            position,
            depth,
            now,
        },
    )
    .await?;
    accepted(&*state.lock()?, &expected)?;
    tx.commit().await?;
    let event = {
        let mut data = state.lock()?;
        if data.reveals.hidden || accepted(&data, &expected).is_err() {
            None
        } else {
            let time = data.reveals.time();
            data.reveals.images.push(Displayed {
                image: PublicImage {
                    id: id.clone(),
                    name: draft.name,
                    description: draft.description,
                    placement: position,
                    depth,
                    style: reveal_studio::decode_style(&draft.style_json),
                    asset: draft.asset,
                },
                pinned: false,
                visible: true,
                expires_at: draft.duration.map(|ms| time + ms as u64),
            });
            if let Some(text) = draft.title {
                data.reveals.title = Some(Title {
                    text,
                    until: time + draft.title_ms.clamp(500, 60000) as u64,
                });
            }
            data.revision += 1;
            let mut snapshot = data.snapshot();
            if !reduced && !data.reveals.hidden {
                snapshot.entrance = Some(Entrance {
                    id: id.clone(),
                    animation: reveal_studio::decode_animation(&draft.animation_json),
                });
            }
            Some(snapshot)
        }
    };
    let Some(event) = event else {
        // La transaction a terminé pendant une action d’urgence. Retirer cette tentative de l’historique.
        let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query("DELETE FROM reveal_discoveries WHERE instance_id=?")
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM reveal_instances WHERE id=?")
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Err(unavailable(
            "Diffusion interrompue. La découverte n’a pas été publiée.",
        ));
    };
    emit(&app, event);
    Ok(Receipt {
        id,
        sound_asset_id: draft.sound,
        epoch: expected,
    })
}

#[derive(Clone, Serialize)]
pub struct Entrance {
    id: String,
    animation: Animation,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Discovery {
    id: String,
    image_asset_id: String,
    public_name: Option<String>,
    public_description: Option<String>,
    created_at_ms: i64,
    x: f64,
    y: f64,
    size: f64,
    rotation: f64,
    depth: i32,
    pinned: bool,
    visibility: String,
}

#[tauri::command]
pub async fn reveal_history(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    session: String,
) -> Result<Vec<Discovery>> {
    contracts::gm(&window)?;
    contracts::id(&session)?;
    Ok(sqlx::query_as(
        "SELECT r.id,r.image_asset_id,r.public_name,r.public_description,d.created_at_ms,r.x,r.y,
        r.size_relative AS size,r.rotation_deg AS rotation,r.z_index AS depth,r.pinned,r.visibility
        FROM reveal_discoveries d JOIN reveal_instances r ON r.id=d.instance_id WHERE d.session_id=?
        ORDER BY d.created_at_ms DESC,d.id",
    )
    .bind(session)
    .fetch_all(&*pool)
    .await?)
}

#[derive(FromRow)]
struct Restorable {
    id: String,
    image_asset_id: String,
    public_name: Option<String>,
    public_description: Option<String>,
    style_json: String,
    x: f64,
    y: f64,
    size_relative: f64,
    rotation_deg: f64,
    z_index: i32,
    pinned: bool,
    visibility: String,
    remaining_ms: Option<i64>,
}

#[tauri::command]
pub async fn reveal_resume(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
    expected: String,
) -> Result<()> {
    contracts::gm(&window)?;
    let app = window.app_handle();
    if app.get_webview_window("player").is_none() {
        return Err(unavailable(
            "Ouvrez l’écran joueurs avant de reprendre la disposition.",
        ));
    }
    let (session, scene) = accepted(&*state.lock()?, &expected)?;
    let rows: Vec<Restorable> = sqlx::query_as("SELECT id,image_asset_id,public_name,public_description,style_json,x,y,
        size_relative,rotation_deg,z_index,pinned,visibility,remaining_ms FROM reveal_instances
        WHERE session_id=? AND (source_scene_id=? OR pinned=1) AND visibility IN ('visible','hidden')
        AND (remaining_ms IS NULL OR remaining_ms>0)
        ORDER BY z_index,created_at_ms,id LIMIT 121")
        .bind(&session).bind(scene).fetch_all(&*pool).await?;
    if rows.len() > 120 {
        return Err(Error::invalid("La disposition comporte plus de 120 images. Rediffusez la sélection voulue depuis l’historique."));
    }
    let snapshot = {
        let mut data = state.lock()?;
        accepted(&data, &expected)?;
        if !data.reveals.images.is_empty() {
            return Err(unavailable(
                "Une disposition est déjà visible ou masquée dans cette session.",
            ));
        }
        let time = data.reveals.time();
        let images = rows
            .into_iter()
            .map(|row| {
                let placement = Placement {
                    x: row.x,
                    y: row.y,
                    size: row.size_relative,
                    rotation: row.rotation_deg,
                }
                .valid()?;
                Ok(Displayed {
                    image: PublicImage {
                        id: row.id,
                        name: row.public_name,
                        description: row.public_description,
                        style: reveal_studio::decode_style(&row.style_json),
                        placement,
                        depth: row.z_index,
                        asset: row.image_asset_id,
                    },
                    pinned: row.pinned,
                    visible: row.visibility == "visible",
                    expires_at: row.remaining_ms.map(|duration| time + duration as u64),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        data.reveals.images = images;
        data.revision += 1;
        data.snapshot()
    };
    emit(app, snapshot);
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Edit {
    Transform {
        id: String,
        placement: Placement,
        depth: i32,
    },
    Visibility {
        id: String,
        visible: bool,
    },
    Pin {
        id: String,
        pinned: bool,
    },
    Remove {
        id: String,
    },
    RemoveAll,
    Layer {
        hidden: bool,
    },
}

#[tauri::command]
pub async fn reveal_edit(
    window: WebviewWindow,
    app: AppHandle,
    pool: State<'_, SqlitePool>,
    state: State<'_, Projection>,
    expected: String,
    edit: Edit,
) -> Result<()> {
    contracts::gm(&window)?;
    let (session, _) = accepted(&*state.lock()?, &expected)?;
    let key = match &edit {
        Edit::Transform { id, .. }
        | Edit::Visibility { id, .. }
        | Edit::Pin { id, .. }
        | Edit::Remove { id } => Some(id),
        Edit::Layer { .. } | Edit::RemoveAll => None,
    };
    if let Some(id) = key {
        contracts::id(id)?;
        if !state
            .lock()?
            .reveals
            .images
            .iter()
            .any(|item| &item.image.id == id)
        {
            return Err(Error::invalid(
                "Rediffusez la découverte avant de la modifier.",
            ));
        }
    }
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    match &edit {
        Edit::Transform {
            id,
            placement,
            depth,
        } => {
            let p = placement.valid()?;
            if !(-500..=5000).contains(depth) {
                return Err(Error::invalid("Profondeur hors limites."));
            }
            sqlx::query("UPDATE reveal_instances SET x=?,y=?,size_relative=?,rotation_deg=?,z_index=?,updated_at_ms=?
                WHERE id=? AND session_id=? AND visibility<>'removed'")
                .bind(p.x).bind(p.y).bind(p.size).bind(p.rotation).bind(depth).bind(now).bind(id).bind(&session)
                .execute(&mut *tx).await?;
        }
        Edit::Visibility { id, visible } => {
            sqlx::query("UPDATE reveal_instances SET visibility=?,updated_at_ms=? WHERE id=? AND session_id=? AND visibility<>'removed'")
                .bind(if *visible {"visible"} else {"hidden"}).bind(now).bind(id).bind(&session).execute(&mut *tx).await?;
        }
        Edit::Pin { id, pinned } => {
            sqlx::query("UPDATE reveal_instances SET pinned=?,updated_at_ms=? WHERE id=? AND session_id=? AND visibility<>'removed'")
                .bind(pinned).bind(now).bind(id).bind(&session).execute(&mut *tx).await?;
        }
        Edit::Remove { id } => {
            sqlx::query("UPDATE reveal_instances SET visibility='removed',updated_at_ms=? WHERE id=? AND session_id=?")
                .bind(now).bind(id).bind(&session).execute(&mut *tx).await?;
        }
        Edit::RemoveAll => {
            sqlx::query("UPDATE reveal_instances SET visibility='removed',updated_at_ms=? WHERE session_id=? AND visibility<>'removed'")
                .bind(now).bind(&session).execute(&mut *tx).await?;
        }
        Edit::Layer { hidden } => {
            sqlx::query(
                "UPDATE session_state SET reveal_layer_hidden=?,updated_at_ms=? WHERE session_id=?",
            )
            .bind(hidden)
            .bind(now)
            .bind(&session)
            .execute(&mut *tx)
            .await?;
        }
    }
    accepted(&*state.lock()?, &expected)?;
    tx.commit().await?;
    let snapshot = {
        let mut data = state.lock()?;
        accepted(&data, &expected)?;
        let layer = &mut data.reveals;
        match edit {
            Edit::Transform {
                id,
                placement,
                depth,
            } => {
                if let Some(item) = layer.images.iter_mut().find(|item| item.image.id == id) {
                    item.image.placement = placement;
                    item.image.depth = depth;
                }
            }
            Edit::Visibility { id, visible } => {
                if let Some(item) = layer.images.iter_mut().find(|item| item.image.id == id) {
                    item.visible = visible;
                }
            }
            Edit::Pin { id, pinned } => {
                if let Some(item) = layer.images.iter_mut().find(|item| item.image.id == id) {
                    item.pinned = pinned;
                }
            }
            Edit::Remove { id } => layer.images.retain(|item| item.image.id != id),
            Edit::RemoveAll => {
                layer.images.clear();
                layer.title = None;
            }
            Edit::Layer { hidden } => layer.hidden = hidden,
        }
        data.revision += 1;
        data.snapshot()
    };
    emit(&app, snapshot);
    Ok(())
}

#[tauri::command]
pub async fn projection_reveal_image(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    media: State<'_, Media>,
    state: State<'_, Projection>,
    id: String,
) -> Result<Response> {
    contracts::role(window.label(), "player")?;
    contracts::id(&id)?;
    let visible_asset = || -> Result<String> {
        let data = state.lock()?;
        if data.masked || data.published.is_none() || data.reveals.hidden {
            return Err(unavailable("Révélation masquée."));
        }
        data.reveals
            .images
            .iter()
            .find(|item| item.visible && item.image.id == id)
            .map(|item| item.image.asset.clone())
            .ok_or_else(|| unavailable("Image publique indisponible."))
    };
    let asset = visible_asset()?;
    let (mime, bytes) = assets::load_asset(&pool, &media, &asset).await?;
    if !mime.starts_with("image/") || visible_asset()? != asset {
        return Err(unavailable("Image publique indisponible."));
    }
    Ok(Response::new(bytes))
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tick = 0_u8;
        loop {
            std::thread::sleep(Duration::from_millis(100));
            tick = (tick + 1) % 10;
            let Some(state) = app.try_state::<Projection>() else {
                break;
            };
            let (expired, snapshot, checkpoints) = {
                let Ok(mut data) = state.lock() else {
                    break;
                };
                if data.frozen || data.masked || data.published.is_none() {
                    continue;
                }
                let now = data.reveals.time();
                let (expired, title) = data.reveals.expire(now);
                let snapshot = if !expired.is_empty() || title {
                    data.revision += 1;
                    Some(data.snapshot())
                } else {
                    None
                };
                let checkpoints = if tick == 0 {
                    data.reveals
                        .images
                        .iter()
                        .filter_map(|item| {
                            item.expires_at.map(|time| {
                                (item.image.id.clone(), time.saturating_sub(now) as i64)
                            })
                        })
                        .collect::<Vec<_>>()
                } else {
                    Vec::new()
                };
                (expired, snapshot, checkpoints)
            };
            if let Some(snapshot) = snapshot {
                emit(&app, snapshot);
            }
            if expired.is_empty() && checkpoints.is_empty() {
                continue;
            }
            if let Some(pool) = app.try_state::<SqlitePool>() {
                let pool = pool.inner().clone();
                tauri::async_runtime::block_on(async {
                    for id in expired {
                        let _ = sqlx::query("UPDATE reveal_instances SET remaining_ms=0,visibility='removed' WHERE id=?").bind(id).execute(&pool).await;
                    }
                    for (id, remaining) in checkpoints {
                        let _ = sqlx::query("UPDATE reveal_instances SET remaining_ms=? WHERE id=? AND visibility<>'removed'")
                            .bind(remaining).bind(id).execute(&pool).await;
                    }
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(pinned: bool, visible: bool, expires_at: Option<u64>) -> Displayed {
        Displayed {
            image: PublicImage {
                id: Uuid::new_v4().to_string(),
                name: None,
                description: None,
                placement: Placement {
                    x: 0.5,
                    y: 0.5,
                    size: 0.4,
                    rotation: 0.0,
                },
                depth: 0,
                style: Style::Raw,
                asset: "identifiant-confidentiel".into(),
            },
            pinned,
            visible,
            expires_at,
        }
    }

    #[test]
    fn privacy_layout_pause_and_lifecycle() {
        let mut layer = Layer::default();
        for index in 0..10 {
            let mut item = item(index == 0, index != 4, None);
            item.image.placement = placement(&layer.images);
            layer.images.push(item);
        }
        assert_eq!(layer.public_images().len(), 9);
        let wire = serde_json::to_string(&layer.public_images()).unwrap();
        assert!(!wire.contains("identifiant-confidentiel"));
        let original = layer.images[0].image.placement;
        assert_eq!(original.x, 0.5);
        assert!(layer.images[1].image.placement.x != original.x);
        layer.scene_changed();
        assert_eq!(layer.images.len(), 1);
        assert_eq!(layer.images[0].image.placement.x, original.x);
        layer.images.push(item(false, true, Some(300)));
        layer.title = Some(Title {
            text: "Découverte".into(),
            until: 200,
        });
        layer.elapsed = 100;
        layer.pause(true);
        assert_eq!(layer.time(), 100);
        assert_eq!(layer.expire(199), (vec![], false));
        assert_eq!(layer.expire(200), (vec![], true));
        assert_eq!(layer.expire(300).0.len(), 1);
        assert_eq!(layer.images.len(), 1);
        layer.hidden = true;
        assert!(layer.public_images().is_empty());
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use crate::{projection, test_support};

    #[test]
    fn ten_publications_record_discoveries_and_retain_history_after_removal() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("live.sqlite"))
                .await
                .unwrap();
            let (campaign, session) = test_support::workspace(&db).await;
            let asset = test_support::asset(&db, "image/png").await;
            let scene = projection::store_scene(&db, &asset, "Scène", "illustration")
                .await
                .unwrap();
            let draft = RevealDraft {
                definition: None,
                group: None,
                asset,
                name: Some("Glyphe".into()),
                description: None,
                style_json: "{}".into(),
                animation_json: "{}".into(),
                duration: Some(1000),
                title: None,
                title_ms: 0,
                sound: None,
            };
            for depth in 1..=10 {
                let mut tx = db.begin().await.unwrap();
                insert_discovery(
                    &mut tx,
                    &draft,
                    Publication {
                        id: &Uuid::new_v4().to_string(),
                        campaign: &campaign,
                        session: &session,
                        scene: &scene,
                        position: placement(&[]),
                        depth,
                        now: i64::from(depth),
                    },
                )
                .await
                .unwrap();
                tx.commit().await.unwrap();
            }
            sqlx::query("UPDATE reveal_instances SET visibility='removed' WHERE session_id=?")
                .bind(&session)
                .execute(&db)
                .await
                .unwrap();
            let count:i64=sqlx::query_scalar("SELECT count(*) FROM reveal_discoveries d JOIN reveal_instances r ON r.id=d.instance_id
                WHERE d.session_id=? AND r.visibility='removed'").bind(&session).fetch_one(&db).await.unwrap();
            assert_eq!(count, 10);
        });
    }
}
