use crate::{
    contracts::{self, Error, Result},
    projection,
};
use serde::Serialize;
use sqlx::{FromRow, SqlitePool};
use tauri::{State, WebviewWindow};
use uuid::Uuid;

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    id: String,
    name: String,
    kind: String,
    private_notes: String,
    template: bool,
    audio_preset_id: Option<String>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparationSession {
    id: String,
    title: String,
    campaign_id: String,
    campaign_name: String,
    status: String,
}

#[tauri::command]
pub async fn studio_sessions(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
) -> Result<Vec<PreparationSession>> {
    contracts::gm(&window)?;
    Ok(sqlx::query_as("SELECT s.id,s.title,s.campaign_id,c.name AS campaign_name,s.status FROM sessions s
        JOIN campaigns c ON c.id=s.campaign_id WHERE c.archived=0 AND s.status IN ('draft','ready','running','suspended')
        ORDER BY s.status='running' DESC,s.updated_at_ms DESC,s.id").fetch_all(&*pool).await?)
}

const SCOPE: &str = "SELECT s.id,s.campaign_id FROM sessions s JOIN campaigns c ON c.id=s.campaign_id
    WHERE c.archived=0 AND ((? IS NULL AND s.status='running') OR (s.id=? AND s.status IN ('draft','ready','running','suspended')))";

pub(crate) async fn scope(
    db: &mut sqlx::SqliteConnection,
    session_id: Option<&str>,
) -> Result<(String, String)> {
    if let Some(id) = session_id {
        contracts::id(id)?;
    }
    Ok(sqlx::query_as(SCOPE)
        .bind(session_id)
        .bind(session_id)
        .fetch_one(db)
        .await?)
}

#[tauri::command]
pub async fn studio_create_scene(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    session_id: String,
    asset_id: String,
    name: String,
    kind: String,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&session_id)?;
    projection::store_scene_in(&pool, &asset_id, &name, &kind, Some(&session_id)).await
}

#[tauri::command]
pub async fn studio_scenes(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    session_id: Option<String>,
) -> Result<Vec<Scene>> {
    contracts::gm(&window)?;
    let mut tx = pool.begin().await?;
    let (session, campaign) = scope(&mut tx, session_id.as_deref()).await?;
    let scenes = sqlx::query_as(
        "SELECT v.id,v.name,v.kind,v.private_notes,v.template,v.audio_preset_id FROM (
        SELECT s.id,s.name,s.kind,s.private_notes,0 AS template,s.sort_order,s.audio_preset_id
          FROM session_scenes s WHERE s.session_id=?
        UNION ALL
        SELECT t.id,t.name,t.kind,t.private_notes,1 AS template,0 AS sort_order,t.audio_preset_id
          FROM scene_templates t WHERE t.campaign_id=?
        ) v ORDER BY template,sort_order,name,id",
    )
    .bind(session)
    .bind(campaign)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(scenes)
}

#[tauri::command]
pub async fn studio_edit(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    id: String,
    template: bool,
    name: String,
    notes: String,
    session_id: Option<String>,
) -> Result<()> {
    contracts::gm(&window)?;
    contracts::id(&id)?;
    let name = contracts::text(&name, 120, true)?;
    if notes.len() > 262_144 || notes.contains('\0') {
        return Err(Error::invalid("Notes trop longues ou invalides."));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (session, campaign) = scope(&mut tx, session_id.as_deref()).await?;
    let sql = if template {
        "UPDATE scene_templates SET name=?,private_notes=?,updated_at_ms=? WHERE id=? AND campaign_id=?"
    } else {
        "UPDATE session_scenes SET name=?,private_notes=?,updated_at_ms=? WHERE id=? AND session_id=?"
    };
    if sqlx::query(sql)
        .bind(name)
        .bind(notes)
        .bind(contracts::now())
        .bind(id)
        .bind(if template { campaign } else { session })
        .execute(&mut *tx)
        .await?
        .rows_affected()
        != 1
    {
        return Err(sqlx::Error::RowNotFound.into());
    }
    tx.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn studio_reorder(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    ids: Vec<String>,
    session_id: Option<String>,
) -> Result<()> {
    contracts::gm(&window)?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (session, _) = scope(&mut tx, session_id.as_deref()).await?;
    let current: Vec<String> =
        sqlx::query_scalar("SELECT id FROM session_scenes WHERE session_id=?")
            .bind(&session)
            .fetch_all(&mut *tx)
            .await?;
    let expected: std::collections::HashSet<_> = current.iter().collect();
    if ids.len() != expected.len()
        || ids.iter().collect::<std::collections::HashSet<_>>() != expected
    {
        return Err(Error::invalid(
            "L’ordre doit contenir chaque scène de la session.",
        ));
    }
    let offset: i64 = sqlx::query_scalar(
        "SELECT coalesce(max(sort_order),0)+1 FROM session_scenes WHERE session_id=?",
    )
    .bind(&session)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("UPDATE session_scenes SET sort_order=sort_order+? WHERE session_id=?")
        .bind(offset)
        .bind(&session)
        .execute(&mut *tx)
        .await?;
    for (index, id) in ids.iter().enumerate() {
        sqlx::query(
            "UPDATE session_scenes SET sort_order=?,updated_at_ms=? WHERE id=? AND session_id=?",
        )
        .bind(index as i64)
        .bind(contracts::now())
        .bind(id)
        .bind(&session)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn copy_scene(
    pool: &SqlitePool,
    source: &str,
    operation: &str,
    session_id: Option<&str>,
) -> Result<String> {
    contracts::id(source)?;
    let id = Uuid::new_v4().to_string();
    let now = contracts::now();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let (session, _) = scope(&mut tx, session_id).await?;
    let affected = match operation {
        "capture" => sqlx::query("INSERT INTO scene_templates(id,campaign_id,name,kind,map_id,image_asset_id,audio_preset_id,encounter_id,config_json,private_notes,created_at_ms,updated_at_ms)
            SELECT ?,s.campaign_id,s.name,s.kind,m.map_id,s.image_asset_id,s.audio_preset_id,s.encounter_id,
            CASE WHEN m.id IS NULL THEN s.config_json ELSE json_set(s.config_json,'$.map',
                json_object('grid',json(m.grid_json),'camera',json(m.gm_camera_json),'fogEnabled',m.fog_enabled,'fogBase',m.fog_base)) END,
            s.private_notes,?,? FROM session_scenes s JOIN sessions a ON a.id=s.session_id
            LEFT JOIN map_instances m ON m.scene_id=s.id WHERE s.id=? AND a.id=?"),
        "duplicate" => sqlx::query("INSERT INTO scene_templates(id,campaign_id,name,kind,map_id,image_asset_id,audio_preset_id,encounter_id,config_json,private_notes,created_at_ms,updated_at_ms)
            SELECT ?,t.campaign_id,t.name || ' (copie)',t.kind,t.map_id,t.image_asset_id,t.audio_preset_id,t.encounter_id,t.config_json,t.private_notes,?,?
            FROM scene_templates t JOIN sessions a ON a.campaign_id=t.campaign_id WHERE t.id=? AND a.id=?"),
        "instantiate" => sqlx::query("INSERT INTO session_scenes(id,campaign_id,session_id,template_id,name,kind,image_asset_id,audio_preset_id,encounter_id,sort_order,config_json,private_notes,created_at_ms,updated_at_ms)
            SELECT ?,t.campaign_id,a.id,t.id,t.name,t.kind,t.image_asset_id,t.audio_preset_id,t.encounter_id,
            coalesce((SELECT max(sort_order)+1 FROM session_scenes WHERE session_id=a.id),0),
            t.config_json,t.private_notes,?,? FROM scene_templates t JOIN sessions a ON a.campaign_id=t.campaign_id WHERE t.id=? AND a.id=?"),
        _ => return Err(Error::invalid("Opération de scène inconnue.")),
    }.bind(&id).bind(now).bind(now).bind(source).bind(session).execute(&mut *tx).await?;
    if affected.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    if operation == "instantiate" {
        let map = Uuid::new_v4().to_string();
        let inserted = sqlx::query("INSERT INTO map_instances(id,campaign_id,session_id,scene_id,map_id,image_asset_id,grid_json,gm_camera_json,public_camera_json,fog_enabled,fog_base,fog_cursor,created_at_ms,updated_at_ms)
            SELECT ?,s.campaign_id,s.session_id,s.id,t.map_id,m.image_asset_id,
            coalesce(json_extract(s.config_json,'$.map.grid'),m.grid_json),
            coalesce(json_extract(s.config_json,'$.map.camera'),m.camera_json),
            coalesce(json_extract(s.config_json,'$.map.camera'),m.camera_json),
            coalesce(json_extract(s.config_json,'$.map.fogEnabled'),1),
            coalesce(json_extract(s.config_json,'$.map.fogBase'),'hidden'),
            (SELECT count(*) FROM scene_template_fog WHERE scene_id=t.id),?,?
            FROM session_scenes s JOIN scene_templates t ON t.id=s.template_id JOIN maps m ON m.id=t.map_id
            WHERE s.id=?").bind(&map).bind(now).bind(now).bind(&id).execute(&mut *tx).await?;
        if inserted.rows_affected() == 1 {
            let fog: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM scene_template_fog WHERE scene_id=? ORDER BY sequence",
            )
            .bind(source)
            .fetch_all(&mut *tx)
            .await?;
            for item in fog {
                sqlx::query("INSERT INTO fog_operations(id,campaign_id,session_id,map_instance_id,sequence,mode,shape,points_json,brush_radius,created_at_ms)
                    SELECT ?,m.campaign_id,m.session_id,m.id,f.sequence,f.mode,f.shape,f.points_json,f.brush_radius,?
                    FROM scene_template_fog f JOIN map_instances m ON m.id=? WHERE f.id=?")
                    .bind(Uuid::new_v4().to_string()).bind(now).bind(&map).bind(item).execute(&mut *tx).await?;
            }
            let tokens: Vec<String> =
                sqlx::query_scalar("SELECT id FROM scene_template_tokens WHERE scene_id=?")
                    .bind(source)
                    .fetch_all(&mut *tx)
                    .await?;
            for token in tokens {
                sqlx::query("INSERT INTO tokens(id,campaign_id,session_id,map_instance_id,image_asset_id,character_id,encounter_member_id,name,x,y,width,height,rotation_deg,z_index,is_public,locked,style_json,created_at_ms,updated_at_ms)
                    SELECT ?,t.campaign_id,m.session_id,m.id,t.image_asset_id,t.character_id,t.encounter_member_id,t.name,t.x,t.y,t.width,t.height,
                    t.rotation_deg,t.z_index,t.is_public,t.locked,t.style_json,?,? FROM scene_template_tokens t JOIN map_instances m ON m.id=? WHERE t.id=?")
                    .bind(Uuid::new_v4().to_string()).bind(now).bind(now).bind(&map).bind(token).execute(&mut *tx).await?;
            }
        }
    } else {
        let capture = operation == "capture";
        let (list, copy) = if capture {
            ("SELECT f.id FROM fog_operations f JOIN map_instances m ON m.id=f.map_instance_id WHERE m.scene_id=? AND f.sequence<=m.fog_cursor",
            "INSERT INTO scene_template_fog(id,campaign_id,scene_id,sequence,mode,shape,points_json,brush_radius)
                SELECT ?,campaign_id,?,sequence,mode,shape,points_json,brush_radius FROM fog_operations WHERE id=?")
        } else {
            ("SELECT id FROM scene_template_fog WHERE scene_id=?",
            "INSERT INTO scene_template_fog(id,campaign_id,scene_id,sequence,mode,shape,points_json,brush_radius)
                SELECT ?,campaign_id,?,sequence,mode,shape,points_json,brush_radius FROM scene_template_fog WHERE id=?")
        };
        let entries: Vec<String> = sqlx::query_scalar(list)
            .bind(source)
            .fetch_all(&mut *tx)
            .await?;
        for entry in entries {
            sqlx::query(copy)
                .bind(Uuid::new_v4().to_string())
                .bind(&id)
                .bind(entry)
                .execute(&mut *tx)
                .await?;
        }
        let (table, list) = if capture {
            ("tokens", "SELECT t.id FROM tokens t JOIN map_instances m ON m.id=t.map_instance_id WHERE m.scene_id=?")
        } else {
            (
                "scene_template_tokens",
                "SELECT id FROM scene_template_tokens WHERE scene_id=?",
            )
        };
        let copy = format!("INSERT INTO scene_template_tokens(id,campaign_id,scene_id,image_asset_id,character_id,encounter_member_id,name,x,y,width,height,rotation_deg,z_index,is_public,locked,style_json)
            SELECT ?,campaign_id,?,image_asset_id,character_id,encounter_member_id,name,x,y,width,height,rotation_deg,z_index,is_public,locked,style_json FROM {table} WHERE id=?");
        let entries: Vec<String> = sqlx::query_scalar(list)
            .bind(source)
            .fetch_all(&mut *tx)
            .await?;
        for entry in entries {
            sqlx::query(&copy)
                .bind(Uuid::new_v4().to_string())
                .bind(&id)
                .bind(entry)
                .execute(&mut *tx)
                .await?;
        }
    }
    let read = if operation == "capture" {
        "SELECT definition_id,group_id,sort_order FROM session_scene_reveals WHERE scene_id=?"
    } else {
        "SELECT definition_id,group_id,sort_order FROM scene_template_reveals WHERE scene_id=?"
    };
    let links: Vec<(Option<String>, Option<String>, i64)> = sqlx::query_as(read)
        .bind(source)
        .fetch_all(&mut *tx)
        .await?;
    let write = if operation == "instantiate" {
        "INSERT INTO session_scene_reveals(id,campaign_id,session_id,scene_id,definition_id,group_id,sort_order)
            SELECT ?,campaign_id,session_id,id,?,?,? FROM session_scenes WHERE id=?"
    } else {
        "INSERT INTO scene_template_reveals(id,campaign_id,scene_id,definition_id,group_id,sort_order)
            SELECT ?,campaign_id,id,?,?,? FROM scene_templates WHERE id=?"
    };
    for (definition, group, order) in links {
        sqlx::query(write)
            .bind(Uuid::new_v4().to_string())
            .bind(definition)
            .bind(group)
            .bind(order)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(id)
}

#[tauri::command]
pub async fn studio_copy_scene(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    source: String,
    operation: String,
    session_id: Option<String>,
) -> Result<String> {
    contracts::gm(&window)?;
    copy_scene(&pool, &source, &operation, session_id.as_deref()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{maps, projection, test_support, tokens};

    #[test]
    fn copied_map_keeps_fog_and_tokens_independent_and_filters_private_data() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("studio.sqlite"))
                .await
                .unwrap();
            test_support::workspace(&db).await;
            let asset = test_support::asset(&db, "image/png").await;
            let scene = projection::store_scene(&db, &asset, "Gué", "map")
                .await
                .unwrap();
            let map: String = sqlx::query_scalar("SELECT id FROM map_instances WHERE scene_id=?")
                .bind(&scene)
                .fetch_one(&db)
                .await
                .unwrap();
            sqlx::query("UPDATE map_instances SET fog_cursor=1,grid_json='{\"sizePx\":20,\"meters\":1.5,\"offsetX\":0,\"offsetY\":0,\"showGm\":true,\"showPlayer\":true}' WHERE id=?")
                .bind(&map).execute(&db).await.unwrap();
            sqlx::query("INSERT INTO fog_operations(id,campaign_id,session_id,map_instance_id,sequence,mode,shape,points_json,created_at_ms)
                SELECT ?,campaign_id,session_id,id,1,'reveal','rectangle','[[0,0],[30,30]]',0 FROM map_instances WHERE id=?")
                .bind(Uuid::new_v4().to_string()).bind(&map).execute(&db).await.unwrap();
            let make = |name: &str, public| tokens::Edit::Save {
                id: None,
                name: name.into(),
                image_asset_id: Some(asset.clone()),
                x: 21.0,
                y: 22.0,
                width: 16.0,
                height: 16.0,
                rotation: 0.0,
                snap: true,
                public,
                locked: false,
                marker: String::new(),
            };
            tokens::apply(&db, &scene, make("Ennemi privé", false))
                .await
                .unwrap();
            tokens::apply(&db, &scene, make("Allié", true))
                .await
                .unwrap();
            tokens::apply(
                &db,
                &scene,
                tokens::Edit::Annotate {
                    id: None,
                    x: 3.0,
                    y: 4.0,
                    text: "Coffre secret".into(),
                },
            )
            .await
            .unwrap();
            let original: maps::PublicView = maps::view(&db, &scene, true).await.unwrap().into();
            let wire = serde_json::to_value(original).unwrap();
            assert_eq!(wire["tokens"].as_array().unwrap().len(), 1);
            assert_eq!(wire["tokens"][0]["name"], "Allié");
            assert_eq!(wire["tokens"][0]["x"], 30.0);
            assert!(wire["tokens"][0]["imageAssetId"].is_null());
            assert!(!wire.to_string().contains("Ennemi privé"));
            assert!(!wire.to_string().contains("Coffre secret"));
            assert_eq!(wire["grid"]["sizePx"], 20.0);
            assert!(wire["grid"]["meters"].is_null());
            let model = copy_scene(&db, &scene, "capture", None).await.unwrap();
            let variant = copy_scene(&db, &model, "duplicate", None).await.unwrap();
            let instance = copy_scene(&db, &variant, "instantiate", None)
                .await
                .unwrap();
            let (variant_map, cursor): (String, i32) =
                sqlx::query_as("SELECT id,fog_cursor FROM map_instances WHERE scene_id=?")
                    .bind(&instance)
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_ne!(map, variant_map);
            assert_eq!(cursor, 1);
            let tokens: Vec<String> =
                sqlx::query_scalar("SELECT id FROM tokens WHERE map_instance_id=? ORDER BY name")
                    .bind(&variant_map)
                    .fetch_all(&db)
                    .await
                    .unwrap();
            assert_eq!(tokens.len(), 2);
            tokens::apply(
                &db,
                &instance,
                tokens::Edit::Move {
                    id: tokens[0].clone(),
                    x: 60.0,
                    y: 65.0,
                    snap: false,
                },
            )
            .await
            .unwrap();
            let unchanged: f64 =
                sqlx::query_scalar("SELECT x FROM tokens WHERE map_instance_id=? AND name='Allié'")
                    .bind(&map)
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(unchanged, 30.0);
            let public: maps::PublicView = maps::view(&db, &instance, true).await.unwrap().into();
            assert_eq!(
                serde_json::to_value(public).unwrap()["tokens"][0]["x"],
                60.0
            );
        });
    }
}
