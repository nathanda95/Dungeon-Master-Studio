use crate::window_spike::require_label;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};
use tauri::{ipc::Channel, AppHandle, Emitter, EventTarget, Manager, State, WebviewWindow};

const COUNT: u32 = 180;
const PUBLIC: &str = "dms005-public";

#[derive(Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicState {
    stream_id: u32,
    revision: u32,
    value: u32,
}

#[derive(Default)]
struct Experiment {
    public: PublicState,
    observed: Option<PublicState>,
    running: bool,
    sent: HashMap<u32, Instant>,
    elapsed_ms: Vec<f64>,
    emitted: u32,
    duplicates: u32,
    gaps: u32,
    private_receipts: u32,
    error: Option<String>,
}

#[derive(Default)]
pub(crate) struct IpcState(Mutex<Experiment>);

impl IpcState {
    fn lock(&self) -> Result<MutexGuard<'_, Experiment>, &'static str> {
        self.0.lock().map_err(|_| "État IPC inaccessible.")
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Observation {
    Applied,
    Snapshot,
    Duplicate,
    Gap,
    Private,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Report {
    public: PublicState,
    observed: Option<PublicState>,
    running: bool,
    emitted: u32,
    samples: usize,
    p50_ms: Option<f64>,
    p95_ms: Option<f64>,
    duplicates: u32,
    gaps: u32,
    private_receipts: u32,
    error: Option<String>,
}

pub(crate) fn enabled(app: &AppHandle) -> bool {
    app.config().identifier == "com.nathanda95.dungeon-master-studio.ipc-spike"
}

fn guard(window: &WebviewWindow, expected: &str) -> Result<(), &'static str> {
    require_label(window.label(), expected)?;
    if enabled(window.app_handle()) {
        Ok(())
    } else {
        Err("Banc d’essai IPC inactif.")
    }
}

#[tauri::command]
pub(crate) fn ipc_snapshot(
    window: WebviewWindow,
    state: State<'_, IpcState>,
    attach: bool,
) -> Result<PublicState, &'static str> {
    guard(&window, "player")?;
    let mut data = state.lock()?;
    if attach {
        data.public.stream_id = data.public.stream_id.checked_add(1).ok_or("Flux épuisé.")?;
        data.public.revision = 0;
        data.observed = None;
        data.sent.clear();
        data.running = false;
    }
    Ok(data.public)
}

#[tauri::command]
pub(crate) fn ipc_observe(
    window: WebviewWindow,
    state: State<'_, IpcState>,
    stream_id: u32,
    revision: u32,
    value: u32,
    kind: Observation,
) -> Result<(), &'static str> {
    guard(&window, "player")?;
    let mut data = state.lock()?;
    if stream_id != data.public.stream_id || revision > data.public.revision {
        return Ok(());
    }
    match kind {
        Observation::Duplicate => data.duplicates = data.duplicates.saturating_add(1),
        Observation::Gap => data.gaps = data.gaps.saturating_add(1),
        Observation::Private => data.private_receipts = data.private_receipts.saturating_add(1),
        Observation::Applied | Observation::Snapshot => {
            if matches!(kind, Observation::Applied) {
                if let Some(sent) = data.sent.remove(&revision) {
                    data.elapsed_ms.push(sent.elapsed().as_secs_f64() * 1000.0);
                }
            }
            if data.observed.is_none_or(|old| old.revision <= revision) {
                data.observed = Some(PublicState {
                    stream_id,
                    revision,
                    value,
                });
            }
        }
    }
    Ok(())
}

fn exercise(app: &AppHandle, stream_id: u32) -> Result<(), String> {
    let state = app.state::<IpcState>();
    let start = Instant::now();
    for step in 1..=COUNT + 4 {
        thread::sleep(
            (start + Duration::from_secs_f64(f64::from(step) / 30.0))
                .saturating_duration_since(Instant::now()),
        );
        if app.get_webview_window("player").is_none() {
            return Err("Fenêtre joueurs fermée pendant l’essai.".into());
        }
        let public = {
            let mut data = state.lock()?;
            if data.public.stream_id != stream_id {
                return Ok(());
            }
            data.public.revision += 1;
            data.public.value += 1;
            if step == 3 {
                continue;
            }
            let revision = data.public.revision;
            if step > 4 {
                data.sent.insert(revision, Instant::now());
            }
            data.emitted += if step == 1 { 2 } else { 1 };
            data.public
        };
        let send = || app.emit_to(EventTarget::webview_window("player"), PUBLIC, public);
        send().map_err(|error| error.to_string())?;
        if step == 1 {
            send().map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn ipc_run(
    window: WebviewWindow,
    app: AppHandle,
    private_channel: Channel<String>,
) -> Result<(), String> {
    guard(&window, "gm")?;
    let state = app.state::<IpcState>();
    let stream = {
        let mut data = state.lock()?;
        if data.running || data.observed.is_none() || app.get_webview_window("player").is_none() {
            return Err("Attendez la connexion de player et la fin de l’essai précédent.".into());
        }
        let public = data.public;
        if public.value > u32::MAX - COUNT - 4 || public.revision > u32::MAX - COUNT - 4 {
            return Err("Compteur épuisé. Relancez le banc d’essai.".into());
        }
        let observed = data.observed;
        *data = Experiment {
            public,
            observed,
            running: true,
            ..Experiment::default()
        };
        public.stream_id
    };
    thread::spawn(move || {
        let outcome = private_channel
            .send("Sonde privée synthétique".into())
            .map_err(|error| error.to_string())
            .and_then(|_| exercise(&app, stream));
        if let Ok(mut data) = app.state::<IpcState>().lock() {
            if data.public.stream_id == stream {
                data.running = false;
                data.error = outcome.err();
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub(crate) fn ipc_report(
    window: WebviewWindow,
    state: State<'_, IpcState>,
) -> Result<Report, &'static str> {
    guard(&window, "gm")?;
    let data = state.lock()?;
    let mut samples = data.elapsed_ms.clone();
    samples.sort_by(f64::total_cmp);
    let percentile = |percentage: usize| {
        let rank = (samples.len() * percentage).div_ceil(100);
        rank.checked_sub(1).map(|index| samples[index])
    };
    Ok(Report {
        public: data.public,
        observed: data.observed,
        running: data.running,
        emitted: data.emitted,
        samples: samples.len(),
        p50_ms: percentile(50),
        p95_ms: percentile(95),
        duplicates: data.duplicates,
        gaps: data.gaps,
        private_receipts: data.private_receipts,
        error: data.error.clone(),
    })
}
