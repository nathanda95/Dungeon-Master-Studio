use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, WebviewWindow};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LabAction {
    Reveal,
    Repeat,
    Restore,
    Zoom,
    Black,
    Unblack,
}

#[tauri::command]
pub fn lab_reveal(window: WebviewWindow, app: AppHandle, action: LabAction) -> Result<()> {
    contracts::gm(&window)?;
    if app.config().identifier != "com.nathanda95.dungeon-master-studio.lab" {
        return Err(Error::new("forbidden", "Banc d’essai inactif."));
    }
    app.emit_to(EventTarget::webview_window("player"), "dms008-lab", action)
        .map_err(|_| Error::new("window", "La fenêtre de test est inaccessible."))?;
    Ok(())
}
