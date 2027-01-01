use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use std::collections::HashMap;
use wasm_bindgen_futures::spawn_local;

use crate::tauri::{api, apply_theme, listen, listen_empty};
use crate::types::*;

#[derive(Clone, Copy)]
pub struct AppStore {
    pub settings: RwSignal<Option<Settings>>,
    pub status: RwSignal<Option<Status>>,
    pub models: RwSignal<Vec<ModelStatus>>,
    pub tts_models: RwSignal<Vec<TtsModelStatus>>,
    pub progress: RwSignal<HashMap<String, DownloadProgress>>,
    pub download_errors: RwSignal<HashMap<String, String>>,
    pub engine_status: RwSignal<EngineStatus>,
    pub dictation_state: RwSignal<DictationState>,
    pub tts_status: RwSignal<TtsStatus>,
    pub history: RwSignal<Vec<HistoryItem>>,
    pub stats: RwSignal<Vec<StatsEntry>>,
    pub device_report: RwSignal<Option<DeviceReport>>,
    pub startup_error: RwSignal<Option<String>>,
    pub toast: RwSignal<Option<(String, bool)>>,
}

impl AppStore {
    pub fn new() -> Self {
        let store = Self {
            settings: RwSignal::new(None),
            status: RwSignal::new(None),
            models: RwSignal::new(Vec::new()),
            tts_models: RwSignal::new(Vec::new()),
            progress: RwSignal::new(HashMap::new()),
            download_errors: RwSignal::new(HashMap::new()),
            engine_status: RwSignal::new(EngineStatus::default()),
            dictation_state: RwSignal::new(DictationState::default()),
            tts_status: RwSignal::new(TtsStatus::default()),
            history: RwSignal::new(Vec::new()),
            stats: RwSignal::new(Vec::new()),
            device_report: RwSignal::new(None),
            startup_error: RwSignal::new(None),
            toast: RwSignal::new(None),
        };

        store.start();

        // Reactive event listeners from Tauri backend
        listen::<DownloadProgress>("model-progress", move |p| {
            store.progress.update(|map| {
                map.insert(p.id.clone(), p);
            });
        });
        listen_empty("models-changed", move || store.refresh_models());
        listen_empty("tts-models-changed", move || store.refresh_tts_models());
        listen_empty("settings-changed", move || {
            store.refresh_settings();
            store.refresh_device();
        });
        listen_empty("engine-changed", move || store.refresh_engine());
        listen_empty("history-changed", move || store.refresh_history());
        listen::<DictationState>("dictation-state", move |s| store.dictation_state.set(s));
        listen::<String>("dictation-notice", move |msg| store.show_toast(msg, true));
        listen_empty("tts-changed", move || store.refresh_tts());

        store
    }

    pub fn start(self) {
        self.startup_error.set(None);
        spawn_local(async move {
            for attempt in 1..=20 {
                match (
                    api::get_settings().await,
                    api::get_status().await,
                    api::list_models().await,
                ) {
                    (Ok(s), Ok(st), Ok(m)) => {
                        apply_theme(s.theme);
                        self.settings.set(Some(s));
                        self.status.set(Some(st));
                        self.models.set(m);
                        self.refresh_tts_models();
                        self.refresh_history();
                        self.refresh_engine();
                        self.refresh_device();
                        self.refresh_tts();
                        if let Ok(ds) = api::get_dictation_state().await {
                            self.dictation_state.set(ds);
                        }
                        return;
                    }
                    (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => {
                        if attempt >= 20 {
                            self.startup_error.set(Some(e));
                            return;
                        }
                        TimeoutFuture::new(150).await;
                    }
                }
            }
        });
    }

    pub fn show_toast(self, msg: impl Into<String>, is_error: bool) {
        let message = msg.into();
        self.toast.set(Some((message.clone(), is_error)));
        spawn_local(async move {
            TimeoutFuture::new(3200).await;
            self.toast.update(|cur| {
                if cur.as_ref().is_some_and(|(m, _)| m == &message) {
                    *cur = None;
                }
            });
        });
    }

    pub fn refresh_models(self) {
        spawn_local(async move {
            if let Ok(m) = api::list_models().await {
                self.models.set(m);
            }
        });
    }

    pub fn refresh_tts_models(self) {
        spawn_local(async move {
            if let Ok(m) = api::list_tts_models().await {
                self.tts_models.set(m);
            }
        });
    }

    pub fn refresh_settings(self) {
        spawn_local(async move {
            if let Ok(s) = api::get_settings().await {
                apply_theme(s.theme);
                self.settings.set(Some(s));
            }
        });
    }

    pub fn refresh_status(self) {
        spawn_local(async move {
            if let Ok(st) = api::get_status().await {
                self.status.set(Some(st));
            }
        });
    }

    pub fn refresh_engine(self) {
        spawn_local(async move {
            if let Ok(es) = api::get_engine_status().await {
                self.engine_status.set(es);
            }
        });
    }

    pub fn refresh_history(self) {
        spawn_local(async move {
            if let (Ok(items), Ok(stats)) = (api::get_history().await, api::get_stats().await) {
                self.history.set(items);
                self.stats.set(stats);
            }
        });
    }

    pub fn refresh_device(self) {
        spawn_local(async move {
            if let Ok(rep) = api::get_device_info().await {
                self.device_report.set(Some(rep));
            }
        });
    }

    pub fn refresh_tts(self) {
        spawn_local(async move {
            if let Ok(ts) = api::get_tts_status().await {
                self.tts_status.set(ts);
            }
        });
    }

    pub fn save_settings_with(self, patch: impl FnOnce(&mut Settings) + 'static) {
        let Some(current) = self.settings.get_untracked() else {
            return;
        };
        let mut next = current.clone();
        patch(&mut next);
        apply_theme(next.theme);
        self.settings.set(Some(next.clone()));
        let hotkey_changed = next.hotkey != current.hotkey;
        spawn_local(async move {
            match api::save_settings(&next).await {
                Ok(saved) => {
                    apply_theme(saved.theme);
                    self.settings.set(Some(saved));
                    if hotkey_changed {
                        self.refresh_status();
                    }
                }
                Err(e) => {
                    apply_theme(current.theme);
                    self.settings.set(Some(current));
                    self.show_toast(e, true);
                }
            }
        });
    }

    pub fn download_model(self, id: String, accelerator: Option<bool>) {
        self.download_errors.update(|e| {
            e.remove(&id);
        });
        let id_clone = id.clone();
        spawn_local(async move {
            if let Err(err) = api::download_model(&id_clone, accelerator).await
                && !err.contains("cancelled")
            {
                self.download_errors.update(|e| {
                    e.insert(id_clone.clone(), err);
                });
            }
            self.progress.update(|p| {
                p.remove(&id_clone);
            });
            self.refresh_models();
        });
    }

    pub fn download_tts_model(self, id: String) {
        self.download_errors.update(|e| {
            e.remove(&id);
        });
        let id_clone = id.clone();
        spawn_local(async move {
            if let Err(err) = api::download_tts_model(&id_clone).await
                && !err.contains("cancelled")
            {
                self.download_errors.update(|e| {
                    e.insert(id_clone.clone(), err);
                });
            }
            self.progress.update(|p| {
                p.remove(&id_clone);
            });
            self.refresh_tts_models();
        });
    }
}

pub fn provide_store() -> AppStore {
    let store = AppStore::new();
    provide_context(store);
    store
}

pub fn use_store() -> AppStore {
    expect_context::<AppStore>()
}
