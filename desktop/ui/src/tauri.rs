use js_sys::{Function, Promise, Reflect};
use serde::{Serialize, de::DeserializeOwned};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

fn tauri_obj() -> Option<JsValue> {
    let win = web_sys::window()?;
    let val = Reflect::get(&win, &JsValue::from_str("__TAURI__")).ok()?;
    if val.is_undefined() || val.is_null() {
        None
    } else {
        Some(val)
    }
}

fn format_js_error(val: JsValue) -> String {
    if let Some(s) = val.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&val, &JsValue::from_str("message"))
        && let Some(s) = msg.as_string()
    {
        return s;
    }
    format!("{val:?}")
}

pub async fn invoke<A: Serialize, R: DeserializeOwned>(cmd: &str, args: &A) -> Result<R, String> {
    let tauri = tauri_obj().ok_or_else(|| "Tauri runtime is not available".to_string())?;
    let core = Reflect::get(&tauri, &JsValue::from_str("core"))
        .map_err(|e| format!("Missing Tauri core: {}", format_js_error(e)))?;
    let invoke_fn = Reflect::get(&core, &JsValue::from_str("invoke"))
        .map_err(|e| format!("Missing invoke: {}", format_js_error(e)))?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri core.invoke is not a function".to_string())?;

    let js_args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let promise = invoke_fn
        .call2(&core, &JsValue::from_str(cmd), &js_args)
        .map_err(format_js_error)?
        .dyn_into::<Promise>()
        .map_err(|_| "invoke did not return a Promise".to_string())?;

    let res = JsFuture::from(promise).await.map_err(format_js_error)?;
    serde_wasm_bindgen::from_value(res).map_err(|e| e.to_string())
}

pub async fn invoke_unit<A: Serialize>(cmd: &str, args: &A) -> Result<(), String> {
    let tauri = tauri_obj().ok_or_else(|| "Tauri runtime is not available".to_string())?;
    let core = Reflect::get(&tauri, &JsValue::from_str("core")).map_err(format_js_error)?;
    let invoke_fn = Reflect::get(&core, &JsValue::from_str("invoke"))
        .map_err(format_js_error)?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri core.invoke is not a function".to_string())?;
    let js_args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let promise = invoke_fn
        .call2(&core, &JsValue::from_str(cmd), &js_args)
        .map_err(format_js_error)?
        .dyn_into::<Promise>()
        .map_err(|_| "invoke did not return a Promise".to_string())?;
    JsFuture::from(promise).await.map_err(format_js_error)?;
    Ok(())
}

/// Calls an invoke command that returns raw binary bytes (ArrayBuffer / Uint8Array).
pub async fn invoke_bytes<A: Serialize>(cmd: &str, args: &A) -> Result<Vec<u8>, String> {
    let tauri = tauri_obj().ok_or_else(|| "Tauri runtime is not available".to_string())?;
    let core = Reflect::get(&tauri, &JsValue::from_str("core")).map_err(format_js_error)?;
    let invoke_fn = Reflect::get(&core, &JsValue::from_str("invoke"))
        .map_err(format_js_error)?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri core.invoke is not a function".to_string())?;
    let js_args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let promise = invoke_fn
        .call2(&core, &JsValue::from_str(cmd), &js_args)
        .map_err(format_js_error)?
        .dyn_into::<Promise>()
        .map_err(|_| "invoke did not return a Promise".to_string())?;
    let res = JsFuture::from(promise).await.map_err(format_js_error)?;
    if let Ok(arr) = res.clone().dyn_into::<js_sys::ArrayBuffer>() {
        return Ok(js_sys::Uint8Array::new(&arr).to_vec());
    }
    if let Ok(u8arr) = res.clone().dyn_into::<js_sys::Uint8Array>() {
        return Ok(u8arr.to_vec());
    }
    serde_wasm_bindgen::from_value(res).map_err(|e| e.to_string())
}

/// Subscribes to a Tauri event for the lifetime of the window.
pub fn listen<T: DeserializeOwned + 'static>(
    event_name: &'static str,
    mut handler: impl FnMut(T) + 'static,
) {
    let Some(tauri) = tauri_obj() else { return };
    let Ok(event_ns) = Reflect::get(&tauri, &JsValue::from_str("event")) else {
        return;
    };
    let Ok(listen_fn) = Reflect::get(&event_ns, &JsValue::from_str("listen")) else {
        return;
    };
    let Ok(listen_fn) = listen_fn.dyn_into::<Function>() else {
        return;
    };

    let cb = Closure::wrap(Box::new(move |evt: JsValue| {
        if let Ok(payload) = Reflect::get(&evt, &JsValue::from_str("payload"))
            && let Ok(parsed) = serde_wasm_bindgen::from_value::<T>(payload)
        {
            handler(parsed);
        }
    }) as Box<dyn FnMut(JsValue)>);

    if let Ok(promise_val) = listen_fn.call2(
        &event_ns,
        &JsValue::from_str(event_name),
        cb.as_ref().unchecked_ref(),
    ) && let Ok(promise) = promise_val.dyn_into::<Promise>()
    {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = JsFuture::from(promise).await;
        });
    }
    cb.forget();
}

pub fn listen_empty(event_name: &'static str, mut handler: impl FnMut() + 'static) {
    let Some(tauri) = tauri_obj() else { return };
    let Ok(event_ns) = Reflect::get(&tauri, &JsValue::from_str("event")) else {
        return;
    };
    let Ok(listen_fn) = Reflect::get(&event_ns, &JsValue::from_str("listen")) else {
        return;
    };
    let Ok(listen_fn) = listen_fn.dyn_into::<Function>() else {
        return;
    };
    let cb = Closure::wrap(Box::new(move |_evt: JsValue| {
        handler();
    }) as Box<dyn FnMut(JsValue)>);

    if let Ok(promise_val) = listen_fn.call2(
        &event_ns,
        &JsValue::from_str(event_name),
        cb.as_ref().unchecked_ref(),
    ) && let Ok(promise) = promise_val.dyn_into::<Promise>()
    {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = JsFuture::from(promise).await;
        });
    }
    cb.forget();
}

pub async fn open_url(url: &str) -> Result<(), String> {
    #[derive(Serialize)]
    struct Args<'a> {
        url: &'a str,
    }
    // Try opener plugin JS global or fallback to window.open
    if let Some(tauri) = tauri_obj()
        && let Ok(opener) = Reflect::get(&tauri, &JsValue::from_str("opener"))
        && let Ok(open_fn) = Reflect::get(&opener, &JsValue::from_str("openUrl"))
        && let Ok(open_fn) = open_fn.dyn_into::<Function>()
        && let Ok(p) = open_fn.call1(&opener, &JsValue::from_str(url))
        && let Ok(promise) = p.dyn_into::<Promise>()
    {
        JsFuture::from(promise).await.map_err(format_js_error)?;
        return Ok(());
    }
    invoke_unit("plugin:opener|open_url", &Args { url }).await
}

pub fn set_tray_logical_size(width: f64, height: f64) {
    let Some(tauri) = tauri_obj() else { return };
    let Ok(win_ns) = Reflect::get(&tauri, &JsValue::from_str("window")) else {
        return;
    };
    let Ok(get_cur) = Reflect::get(&win_ns, &JsValue::from_str("getCurrentWindow")) else {
        return;
    };
    let Ok(get_cur) = get_cur.dyn_into::<Function>() else {
        return;
    };
    let Ok(cur) = get_cur.call0(&win_ns) else {
        return;
    };
    let Ok(set_size) = Reflect::get(&cur, &JsValue::from_str("setSize")) else {
        return;
    };
    let Ok(set_size) = set_size.dyn_into::<Function>() else {
        return;
    };
    let size = js_sys::Object::new();
    let _ = Reflect::set(
        &size,
        &JsValue::from_str("type"),
        &JsValue::from_str("Logical"),
    );
    let _ = Reflect::set(
        &size,
        &JsValue::from_str("width"),
        &JsValue::from_f64(width),
    );
    let _ = Reflect::set(
        &size,
        &JsValue::from_str("height"),
        &JsValue::from_f64(height),
    );
    let _ = set_size.call1(&cur, &size);
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(win) = web_sys::window() {
        let clip = win.navigator().clipboard();
        let p = clip.write_text(text);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = JsFuture::from(p).await;
        });
    }
}

pub fn apply_theme(theme: crate::types::Theme) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(root) = doc.document_element() else {
        return;
    };
    let dark = match theme {
        crate::types::Theme::Dark => true,
        crate::types::Theme::Light => false,
        crate::types::Theme::System => win
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches()),
    };
    let _ = root.set_attribute("data-theme", if dark { "dark" } else { "light" });
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

pub fn random_uuid() -> String {
    if let Some(win) = web_sys::window()
        && let Ok(crypto) = Reflect::get(&win, &JsValue::from_str("crypto"))
        && let Ok(fn_val) = Reflect::get(&crypto, &JsValue::from_str("randomUUID"))
        && let Ok(f) = fn_val.dyn_into::<Function>()
        && let Ok(res) = f.call0(&crypto)
        && let Some(s) = res.as_string()
    {
        return s;
    }
    format!("id-{}", js_sys::Date::now() as u64)
}

pub mod api {
    use super::*;
    use crate::types::*;
    use serde::Serialize;

    #[derive(Serialize)]
    struct Empty {}

    #[derive(Serialize)]
    struct SettingsArg<'a> {
        settings: &'a Settings,
    }

    #[derive(Serialize)]
    struct DownloadArg<'a> {
        id: &'a str,
        accelerator: Option<bool>,
    }

    #[derive(Serialize)]
    struct IdArg<'a> {
        id: &'a str,
    }

    #[derive(Serialize)]
    struct ImportArg<'a> {
        id: &'a str,
        path: &'a str,
    }

    #[derive(Serialize)]
    struct KindArg {
        kind: PermissionKind,
    }

    #[derive(Serialize)]
    struct RouteArg<'a> {
        route: Option<&'a str>,
    }

    #[derive(Serialize)]
    struct SpeakArg<'a> {
        text: &'a str,
        voice: Option<&'a str>,
        rate: Option<f64>,
    }

    #[derive(Serialize)]
    struct ExportTtsArg<'a> {
        text: &'a str,
        voice: Option<&'a str>,
        rate: Option<f64>,
        path: Option<&'a str>,
    }

    pub async fn get_status() -> Result<Status, String> {
        invoke("get_status", &Empty {}).await
    }
    pub async fn get_settings() -> Result<Settings, String> {
        invoke("get_settings", &Empty {}).await
    }
    pub async fn save_settings(settings: &Settings) -> Result<Settings, String> {
        invoke("save_settings", &SettingsArg { settings }).await
    }
    pub async fn list_input_devices() -> Result<Vec<InputDevice>, String> {
        invoke("list_input_devices", &Empty {}).await
    }
    pub async fn list_models() -> Result<Vec<ModelStatus>, String> {
        invoke("list_models", &Empty {}).await
    }
    pub async fn list_tts_models() -> Result<Vec<TtsModelStatus>, String> {
        invoke("list_tts_models", &Empty {}).await
    }
    pub async fn download_tts_model(id: &str) -> Result<(), String> {
        invoke_unit("download_tts_model", &IdArg { id }).await
    }
    pub async fn cancel_tts_download(id: &str) -> Result<(), String> {
        invoke_unit("cancel_tts_download", &IdArg { id }).await
    }
    pub async fn delete_tts_model(id: &str) -> Result<(), String> {
        invoke_unit("delete_tts_model", &IdArg { id }).await
    }
    pub async fn get_engine_status() -> Result<EngineStatus, String> {
        invoke("get_engine_status", &Empty {}).await
    }
    pub async fn unload_engine() -> Result<(), String> {
        invoke_unit("unload_engine", &Empty {}).await
    }
    pub async fn get_device_info() -> Result<DeviceReport, String> {
        invoke("get_device_info", &Empty {}).await
    }
    pub async fn download_model(id: &str, accelerator: Option<bool>) -> Result<(), String> {
        invoke_unit("download_model", &DownloadArg { id, accelerator }).await
    }
    pub async fn cancel_download(id: &str) -> Result<(), String> {
        invoke_unit("cancel_download", &IdArg { id }).await
    }
    pub async fn get_models_dir() -> Result<String, String> {
        invoke("get_models_dir", &Empty {}).await
    }
    pub async fn open_models_dir() -> Result<(), String> {
        invoke_unit("open_models_dir", &Empty {}).await
    }
    pub async fn import_model(id: &str, path: &str) -> Result<(), String> {
        invoke_unit("import_model", &ImportArg { id, path }).await
    }
    pub async fn delete_model(id: &str) -> Result<(), String> {
        invoke_unit("delete_model", &IdArg { id }).await
    }
    pub async fn get_history() -> Result<Vec<HistoryItem>, String> {
        invoke("get_history", &Empty {}).await
    }
    pub async fn get_stats() -> Result<Vec<StatsEntry>, String> {
        invoke("get_stats", &Empty {}).await
    }
    pub async fn delete_history_item(id: &str) -> Result<(), String> {
        invoke_unit("delete_history_item", &IdArg { id }).await
    }
    pub async fn clear_history() -> Result<(), String> {
        invoke_unit("clear_history", &Empty {}).await
    }
    pub async fn read_history_audio(id: &str) -> Result<Vec<u8>, String> {
        invoke_bytes("read_history_audio", &IdArg { id }).await
    }
    pub async fn reveal_history_audio(id: &str) -> Result<(), String> {
        invoke_unit("reveal_history_audio", &IdArg { id }).await
    }
    pub async fn toggle_dictation() -> Result<(), String> {
        invoke_unit("toggle_dictation", &Empty {}).await
    }
    pub async fn get_dictation_state() -> Result<DictationState, String> {
        invoke("get_dictation_state", &Empty {}).await
    }
    pub async fn get_permissions() -> Result<Vec<Permission>, String> {
        invoke("get_permissions", &Empty {}).await
    }
    pub async fn request_permission(kind: PermissionKind) -> Result<(), String> {
        invoke_unit("request_permission", &KindArg { kind }).await
    }
    pub async fn open_permission_settings(kind: PermissionKind) -> Result<(), String> {
        invoke_unit("open_permission_settings", &KindArg { kind }).await
    }
    pub async fn check_for_update() -> Result<UpdateInfo, String> {
        invoke("check_for_update", &Empty {}).await
    }
    pub async fn get_legacy_status() -> Result<LegacyStatus, String> {
        invoke("get_legacy_status", &Empty {}).await
    }
    pub async fn import_legacy() -> Result<ImportSummary, String> {
        invoke("import_legacy", &Empty {}).await
    }
    pub async fn open_main_window(route: Option<&str>) -> Result<(), String> {
        invoke_unit("open_main_window", &RouteArg { route }).await
    }
    pub async fn hide_tray_panel() -> Result<(), String> {
        invoke_unit("hide_tray_panel", &Empty {}).await
    }
    pub async fn quit_app() -> Result<(), String> {
        invoke_unit("quit_app", &Empty {}).await
    }
    pub async fn list_tts_voices() -> Result<Vec<TtsVoice>, String> {
        invoke("list_tts_voices", &Empty {}).await
    }
    pub async fn get_tts_status() -> Result<TtsStatus, String> {
        invoke("get_tts_status", &Empty {}).await
    }
    pub async fn speak_text(
        text: &str,
        voice: Option<&str>,
        rate: Option<f64>,
    ) -> Result<TtsStatus, String> {
        invoke("speak_text", &SpeakArg { text, voice, rate }).await
    }
    pub async fn stop_speaking() -> Result<(), String> {
        invoke_unit("stop_speaking", &Empty {}).await
    }
    pub async fn export_tts_audio(
        text: &str,
        voice: Option<&str>,
        rate: Option<f64>,
        path: Option<&str>,
    ) -> Result<String, String> {
        invoke(
            "export_tts_audio",
            &ExportTtsArg {
                text,
                voice,
                rate,
                path,
            },
        )
        .await
    }
    pub async fn popup_microphone_menu() -> Result<(), String> {
        invoke_unit("popup_microphone_menu", &Empty {}).await
    }
    pub async fn popup_mode_menu() -> Result<(), String> {
        invoke_unit("popup_mode_menu", &Empty {}).await
    }
    pub async fn popup_language_menu() -> Result<(), String> {
        invoke_unit("popup_language_menu", &Empty {}).await
    }
    pub async fn popup_model_menu() -> Result<(), String> {
        invoke_unit("popup_model_menu", &Empty {}).await
    }
}
