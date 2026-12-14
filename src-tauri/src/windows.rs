use crate::contracts::{self, Error, Result};
use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tauri::{
    window::{Color, Monitor},
    AppHandle, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

#[derive(Default)]
pub struct Players(Mutex<Option<String>>);

#[derive(Serialize)]
pub struct Screen {
    key: String,
    title: String,
}

fn key(monitor: &Monitor) -> String {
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

fn window_error() -> Error {
    Error::new(
        "window",
        "La fenêtre joueurs ou l’écran cible est indisponible.",
    )
}

#[tauri::command]
pub fn player_screens(window: WebviewWindow, app: AppHandle) -> Result<(Vec<Screen>, bool)> {
    contracts::gm(&window)?;
    let screens = app.available_monitors().map_err(|_| window_error())?;
    let output = screens
        .iter()
        .map(|m| {
            let p = m.position();
            let s = m.size();
            Screen {
                key: key(m),
                title: format!(
                    "{} · {}, {} · {} × {} · {:.0} %",
                    m.name().map(String::as_str).unwrap_or("Écran"),
                    p.x,
                    p.y,
                    s.width,
                    s.height,
                    100.0 * m.scale_factor()
                ),
            }
        })
        .collect();
    Ok((output, app.get_webview_window("player").is_some()))
}

fn select(app: &AppHandle, target: &str) -> Result<Monitor> {
    let monitors = app.available_monitors().map_err(|_| window_error())?;
    let mut matched = monitors
        .into_iter()
        .filter(|monitor| key(monitor) == target);
    let single = matched.next().ok_or_else(window_error)?;
    if matched.next().is_some() {
        return Err(window_error());
    }
    Ok(single)
}

#[tauri::command]
pub async fn open_player(
    window: WebviewWindow,
    app: AppHandle,
    players: State<'_, Players>,
    target: String,
) -> Result<()> {
    contracts::gm(&window)?;
    if app.get_webview_window("player").is_some() {
        return Err(Error::new("conflict", "L’écran joueurs est déjà ouvert."));
    }
    let monitor = select(&app, &target)?;
    let area = monitor.work_area();
    let player = WebviewWindowBuilder::new(&app, "player", WebviewUrl::App("player.html".into()))
        .title("Dungeon Master Studio — Écran joueurs")
        .background_color(Color(0, 0, 0, 255))
        .visible(false)
        .build()
        .map_err(|_| window_error())?;
    let position = PhysicalPosition::new(
        area.position.x.saturating_add(16),
        area.position.y.saturating_add(16),
    );
    let size = PhysicalSize::new(
        area.size.width.saturating_sub(32).clamp(1, 960),
        area.size.height.saturating_sub(32).clamp(1, 540),
    );
    if player
        .set_size(size)
        .and_then(|_| player.set_position(position))
        .and_then(|_| player.show())
        .is_err()
    {
        let _ = player.destroy();
        return Err(window_error());
    }
    *players.0.lock().map_err(|_| window_error())? = Some(target);
    Ok(())
}

#[tauri::command]
pub fn close_player(window: WebviewWindow, app: AppHandle) -> Result<()> {
    contracts::gm(&window)?;
    app.get_webview_window("player")
        .ok_or_else(window_error)?
        .close()
        .map_err(|_| window_error())
}

#[tauri::command]
pub async fn fullscreen_player(
    window: WebviewWindow,
    app: AppHandle,
    players: State<'_, Players>,
    enabled: bool,
) -> Result<()> {
    contracts::gm(&window)?;
    let player = app.get_webview_window("player").ok_or_else(window_error)?;
    let target = players
        .0
        .lock()
        .map_err(|_| window_error())?
        .clone()
        .ok_or_else(window_error)?;
    if enabled {
        let monitor = select(&app, &target)?;
        let p = monitor.position();
        let s = monitor.size();
        player.set_fullscreen_on_monitor(PhysicalPosition::new(
            f64::from(p.x) + f64::from(s.width) / 2.0,
            f64::from(p.y) + f64::from(s.height) / 2.0,
        ))
    } else {
        player.set_fullscreen(false)
    }
    .map_err(|_| window_error())
}

fn disappeared(target: &str, screens: impl Iterator<Item = String>) -> bool {
    screens.filter(|screen| screen == target).take(2).count() != 1
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        while app.get_webview_window("gm").is_some() {
            std::thread::sleep(Duration::from_secs(1));
            let Some(player) = app.get_webview_window("player") else {
                continue;
            };
            let Ok(monitors) = app.available_monitors() else {
                crate::projection::invalidate(&app, None);
                let _ = player.destroy();
                continue;
            };
            let state = app.state::<Players>();
            let lost = state
                .0
                .lock()
                .map(|mut selected| {
                    let lost = selected
                        .as_deref()
                        .is_some_and(|target| disappeared(target, monitors.iter().map(key)));
                    if lost {
                        *selected = None;
                    }
                    lost
                })
                .unwrap_or(true);
            if lost {
                crate::projection::invalidate(&app, None);
                let _ = player.hide();
                let _ = player.destroy();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguous_or_disconnected_display_requires_reselection() {
        assert!(disappeared("-1920,0", ["0,0".into()].into_iter()));
        assert!(disappeared(
            "-1920,0",
            ["-1920,0".into(), "-1920,0".into()].into_iter()
        ));
        assert!(!disappeared(
            "-1920,0",
            ["-1920,0".into(), "0,0".into()].into_iter()
        ));
    }
}
