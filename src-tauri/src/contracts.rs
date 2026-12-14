use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::WebviewWindow;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Error {
    code: &'static str,
    message: String,
}

impl Error {
    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new("invalidInput", message)
    }
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => Self::new("notFound", "Élément introuvable."),
            sqlx::Error::Database(ref cause)
                if cause.is_unique_violation() || cause.is_foreign_key_violation() =>
            {
                Self::new(
                    "conflict",
                    "Cette opération entre en conflit avec des données existantes.",
                )
            }
            _ => Self::new("storage", "Impossible d’accéder aux données locales."),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn role(label: &str, expected: &str) -> Result<()> {
    if label == expected {
        Ok(())
    } else {
        Err(Error::new("forbidden", "Accès refusé pour cette fenêtre."))
    }
}

pub fn gm(window: &WebviewWindow) -> Result<()> {
    role(window.label(), "gm")
}

pub fn id(value: &str) -> Result<()> {
    let parsed = Uuid::parse_str(value).ok();
    if parsed.is_some_and(|uuid| uuid.get_version_num() == 4 && uuid.to_string() == value) {
        Ok(())
    } else {
        Err(Error::invalid("Identifiant invalide."))
    }
}

pub fn text(value: &str, max: usize, required: bool) -> Result<&str> {
    let value = value.trim();
    if (required && value.is_empty()) || value.chars().count() > max || value.contains('\0') {
        Err(Error::invalid("Texte vide ou trop long."))
    } else {
        Ok(value)
    }
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenPoint {
    pub x: f64,
    pub y: f64,
}

impl ScreenPoint {
    pub fn validate(&self) -> Result<()> {
        if (0.0..=1.0).contains(&self.x) && (0.0..=1.0).contains(&self.y) {
            Ok(())
        } else {
            Err(Error::invalid("Coordonnées écran hors limites."))
        }
    }
}

#[derive(Serialize)]
pub struct PlayerState {
    pub black: bool,
}

#[tauri::command]
pub fn player_state(
    window: WebviewWindow,
    state: tauri::State<'_, crate::projection::Projection>,
) -> Result<PlayerState> {
    role(window.label(), "player")?;
    Ok(PlayerState {
        black: state.is_black()?,
    })
}

#[tauri::command]
pub fn validate_screen_point(window: WebviewWindow, point: ScreenPoint) -> Result<()> {
    gm(&window)?;
    point.validate()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_context_and_nonfinite_coordinates() {
        assert!(role("player", "gm").is_err());
        assert!(role("gm", "gm").is_ok());
        assert!(id("../campagne").is_err());
        assert!(id(&Uuid::new_v4().to_string()).is_ok());
        for x in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
            assert!(ScreenPoint { x, y: 0.5 }.validate().is_err());
        }
        assert!(ScreenPoint { x: 0.0, y: 1.0 }.validate().is_ok());
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/desktop-wire.json")).unwrap();
        assert_eq!(
            serde_json::to_value(PlayerState { black: true }).unwrap(),
            fixture["player"]
        );
        assert_eq!(
            serde_json::to_value(Error::invalid("Entrée invalide.")).unwrap(),
            fixture["error"]
        );
    }
}
