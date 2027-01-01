use gloo_timers::callback::Interval;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    TYPING_WORDS_PER_MINUTE, format_clock, format_number, format_relative, hotkey_parts,
    language_name, start_of_day_ms,
};
use crate::icons::{Icon, IconKind, LogoMark, ProviderLogo};
use crate::tauri::{
    api, apply_theme, copy_to_clipboard, listen, listen_empty, now_ms, set_tray_logical_size,
};
use crate::types::{
    DictationState, EngineStatus, HistoryItem, InputDevice, ModelStatus, RecordingMode, Settings,
    StatsEntry,
};
use crate::ui::{IconButton, Spinner};

const PANEL_WIDTH: f64 = 356.0;

#[component]
pub fn TrayPanel() -> impl IntoView {
    if let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
        && let Some(root) = doc.document_element()
    {
        let _ = root.class_list().add_1("panel-window");
    }

    let settings = RwSignal::new(None::<Settings>);
    let models = RwSignal::new(Vec::<ModelStatus>::new());
    let devices = RwSignal::new(Vec::<InputDevice>::new());
    let stats = RwSignal::new(Vec::<StatsEntry>::new());
    let history = RwSignal::new(Vec::<HistoryItem>::new());
    let dictation = RwSignal::new(DictationState::Idle);
    let engine = RwSignal::new(EngineStatus::default());
    let now = RwSignal::new(now_ms());
    let is_mac = RwSignal::new(true);
    let copied_id = RwSignal::new(None::<String>);
    let container_ref = NodeRef::<leptos::html::Div>::new();

    let refresh_all = move || {
        spawn_local(async move {
            if let Ok(s) = api::get_settings().await {
                apply_theme(s.theme);
                settings.set(Some(s));
            }
            if let Ok(st) = api::get_status().await {
                is_mac.set(st.os == "macos");
            }
            if let Ok(m) = api::list_models().await {
                models.set(m);
            }
            if let Ok(d) = api::list_input_devices().await {
                devices.set(d);
            }
            if let Ok(s) = api::get_stats().await {
                stats.set(s);
            }
            if let Ok(h) = api::get_history().await {
                history.set(h);
            }
            if let Ok(ds) = api::get_dictation_state().await {
                dictation.set(ds);
            }
            if let Ok(es) = api::get_engine_status().await {
                engine.set(es);
            }
        });
    };

    refresh_all();
    listen_empty("settings-changed", refresh_all);
    listen_empty("models-changed", refresh_all);
    listen_empty("history-changed", refresh_all);
    listen_empty("engine-changed", refresh_all);
    listen::<DictationState>("dictation-state", move |d| dictation.set(d));

    Effect::new(move |_| {
        let handle = send_wrapper::SendWrapper::new(Interval::new(500, move || now.set(now_ms())));
        on_cleanup(move || drop(handle));
    });

    // Resize tray window cleanly whenever content height changes
    Effect::new(move |_| {
        let _ = settings.get();
        let _ = history.get();
        let _ = models.get();
        if let Some(el) = container_ref.get() {
            let h = el.offset_height() as f64;
            if h > 10.0 {
                set_tray_logical_size(PANEL_WIDTH, h.ceil());
            }
        }
    });

    Effect::new(move |_| {
        let Some(win) = web_sys::window() else { return };
        let on_key = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Escape" {
                spawn_local(async move {
                    let _ = api::hide_tray_panel().await;
                });
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
        let _ = win.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
        let win_cleanup = send_wrapper::SendWrapper::new(win.clone());
        let key_cleanup = send_wrapper::SendWrapper::new(on_key);
        on_cleanup(move || {
            let _ = win_cleanup.remove_event_listener_with_callback(
                "keydown",
                key_cleanup.as_ref().unchecked_ref(),
            );
            drop(key_cleanup);
        });
    });

    view! {
        <div node_ref=container_ref class="p-2" style=format!("width:{PANEL_WIDTH}px")>
            <div class="overflow-hidden rounded-panel border border-line bg-surface shadow-elevated">
                {move || {
                    let s = settings.get();
                    let ms = models.get();
                    let ds = dictation.get();
                    let es = engine.get();
                    let n = now.get();
                    let active_model = s
                        .as_ref()
                        .and_then(|st| ms.iter().find(|m| m.id == st.selected_model && m.downloaded))
                        .cloned();

                    let (dot_cls, status_lbl) = match &ds {
                        DictationState::Recording { started_at_ms } => (
                            "bg-recording animate-pulse",
                            format!("Recording {}", format_clock((n - started_at_ms) / 1000.0)),
                        ),
                        DictationState::Transcribing => ("bg-white/60", "Transcribing…".into()),
                        DictationState::Idle => {
                            if active_model.is_none() {
                                ("bg-warning", "No model".into())
                            } else if es.loading.as_deref() == active_model.as_ref().map(|m| m.id.as_str()) {
                                ("bg-white/60", "Loading model…".into())
                            } else {
                                ("bg-accent", "Ready".into())
                            }
                        }
                    };

                    let hk = s
                        .as_ref()
                        .map(|st| hotkey_parts(&st.hotkey, is_mac.get()).join(" "))
                        .unwrap_or_else(|| "fn".into());
                    let verb = if s.as_ref().is_some_and(|st| st.recording_mode == RecordingMode::Hold) {
                        "hold"
                    } else {
                        "press"
                    };

                    view! {
                        <div class="bg-sidebar px-4 pt-4 pb-4 text-white">
                            <div class="flex items-center gap-2.5">
                                <LogoMark class="size-7 rounded-control ring-1 ring-white/15" />
                                <div class="min-w-0 flex-1">
                                    <div class="type-label">"Typer"</div>
                                    <div class="flex items-center gap-1.5 truncate type-caption text-white/50">
                                        {active_model.as_ref().map(|m| view! { <ProviderLogo engine=m.engine size=12 /> })}
                                        <span class="truncate">
                                            {active_model.as_ref().map(|m| m.name.clone()).unwrap_or_else(|| "Download a model to start".into())}
                                        </span>
                                    </div>
                                </div>
                                <span class="flex h-6 items-center gap-1.5 rounded-full bg-white/10 px-2.5 type-caption font-medium tabular-nums">
                                    <span class=format!("size-1.5 rounded-full {dot_cls}") />
                                    {status_lbl}
                                </span>
                            </div>

                            {if active_model.is_none() {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| spawn_local(async move { let _ = api::open_main_window(Some("models")).await; })
                                        class="mt-4 flex h-11 w-full items-center justify-center gap-2 rounded-card bg-accent type-label text-on-accent transition-colors hover:bg-accent-strong"
                                    >
                                        "Choose a model " <Icon kind=IconKind::ArrowUpRight size=16 />
                                    </button>
                                }.into_any()
                            } else if matches!(ds, DictationState::Recording { .. }) {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| spawn_local(async move { let _ = api::toggle_dictation().await; })
                                        class="mt-4 flex h-11 w-full items-center justify-center gap-2 rounded-card bg-white type-label text-ink transition-opacity hover:opacity-90"
                                    >
                                        <Icon kind=IconKind::Square size=14 class="text-recording" /> "Stop and paste"
                                    </button>
                                }.into_any()
                            } else if matches!(ds, DictationState::Transcribing) {
                                view! {
                                    <div class="mt-4 flex h-11 w-full items-center justify-center gap-2 rounded-card bg-white/10 type-label text-white/70">
                                        <Spinner size=14 /> "Transcribing…"
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| spawn_local(async move { let _ = api::toggle_dictation().await; })
                                        class="mt-4 flex h-11 w-full items-center justify-between rounded-card bg-accent px-4 type-label text-on-accent transition-colors hover:bg-accent-strong"
                                    >
                                        <span class="flex items-center gap-2">
                                            <Icon kind=IconKind::Mic size=16 /> "Start dictation"
                                        </span>
                                        <span class="type-caption text-on-accent/60">{format!("or {verb} {hk}")}</span>
                                    </button>
                                }.into_any()
                            }}
                        </div>
                    }
                }}

                // Today row
                {move || {
                    let today_start = start_of_day_ms(now.get());
                    let list = stats.get();
                    let today: Vec<_> = list.iter().filter(|s| s.created_at >= today_start).collect();
                    let words: usize = today.iter().map(|s| s.word_count).sum();
                    let mins = ((words as f64) / (TYPING_WORDS_PER_MINUTE as f64)).round() as usize;
                    let saved_lbl = if mins < 60 { format!("{mins} min") } else { format!("{}h {}m", mins / 60, mins % 60) };
                    view! {
                        <div class="grid grid-cols-3 divide-x divide-line-subtle border-b border-line-subtle">
                            <div class="px-4 py-3">
                                <div class="type-section tabular-nums">{format_number(words)}</div>
                                <div class="type-caption text-ink-secondary">"Words today"</div>
                            </div>
                            <div class="px-4 py-3">
                                <div class="type-section tabular-nums">{format_number(today.len())}</div>
                                <div class="type-caption text-ink-secondary">"Dictations"</div>
                            </div>
                            <div class="px-4 py-3">
                                <div class="type-section tabular-nums">{saved_lbl}</div>
                                <div class="type-caption text-ink-secondary">"Time saved"</div>
                            </div>
                        </div>
                    }
                }}

                // Quick settings rows
                {move || {
                    let s = settings.get();
                    let ms = models.get();
                    let devs = devices.get();
                    let model_name = s
                        .as_ref()
                        .and_then(|st| ms.iter().find(|m| m.id == st.selected_model))
                        .map(|m| m.name.clone())
                        .unwrap_or_else(|| "None".into());
                    let lang_lbl = s
                        .as_ref()
                        .map(|st| if st.language == "auto" { "Auto-detect".into() } else { language_name(&st.language) })
                        .unwrap_or_else(|| "Auto-detect".into());
                    let mic_lbl = s
                        .as_ref()
                        .and_then(|st| devs.iter().find(|d| d.id == st.input_device))
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| "System default".into());
                    let mode_lbl = if s.as_ref().is_some_and(|st| st.recording_mode == RecordingMode::Hold) {
                        "Hold to talk"
                    } else {
                        "Toggle"
                    };

                    let rows = [
                        (IconKind::Cpu, "Model", model_name, 0u8),
                        (IconKind::Globe, "Language", lang_lbl, 1u8),
                        (IconKind::Mic, "Microphone", mic_lbl, 2u8),
                        (IconKind::Hand, "Mode", mode_lbl.to_string(), 3u8),
                    ];
                    view! {
                        <div class="border-b border-line-subtle py-1.5">
                            {rows.into_iter().map(|(ico, lbl, val, kind)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| spawn_local(async move {
                                            match kind {
                                                0 => { let _ = api::popup_model_menu().await; }
                                                1 => { let _ = api::popup_language_menu().await; }
                                                2 => { let _ = api::popup_microphone_menu().await; }
                                                _ => { let _ = api::popup_mode_menu().await; }
                                            }
                                        })
                                        class="flex h-9 w-full items-center gap-3 px-4 text-left transition-colors hover:bg-hover"
                                    >
                                        <Icon kind=ico size=15 class="text-ink-muted" />
                                        <span class="w-24 shrink-0 type-small text-ink-secondary">{lbl}</span>
                                        <span class="min-w-0 flex-1 truncate text-right type-small font-medium">{val}</span>
                                        <Icon kind=IconKind::ChevronsUpDown size=13 class="text-ink-muted" />
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                }}

                // Recent items
                <div class="border-b border-line-subtle pb-1.5">
                    <div class="flex items-center px-4 pt-3 pb-1">
                        <span class="flex-1 type-small font-medium text-ink-secondary">"Recent"</span>
                        <Show when=move || !history.get().is_empty()>
                            <button
                                type="button"
                                on:click=move |_| spawn_local(async move { let _ = api::open_main_window(Some("history")).await; })
                                class="type-caption font-medium text-ink-secondary transition-colors hover:text-ink"
                            >
                                "View all"
                            </button>
                        </Show>
                    </div>
                    {move || {
                        let items: Vec<_> = history.get().into_iter().take(3).collect();
                        if items.is_empty() {
                            return view! {
                                <p class="px-4 pt-1 pb-3 type-small text-ink-muted">"Your latest dictations will show up here."</p>
                            }.into_any();
                        }
                        let n = now.get();
                        view! {
                            <div>
                                {items.into_iter().map(|item| {
                                    let id = item.id.clone();
                                    let id_chk = item.id.clone();
                                    let id_txt = item.id.clone();
                                    let tr = item.transcript.clone();
                                    let tr_copy = item.transcript.clone();
                                    let rel = format_relative(item.created_at, n);
                                    view! {
                                        <button
                                            type="button"
                                            title="Copy"
                                            on:click=move |_| {
                                                copy_to_clipboard(&tr_copy);
                                                let cid = id.clone();
                                                copied_id.set(Some(cid.clone()));
                                                spawn_local(async move {
                                                    gloo_timers::future::TimeoutFuture::new(1500).await;
                                                    copied_id.update(|cur| {
                                                        if cur.as_deref() == Some(cid.as_str()) {
                                                            *cur = None;
                                                        }
                                                    });
                                                });
                                            }
                                            class="group flex w-full items-start gap-3 px-4 py-2 text-left transition-colors hover:bg-hover"
                                        >
                                            <span class="min-w-0 flex-1">
                                                <span class="line-clamp-2 type-small text-ink">{tr}</span>
                                                <span class="type-caption text-ink-muted">{rel}</span>
                                            </span>
                                            <span class=move || format!(
                                                "mt-0.5 flex h-5 shrink-0 items-center gap-1 type-caption font-medium transition-opacity {}",
                                                if copied_id.get().as_deref() == Some(id_chk.as_str()) {
                                                    "text-success opacity-100"
                                                } else {
                                                    "text-ink-secondary opacity-0 group-hover:opacity-100"
                                                }
                                            )>
                                                {move || if copied_id.get().as_deref() == Some(id_txt.as_str()) {
                                                    view! { <Icon kind=IconKind::Check size=12 /> "Copied" }.into_any()
                                                } else {
                                                    view! { "Copy" }.into_any()
                                                }}
                                            </span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </div>

                // Footer
                <div class="flex items-center gap-1 px-2 py-2">
                    <button
                        type="button"
                        on:click=move |_| spawn_local(async move { let _ = api::open_main_window(None).await; })
                        class="flex h-8 items-center gap-1.5 rounded-control px-2.5 type-small font-medium text-ink-secondary transition-colors hover:bg-hover hover:text-ink"
                    >
                        "Open Typer " <Icon kind=IconKind::ArrowUpRight size=14 />
                    </button>
                    <span class="flex-1" />
                    <IconButton
                        icon=IconKind::Settings
                        label="Settings"
                        size="sm"
                        on_click=Callback::new(move |_| spawn_local(async move { let _ = api::open_main_window(Some("settings")).await; }))
                    />
                    <IconButton
                        icon=IconKind::Power
                        label="Quit Typer"
                        size="sm"
                        on_click=Callback::new(move |_| spawn_local(async move { let _ = api::quit_app().await; }))
                    />
                </div>
            </div>
        </div>
    }
}
