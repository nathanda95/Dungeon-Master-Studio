use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{
    window::{Color, Monitor},
    AppHandle, Builder, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent, Wry,
};

const GM: &str = "gm";
const PLAYER: &str = "player";
const ACCESS_DENIED: &str = "Accès refusé pour cette fenêtre.";

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ProbeResult {
    AclDenied,
    UnexpectedError,
    UnexpectedSuccess,
}

#[derive(Default)]
struct Probe(Mutex<Option<ProbeResult>>);

#[derive(Serialize)]
struct Screen {
    key: String,
    monitor: Monitor,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerWindow {
    label: String,
    fullscreen: bool,
    visible: bool,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    current_monitor: Option<Monitor>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    gm_label: String,
    ipc_enabled: bool,
    screens: Vec<Screen>,
    player: Option<PlayerWindow>,
    probe: Option<ProbeResult>,
}

pub(crate) fn require_label(actual: &str, expected: &str) -> Result<(), &'static str> {
    if actual == expected {
        Ok(())
    } else {
        Err(ACCESS_DENIED)
    }
}

fn error(context: &str, cause: tauri::Error) -> String {
    format!("{context} : {cause}")
}

fn screen_key(monitor: &Monitor) -> String {
    let position = monitor.position();
    let size = monitor.size();
    format!(
        "{},{},{},{},{}",
        position.x,
        position.y,
        size.width,
        size.height,
        monitor.scale_factor()
    )
}

fn selected_monitor(app: &AppHandle, key: &str) -> Result<Monitor, String> {
    if key.is_empty() || key.len() > 128 {
        return Err("Sélection d’écran invalide.".into());
    }
    let mut matching = app
        .available_monitors()
        .map_err(|cause| error("Détection des écrans impossible", cause))?
        .into_iter()
        .filter(|monitor| screen_key(monitor) == key);
    let monitor = matching
        .next()
        .ok_or("Écran introuvable. Actualisez la liste des écrans.")?;
    if matching.next().is_some() {
        return Err("Écrans indiscernables. Utilisez le mode Bureau étendu.".into());
    }
    Ok(monitor)
}

fn window_placement(
    origin: PhysicalPosition<i32>,
    area: PhysicalSize<u32>,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    const MARGIN: u32 = 32;
    let width = area.width.saturating_sub(MARGIN * 2).clamp(1, 960);
    let height = area.height.saturating_sub(MARGIN * 2).clamp(1, 540);
    let offset_x = MARGIN.min(area.width.saturating_sub(width));
    let offset_y = MARGIN.min(area.height.saturating_sub(height));
    let position = PhysicalPosition::new(
        origin.x.saturating_add(offset_x as i32),
        origin.y.saturating_add(offset_y as i32),
    );
    (position, PhysicalSize::new(width, height))
}

fn player_snapshot(window: WebviewWindow) -> Result<PlayerWindow, tauri::Error> {
    Ok(PlayerWindow {
        label: window.label().to_owned(),
        fullscreen: window.is_fullscreen()?,
        visible: window.is_visible()?,
        position: window.outer_position()?,
        size: window.inner_size()?,
        current_monitor: window.current_monitor()?,
    })
}

#[tauri::command]
async fn spike_status(
    window: WebviewWindow,
    app: AppHandle,
    probe: State<'_, Probe>,
) -> Result<Snapshot, String> {
    require_label(window.label(), GM)?;
    let screens = app
        .available_monitors()
        .map_err(|cause| error("Détection des écrans impossible", cause))?
        .into_iter()
        .map(|monitor| Screen {
            key: screen_key(&monitor),
            monitor,
        })
        .collect();
    let player = app
        .get_webview_window(PLAYER)
        .map(player_snapshot)
        .transpose()
        .map_err(|cause| error("Lecture de la fenêtre joueurs impossible", cause))?;
    let probe = *probe.0.lock().map_err(|_| "État du test inaccessible.")?;
    Ok(Snapshot {
        gm_label: window.label().to_owned(),
        ipc_enabled: crate::ipc_spike::enabled(&app),
        screens,
        player,
        probe,
    })
}

#[tauri::command]
async fn spike_open(
    window: WebviewWindow,
    app: AppHandle,
    probe: State<'_, Probe>,
    key: String,
) -> Result<(), String> {
    require_label(window.label(), GM)?;
    if app.get_webview_window(PLAYER).is_some() {
        return Err("La fenêtre joueurs est déjà ouverte.".into());
    }
    let monitor = selected_monitor(&app, &key)?;
    let work_area = monitor.work_area();
    if work_area.size.width == 0 || work_area.size.height == 0 {
        return Err("La zone de travail de l’écran est indisponible.".into());
    }
    let (position, size) = window_placement(work_area.position, work_area.size);
    *probe.0.lock().map_err(|_| "État du test inaccessible.")? = None;

    let mut builder =
        WebviewWindowBuilder::new(&app, PLAYER, WebviewUrl::App("player.html".into()))
            .title("DMS-004 — Écran joueurs")
            .background_color(Color(0, 0, 0, 255))
            .visible(false);
    if crate::ipc_spike::enabled(&app) {
        builder = builder.initialization_script("globalThis.__DMS_IPC_SPIKE__ = true;");
    }
    let player = builder
        .build()
        .map_err(|cause| error("Création de la fenêtre joueurs impossible", cause))?;
    let placement = player
        .set_size(size)
        .and_then(|_| player.set_position(position))
        .and_then(|_| player.show());
    if let Err(cause) = placement {
        let _ = player.destroy();
        return Err(error("Placement de la fenêtre joueurs impossible", cause));
    }
    Ok(())
}

#[tauri::command]
async fn spike_fullscreen(
    window: WebviewWindow,
    app: AppHandle,
    key: String,
    enabled: bool,
) -> Result<(), String> {
    require_label(window.label(), GM)?;
    let player = app
        .get_webview_window(PLAYER)
        .ok_or("La fenêtre joueurs est fermée.")?;
    let result = if enabled {
        let monitor = selected_monitor(&app, &key)?;
        let position = monitor.position();
        let size = monitor.size();
        player.set_fullscreen_on_monitor(PhysicalPosition::new(
            f64::from(position.x) + f64::from(size.width) / 2.0,
            f64::from(position.y) + f64::from(size.height) / 2.0,
        ))
    } else {
        player.set_fullscreen(false)
    };
    result.map_err(|cause| error("Changement de plein écran impossible", cause))
}

#[tauri::command]
async fn spike_close(window: WebviewWindow, app: AppHandle) -> Result<(), String> {
    require_label(window.label(), GM)?;
    app.get_webview_window(PLAYER)
        .ok_or("La fenêtre joueurs est déjà fermée.")?
        .close()
        .map_err(|cause| error("Fermeture de la fenêtre joueurs impossible", cause))
}

#[tauri::command]
fn spike_gm_probe(window: WebviewWindow) -> Result<&'static str, &'static str> {
    require_label(window.label(), GM)?;
    Ok("Commande MJ autorisée.")
}

#[tauri::command]
fn spike_report_probe(
    window: WebviewWindow,
    probe: State<'_, Probe>,
    result: ProbeResult,
) -> Result<(), &'static str> {
    require_label(window.label(), PLAYER)?;
    *probe.0.lock().map_err(|_| "État du test inaccessible.")? = Some(result);
    eprintln!("DMS-004 : sonde depuis player = {result:?}");
    Ok(())
}

pub fn install(builder: Builder<Wry>) -> Builder<Wry> {
    use crate::ipc_spike::*;
    builder
        .manage(IpcState::default())
        .manage(Probe::default())
        .invoke_handler(tauri::generate_handler![
            spike_status,
            spike_open,
            spike_fullscreen,
            spike_close,
            spike_gm_probe,
            spike_report_probe,
            ipc_snapshot,
            ipc_observe,
            ipc_run,
            ipc_report
        ])
        .on_window_event(|window, event| {
            if window.label() == GM && matches!(event, WindowEvent::Destroyed) {
                if let Some(player) = window.app_handle().get_webview_window(PLAYER) {
                    let _ = player.destroy();
                }
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_checks_reject_player_for_gm_and_the_reverse() {
        assert_eq!(require_label(GM, GM), Ok(()));
        assert_eq!(require_label(PLAYER, PLAYER), Ok(()));
        assert_eq!(require_label(PLAYER, GM), Err(ACCESS_DENIED));
        assert_eq!(require_label(GM, PLAYER), Err(ACCESS_DENIED));
        assert_eq!(require_label("player-1", PLAYER), Err(ACCESS_DENIED));
    }

    #[test]
    fn windowed_placement_preserves_negative_work_area_coordinates() {
        let (position, size) = window_placement(
            PhysicalPosition::new(-1920, -180),
            PhysicalSize::new(1920, 1040),
        );
        assert_eq!(position, PhysicalPosition::new(-1888, -148));
        assert_eq!(size, PhysicalSize::new(960, 540));
    }

    #[test]
    fn windowed_placement_fits_small_work_areas() {
        let (position, size) =
            window_placement(PhysicalPosition::new(-200, 0), PhysicalSize::new(190, 100));
        assert_eq!(position, PhysicalPosition::new(-168, 32));
        assert_eq!(size, PhysicalSize::new(126, 36));
    }
}
