//! Commands the UI calls through `invoke`.
//!
//! All are async so they run off the main thread: shortcut registration waits
//! on the main thread, and on Windows the audio APIs can't be used from it.
//! Work that can block for a while, like waiting for the engine, runs on the
//! blocking thread pool so it doesn't hold up other commands.

use std::time::Duration;

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewWindow,
    ipc::Response,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
};
use tauri_plugin_opener::OpenerExt;

use crate::{
    AppState, LockExt,
    audio::{self, InputDevice},
    device::{self, DeviceInfo, Recommendation},
    dictation::{DictationState, Event},
    history::{HistoryItem, StatsEntry},
    legacy::{self, ImportSummary, V1Data},
    models::{ModelStatus, TtsModelStatus},
    platform::{self, Permission, PermissionKind},
    settings::Settings,
    tray,
    tts::{self, TtsStatus, TtsVoice},
    webview,
};

type CommandResult<T> = Result<T, String>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    os: &'static str,
    version: String,
    setup_notes: Vec<String>,
    hotkey_error: Option<String>,
    /// Single-modifier hotkeys this OS supports, e.g. "Fn".
    modifier_hotkeys: &'static [&'static str],
}

#[tauri::command]
pub async fn get_status(app: AppHandle, state: State<'_, AppState>) -> CommandResult<Status> {
    Ok(Status {
        os: std::env::consts::OS,
        version: app.package_info().version.to_string(),
        setup_notes: platform::setup_notes(),
        hotkey_error: state.hotkey_error.lock_unpoisoned().clone(),
        modifier_hotkeys: platform::MODIFIER_HOTKEYS,
    })
}

// ---- Settings ----

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> CommandResult<Settings> {
    Ok(state.settings())
}

#[tauri::command]
pub async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> CommandResult<Settings> {
    let previous = state.settings();
    let hotkey_changed = settings.hotkey != previous.hotkey;

    if hotkey_changed {
        let registered =
            state
                .controller
                .register_hotkey(&app, &settings.hotkey, Some(&previous.hotkey));
        if let Err(e) = registered {
            // Put the old hotkey back so dictation keeps working.
            let _ = state
                .controller
                .register_hotkey(&app, &previous.hotkey, None);
            return Err(e);
        }
    }
    if let Err(e) = state.replace_settings(settings.clone()) {
        // Keep the registered hotkey in step with the saved settings.
        if hotkey_changed {
            let _ =
                state
                    .controller
                    .register_hotkey(&app, &previous.hotkey, Some(&settings.hotkey));
        }
        return Err(e);
    }
    if hotkey_changed {
        *state.hotkey_error.lock_unpoisoned() = None;
    }
    if settings.on_demand_memory {
        if !previous.on_demand_memory || settings.selected_model != previous.selected_model {
            // Switching on immediately drops both kinds of resident state:
            // in-process weights and any pre-warm worker.
            state.unload_model(&app);
        } else {
            state.unload_in_process_model(&app);
            state.workers.cancel_prewarm();
        }
        // Only hidden windows are blanked; the settings window stays usable.
        webview::reclaim_idle(&app);
    } else {
        if previous.on_demand_memory {
            state.workers.cancel_active();
            webview::restore_all(&app);
        }
        state.workers.cancel_prewarm();
        if previous.on_demand_memory || settings.selected_model != previous.selected_model {
            state.warm_up(&app, &settings.selected_model);
        }
    }
    if settings.show_tray_icon != previous.show_tray_icon {
        if let Some(tray) = app.tray_by_id(tray::TRAY_ID) {
            let _ = tray.set_visible(settings.show_tray_icon);
        }
        let main_visible = app
            .get_webview_window("main")
            .and_then(|w| w.is_visible().ok())
            .unwrap_or(true);
        platform::sync_dock_icon_for_app(&app, main_visible, settings.show_tray_icon);
    }
    state.controller.send(Event::RefreshPill);
    let _ = app.emit("settings-changed", ());
    Ok(settings)
}

#[tauri::command]
pub async fn list_input_devices() -> CommandResult<Vec<InputDevice>> {
    Ok(audio::list_input_devices())
}

// ---- Models ----

#[tauri::command]
pub async fn list_models(state: State<'_, AppState>) -> CommandResult<Vec<ModelStatus>> {
    Ok(state.models.statuses())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    loaded: Option<String>,
    loading: Option<String>,
    /// Model resident in the short-lived worker, if one is active.
    worker: Option<String>,
    /// Number of hidden WebViews currently parked at about:blank.
    webviews_reclaimed: usize,
}

#[tauri::command]
pub async fn get_engine_status(state: State<'_, AppState>) -> CommandResult<EngineStatus> {
    let loading = state.loading_model().map(str::to_string);
    let loaded = state
        .engine
        .try_lock_unpoisoned()
        .and_then(|engine| engine.loaded_model().map(str::to_string));
    Ok(EngineStatus {
        loaded,
        loading,
        worker: state.workers.active_model().map(str::to_string),
        webviews_reclaimed: webview::reclaimed_count(),
    })
}

#[tauri::command]
pub async fn unload_engine(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    let unload_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        unload_app.state::<AppState>().unload_model(&unload_app);
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = state;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceReport {
    device: DeviceInfo,
    recommendation: Recommendation,
    tts_recommendation: Recommendation,
}

#[tauri::command]
pub async fn get_device_info(state: State<'_, AppState>) -> CommandResult<DeviceReport> {
    let device = state.device().clone();
    let language = state.settings().language;
    Ok(DeviceReport {
        recommendation: device::recommend(&device, &language),
        tts_recommendation: device::recommend_tts(&device),
        device,
    })
}

#[tauri::command]
pub async fn list_tts_models(state: State<'_, AppState>) -> CommandResult<Vec<TtsModelStatus>> {
    Ok(state.models.tts_statuses())
}

#[tauri::command]
pub async fn download_tts_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    let _ = app.emit("tts-models-changed", ());
    let result = state
        .models
        .download_tts(&id, |progress| {
            let _ = app.emit("model-progress", progress);
        })
        .await;
    let _ = app.emit("tts-models-changed", ());
    result?;

    let mut settings = state.settings();
    settings.selected_tts_model = id;
    state.replace_settings(settings)?;
    let _ = app.emit("settings-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn cancel_tts_download(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    state.models.cancel(&id);
    Ok(())
}

#[tauri::command]
pub async fn delete_tts_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    state.models.delete_tts(&id)?;
    let mut settings = state.settings();
    if settings.selected_tts_model == id {
        settings.selected_tts_model = "tts-system-local".to_string();
        state.replace_settings(settings)?;
        let _ = app.emit("settings-changed", ());
    }
    let _ = app.emit("tts-models-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    accelerator: Option<bool>,
) -> CommandResult<()> {
    let _ = app.emit("models-changed", ());
    let result = state
        .models
        .download(&id, accelerator, |progress| {
            let _ = app.emit("model-progress", progress);
        })
        .await;
    let _ = app.emit("models-changed", ());
    result?;

    // The first downloaded model becomes the selected one.
    let mut settings = state.settings();
    if settings.selected_model.is_empty() {
        settings.selected_model = id.clone();
        state.replace_settings(settings.clone())?;
        let _ = app.emit("settings-changed", ());
    }
    if settings.selected_model == id && !settings.on_demand_memory {
        state.warm_up(&app, &id);
    }
    Ok(())
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    state.models.cancel(&id);
    Ok(())
}

#[tauri::command]
pub async fn get_models_dir(state: State<'_, AppState>) -> CommandResult<String> {
    Ok(state.models.dir().to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn open_models_dir(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    let dir = state.models.dir().to_path_buf();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> CommandResult<()> {
    let import_app = app.clone();
    let import_id = id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = import_app.state::<AppState>();
        state
            .models
            .import_local(&import_id, std::path::Path::new(&path))
    })
    .await
    .map_err(|e| e.to_string())??;

    let _ = app.emit("models-changed", ());
    let mut settings = state.settings();
    if settings.selected_model.is_empty() {
        settings.selected_model = id.clone();
        state.replace_settings(settings.clone())?;
        let _ = app.emit("settings-changed", ());
    }
    if settings.selected_model == id && !settings.on_demand_memory {
        state.warm_up(&app, &id);
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_model(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    // Waits for any transcription using the model to finish.
    let unload_app = app.clone();
    let unload_id = id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = unload_app.state::<AppState>();
        if state.loading_model() == Some(unload_id.as_str()) {
            state.invalidate_model_load(&unload_app);
        }
        let mut engine = state.engine.lock_unpoisoned();
        if engine.loaded_model() == Some(unload_id.as_str()) {
            engine.unload();
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    state.models.delete(&id)?;
    let mut settings = state.settings();
    if settings.selected_model == id {
        settings.selected_model.clear();
        state.replace_settings(settings)?;
        let _ = app.emit("settings-changed", ());
    }
    let _ = app.emit("models-changed", ());
    let _ = app.emit("engine-changed", ());
    Ok(())
}

// ---- History ----

#[tauri::command]
pub async fn get_history(state: State<'_, AppState>) -> CommandResult<Vec<HistoryItem>> {
    Ok(state.history.lock_unpoisoned().items().to_vec())
}

#[tauri::command]
pub async fn get_stats(state: State<'_, AppState>) -> CommandResult<Vec<StatsEntry>> {
    Ok(state.history.lock_unpoisoned().stats().to_vec())
}

#[tauri::command]
pub async fn delete_history_item(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    state.history.lock_unpoisoned().delete(&id)?;
    let _ = app.emit("history-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn clear_history(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    state.history.lock_unpoisoned().clear()?;
    let _ = app.emit("history-changed", ());
    Ok(())
}

/// Returns the WAV bytes of an item's recording for playback.
#[tauri::command]
pub async fn read_history_audio(state: State<'_, AppState>, id: String) -> CommandResult<Response> {
    let path = state
        .history
        .lock_unpoisoned()
        .audio_path(&id)
        .ok_or("The recording for this transcript is missing")?;
    let bytes = tokio::fs::read(path).await.map_err(|e| e.to_string())?;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub async fn reveal_history_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    let path = state
        .history
        .lock_unpoisoned()
        .audio_path(&id)
        .ok_or("The recording for this transcript is missing")?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

// ---- Dictation ----

/// Starts or stops recording, as if the hotkey was pressed in toggle mode.
#[tauri::command]
pub async fn toggle_dictation(state: State<'_, AppState>) -> CommandResult<()> {
    state.controller.send(Event::Toggle);
    Ok(())
}

#[tauri::command]
pub async fn get_dictation_state(state: State<'_, AppState>) -> CommandResult<DictationState> {
    Ok(state.dictation_state.lock_unpoisoned().clone())
}

// ---- SpeakType 1 ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyStatus {
    /// SpeakType 1's data on this computer, if there is any.
    available: Option<LegacyData>,
    /// What was brought over at first launch. Reported once.
    imported: Option<ImportSummary>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyData {
    transcripts: usize,
    dictionary: usize,
}

fn read_legacy(app: &AppHandle) -> CommandResult<Option<V1Data>> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    match legacy::preferences_path(&home) {
        Some(path) => V1Data::read(&path),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn get_legacy_status(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<LegacyStatus> {
    let available = read_legacy(&app)?
        .filter(|data| data.transcripts() > 0 || data.dictionary_len() > 0)
        .map(|data| LegacyData {
            transcripts: data.transcripts(),
            dictionary: data.dictionary_len(),
        });
    Ok(LegacyStatus {
        available,
        imported: state.legacy_import.lock_unpoisoned().take(),
    })
}

/// Adds SpeakType 1's history and dictionary entries that aren't here yet.
/// Settings are left alone, since they may have been changed here since.
#[tauri::command]
pub async fn import_legacy(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<ImportSummary> {
    let data = read_legacy(&app)?.ok_or("There's no SpeakType 1 data on this computer")?;
    let transcripts = data.import_history(&mut state.history.lock_unpoisoned())?;
    let mut settings = state.settings();
    let dictionary = data.import_dictionary(&mut settings);
    if dictionary > 0 || !settings.has_imported_v1 {
        settings.has_imported_v1 = true;
        state.replace_settings(settings)?;
        let _ = app.emit("settings-changed", ());
    }
    if transcripts > 0 {
        let _ = app.emit("history-changed", ());
    }
    Ok(ImportSummary {
        transcripts,
        dictionary,
        settings: false,
    })
}

// ---- Permissions ----

#[tauri::command]
pub async fn get_permissions() -> CommandResult<Vec<Permission>> {
    Ok(platform::permissions())
}

#[tauri::command]
pub async fn request_permission(app: AppHandle, kind: PermissionKind) -> CommandResult<()> {
    // The macOS prompts must be shown from the main thread.
    app.run_on_main_thread(move || platform::request_permission(kind))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_permission_settings(app: AppHandle, kind: PermissionKind) -> CommandResult<()> {
    let url = platform::permission_settings_url(kind).ok_or("No settings page for this")?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

// ---- Updates ----

const RELEASES_URL: &str = "https://api.github.com/repos/yoursexybhavya/typer/releases/latest";
/// Keeps a stalled connection from leaving the check pending forever.
const UPDATE_CHECK_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    available: bool,
    current_version: String,
    latest_version: String,
    notes: String,
    url: String,
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> CommandResult<UpdateInfo> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
        #[serde(default)]
        body: String,
        html_url: String,
    }
    let release: Release = reqwest::Client::new()
        .get(RELEASES_URL)
        .header("User-Agent", "Typer")
        .header("Accept", "application/vnd.github+json")
        .timeout(UPDATE_CHECK_TIMEOUT)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Couldn't check for updates: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Couldn't read the update info: {e}"))?;

    let current = app.package_info().version.to_string();
    let latest = release.tag_name.trim_start_matches('v').to_string();
    Ok(UpdateInfo {
        available: is_newer(&latest, &current),
        current_version: current,
        latest_version: latest,
        notes: release.body,
        url: release.html_url,
    })
}

/// Compares dotted version numbers, ignoring anything after a `-`. Missing or
/// unreadable parts count as 0.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        let release = v.split_once('-').map_or(v, |(release, _)| release);
        release
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (parse(candidate), parse(current));
    let part = |parts: &[u64], i: usize| parts.get(i).copied().unwrap_or(0);
    (0..a.len().max(b.len()))
        .map(|i| (part(&a, i), part(&b, i)))
        .find(|(x, y)| x != y)
        .is_some_and(|(x, y)| x > y)
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("1.0.21", "1.0.9"));
        assert!(is_newer("2.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0"));
        assert!(!is_newer("1.0.20", "2.0.0-beta"));
    }

    #[test]
    fn equal_and_older_versions_are_not_newer() {
        assert!(!is_newer("2.0.0", "2.0.0"));
        assert!(!is_newer("1.9.9", "2.0.0"));
        assert!(!is_newer("", ""));
    }

    #[test]
    fn ignores_pre_release_suffixes() {
        assert!(!is_newer("2.0.0-alpha.5", "2.0.0"));
        assert!(is_newer("2.0.1-beta", "2.0.0"));
        assert!(is_newer("2.1", "2.0.0-alpha.5"));
    }
}

// ---- Windows ----

/// Opens the main window, optionally on a screen such as "settings" or "history".
#[tauri::command]
pub async fn open_main_window(app: AppHandle, route: Option<String>) -> CommandResult<()> {
    tray::open_main_window(&app, route.as_deref());
    Ok(())
}

#[tauri::command]
pub async fn hide_tray_panel(app: AppHandle) -> CommandResult<()> {
    tray::hide_panel(&app);
    Ok(())
}

#[tauri::command]
pub async fn quit_app(app: AppHandle) -> CommandResult<()> {
    app.state::<AppState>().workers.cancel_active();
    app.exit(0);
    Ok(())
}

// ---- Text to Speech ----

#[tauri::command]
pub async fn list_tts_voices() -> CommandResult<Vec<TtsVoice>> {
    tauri::async_runtime::spawn_blocking(tts::list_voices)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_tts_status(state: State<'_, AppState>) -> CommandResult<TtsStatus> {
    Ok(state.tts.status())
}

#[tauri::command]
pub async fn speak_text(
    app: AppHandle,
    state: State<'_, AppState>,
    text: String,
    voice: Option<String>,
    rate: Option<f64>,
) -> CommandResult<TtsStatus> {
    state
        .tts
        .speak(&app, &text, voice.as_deref(), rate.unwrap_or(1.0))
}

#[tauri::command]
pub async fn stop_speaking(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    state.tts.stop(&app)
}

#[tauri::command]
pub async fn export_tts_audio(
    app: AppHandle,
    text: String,
    voice: Option<String>,
    rate: Option<f64>,
    path: Option<String>,
) -> CommandResult<String> {
    let output_dir = app
        .path()
        .audio_dir()
        .or_else(|_| app.path().app_data_dir())
        .map_err(|e| e.to_string())?
        .join("Typer");
    let custom_path = path.map(std::path::PathBuf::from);
    let saved = tauri::async_runtime::spawn_blocking(move || {
        tts::export_audio(
            &text,
            voice.as_deref(),
            rate.unwrap_or(1.0),
            &output_dir,
            custom_path.as_deref(),
        )
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(saved.to_string_lossy().into_owned())
}

// ---- Native Popup Menus (used by Pill & TrayPanel) ----

#[tauri::command]
pub async fn popup_microphone_menu(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let current = state.settings().input_device;
    let devices = audio::list_input_devices();
    let menu = Menu::new(&app).map_err(|e| e.to_string())?;
    let default_item = CheckMenuItem::with_id(
        &app,
        "pop:mic:",
        "System default",
        true,
        current.is_empty(),
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    menu.append(&default_item).map_err(|e| e.to_string())?;
    if !devices.is_empty() {
        let sep = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
        menu.append(&sep).map_err(|e| e.to_string())?;
        for dev in devices {
            let item = CheckMenuItem::with_id(
                &app,
                format!("pop:mic:{}", dev.id),
                dev.name,
                true,
                dev.id == current,
                None::<&str>,
            )
            .map_err(|e| e.to_string())?;
            menu.append(&item).map_err(|e| e.to_string())?;
        }
    }
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn popup_mode_menu(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let mode = state.settings().recording_mode;
    let hold = CheckMenuItem::with_id(
        &app,
        "pop:mode:hold",
        "Hold to talk",
        true,
        mode == crate::settings::RecordingMode::Hold,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let toggle = CheckMenuItem::with_id(
        &app,
        "pop:mode:toggle",
        "Toggle on and off",
        true,
        mode == crate::settings::RecordingMode::Toggle,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let menu = Menu::with_items(&app, &[&hold, &toggle]).map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn popup_language_menu(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let settings = state.settings();
    let menu = Menu::new(&app).map_err(|e| e.to_string())?;
    let auto_item = CheckMenuItem::with_id(
        &app,
        "pop:lang:auto",
        "Detect automatically",
        true,
        settings.language == "auto",
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    menu.append(&auto_item).map_err(|e| e.to_string())?;
    let sep = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    menu.append(&sep).map_err(|e| e.to_string())?;

    let quick_langs = [
        ("en", "English"),
        ("es", "Spanish"),
        ("fr", "French"),
        ("de", "German"),
        ("hi", "Hindi"),
        ("pt", "Portuguese"),
        ("ja", "Japanese"),
        ("zh", "Chinese"),
        ("ru", "Russian"),
        ("ar", "Arabic"),
    ];
    for (code, name) in quick_langs {
        let item = CheckMenuItem::with_id(
            &app,
            format!("pop:lang:{code}"),
            name,
            true,
            settings.language == code,
            None::<&str>,
        )
        .map_err(|e| e.to_string())?;
        menu.append(&item).map_err(|e| e.to_string())?;
    }
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn popup_model_menu(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let current = state.settings().selected_model;
    let downloaded: Vec<_> = state
        .models
        .statuses()
        .into_iter()
        .filter(|m| m.downloaded)
        .collect();
    let menu = Menu::new(&app).map_err(|e| e.to_string())?;
    for m in &downloaded {
        let item = CheckMenuItem::with_id(
            &app,
            format!("pop:model:{}", m.info.id),
            m.info.name,
            true,
            m.info.id == current,
            None::<&str>,
        )
        .map_err(|e| e.to_string())?;
        menu.append(&item).map_err(|e| e.to_string())?;
    }
    if !downloaded.is_empty() {
        let sep = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
        menu.append(&sep).map_err(|e| e.to_string())?;
    }
    let manage = MenuItem::with_id(
        &app,
        "pop:open_models",
        "Manage models…",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    menu.append(&manage).map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

pub fn handle_popup_menu_event(app: &AppHandle, id: &str) {
    let Some(rest) = id.strip_prefix("pop:") else {
        return;
    };
    let state = app.state::<AppState>();
    let mut settings = state.settings();
    if let Some(dev_id) = rest.strip_prefix("mic:") {
        settings.input_device = dev_id.to_string();
    } else if let Some(mode) = rest.strip_prefix("mode:") {
        settings.recording_mode = match mode {
            "toggle" => crate::settings::RecordingMode::Toggle,
            _ => crate::settings::RecordingMode::Hold,
        };
    } else if let Some(lang) = rest.strip_prefix("lang:") {
        if lang != "auto" {
            settings.recent_languages.retain(|c| c != lang);
            settings.recent_languages.insert(0, lang.to_string());
            settings.recent_languages.truncate(5);
        }
        settings.language = lang.to_string();
    } else if let Some(model_id) = rest.strip_prefix("model:") {
        let changed = settings.selected_model != model_id;
        settings.selected_model = model_id.to_string();
        if state.replace_settings(settings).is_ok() {
            if changed {
                state.warm_up(app, model_id);
            }
            let _ = app.emit("settings-changed", ());
        }
        return;
    } else if rest == "open_models" {
        tray::open_main_window(app, Some("models"));
        return;
    } else {
        return;
    }
    if state.replace_settings(settings).is_ok() {
        state.controller.send(Event::RefreshPill);
        let _ = app.emit("settings-changed", ());
    }
}
