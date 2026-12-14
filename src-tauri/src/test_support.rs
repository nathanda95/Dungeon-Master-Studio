use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn workspace(pool: &SqlitePool) -> (String, String) {
    let campaign = Uuid::new_v4().to_string();
    let session = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO campaigns(id,name,created_at_ms,updated_at_ms) VALUES(?,'Campagne',0,0)",
    )
    .bind(&campaign)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sessions(id,campaign_id,title,status,created_at_ms,updated_at_ms)
        VALUES(?,?,'Session','running',0,0)",
    )
    .bind(&session)
    .bind(&campaign)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO session_state(campaign_id,session_id,updated_at_ms) VALUES(?,?,0)")
        .bind(&campaign)
        .bind(&session)
        .execute(pool)
        .await
        .unwrap();
    (campaign, session)
}

pub async fn asset(pool: &SqlitePool, mime: &str) -> String {
    let id = Uuid::new_v4().to_string();
    let hash = format!("{:064x}", Uuid::parse_str(&id).unwrap().as_u128());
    let dimension = mime.starts_with("image/").then_some(120);
    sqlx::query("INSERT INTO asset_files(sha256,relative_path,mime_type,byte_size,width_px,height_px,created_at_ms) VALUES(?,?,?,10,?,?,0)")
        .bind(&hash).bind(format!("{hash}.png")).bind(mime).bind(dimension).bind(dimension)
        .execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO assets(id,file_hash,name,created_at_ms,updated_at_ms) VALUES(?,?,'Média',0,0)",
    )
    .bind(&id)
    .bind(hash)
    .execute(pool)
    .await
    .unwrap();
    id
}
