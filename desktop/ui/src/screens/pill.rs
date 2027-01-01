use gloo_timers::callback::Interval;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::format::format_clock;
use crate::icons::{Icon, IconKind};
use crate::tauri::{api, apply_theme, listen, listen_empty, now_ms};
use crate::types::{PillState, RecordingMode, Settings};

const WAVE_BARS: usize = 34;
const WAVE_HEIGHT: f64 = 22.0;

#[component]
pub fn Pill() -> impl IntoView {
    if let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
        && let Some(root) = doc.document_element()
    {
        let _ = root.class_list().add_1("pill-window");
    }

    let state = RwSignal::new(PillState::Idle);
    let settings = RwSignal::new(None::<Settings>);
    let hovered = RwSignal::new(false);
    let levels = RwSignal::new(vec![0.0_f64; WAVE_BARS]);
    let device_name = RwSignal::new("Default".to_string());
    let warming_since = RwSignal::new(0.0_f64);
    let now = RwSignal::new(now_ms());

    let refresh_settings = move || {
        spawn_local(async move {
            if let Ok(next) = api::get_settings().await {
                apply_theme(next.theme);
                if let Ok(devs) = api::list_input_devices().await {
                    let name = devs
                        .into_iter()
                        .find(|d| d.id == next.input_device)
                        .and_then(|d| d.name.split_whitespace().next().map(str::to_string))
                        .unwrap_or_else(|| "Default".into());
                    device_name.set(name);
                }
                settings.set(Some(next));
            }
        });
    };

    refresh_settings();
    listen_empty("settings-changed", refresh_settings);

    listen::<PillState>("pill-state", move |payload| {
        let prev = state.get_untracked();
        if matches!(payload, PillState::Warming) && !matches!(prev, PillState::Warming) {
            warming_since.set(now_ms());
        }
        if matches!(payload, PillState::Recording { .. })
            && !matches!(prev, PillState::Recording { .. })
        {
            levels.set(vec![0.0_f64; WAVE_BARS]);
        }
        if !matches!(payload, PillState::Recording { .. }) {
            hovered.set(false);
        }
        state.set(payload);
    });

    listen::<f64>("pill-level", move |lvl| {
        levels.update(|vec| {
            if !vec.is_empty() {
                vec.remove(0);
            }
            vec.push(lvl);
        });
    });

    Effect::new(move |_| {
        let handle = send_wrapper::SendWrapper::new(Interval::new(500, move || {
            let st = state.get_untracked();
            if matches!(st, PillState::Recording { .. } | PillState::Warming) {
                now.set(now_ms());
            }
        }));
        on_cleanup(move || drop(handle));
    });

    view! {
        <div class="flex h-full items-center justify-center">
            {move || {
                let st = state.get();
                let expanded = matches!(st, PillState::Recording { .. }) && hovered.get();
                let (w, h) = if expanded {
                    (460, 44)
                } else {
                    match st {
                        PillState::Idle => (58, 24),
                        PillState::Warming => (320, 44),
                        PillState::Processing { .. } => (220, 44),
                        PillState::Recording { .. } => (250, 44),
                    }
                };
                let active = !matches!(st, PillState::Idle);
                let pill_cls = if active {
                    "bg-pill shadow-elevated ring-1 ring-white/10"
                } else {
                    "bg-pill/85 shadow-elevated ring-1 ring-white/10 backdrop-blur-xl"
                };

                view! {
                    <div
                        on:mouseenter=move |_| hovered.set(true)
                        on:mouseleave=move |_| hovered.set(false)
                        style=format!("width:{w}px;height:{h}px;border-radius:{}px", h / 2)
                        class=format!(
                            "relative flex items-center overflow-hidden text-white transition-[width,height,border-radius,box-shadow] duration-[450ms] ease-out-soft {pill_cls}"
                        )
                    >
                        {match st {
                            PillState::Idle => view! {
                                <div class="flex w-full items-center justify-center gap-[3px]">
                                    {[0.5, 0.85, 1.0, 0.85, 0.5].into_iter().map(|scale| {
                                        view! {
                                            <span class="w-[2.5px] rounded-full bg-white/85" style=format!("height:{}px", 12.0 * scale) />
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            PillState::Warming => {
                                let secs = ((now.get() - warming_since.get()) / 1000.0).max(0.0).floor() as u64;
                                view! {
                                    <div class="flex w-full animate-fade-in items-center gap-2.5 px-4">
                                        <span class="size-3.5 shrink-0 animate-spin-fast rounded-full border-2 border-white border-t-transparent" />
                                        <div class="min-w-0 flex-1 leading-tight">
                                            <p class="truncate type-small font-medium text-white/90">"Getting model ready…"</p>
                                            {(secs >= 3).then(|| view! {
                                                <p class="truncate type-caption text-white/55">
                                                    {format!("{secs}s · {}", if secs >= 25 { "almost there, first load only" } else { "first load only" })}
                                                </p>
                                            })}
                                        </div>
                                        <span class="type-caption font-medium text-white/40">"esc"</span>
                                    </div>
                                }.into_any()
                            }
                            PillState::Processing { message } => view! {
                                <p class="w-full animate-fade-in truncate px-4 text-center type-small font-medium">
                                    {message}
                                </p>
                            }.into_any(),
                            PillState::Recording { started_at_ms } => {
                                let elapsed = format_clock((now.get() - started_at_ms) / 1000.0);
                                let s_opt = settings.get();
                                view! {
                                    <div class="flex w-full animate-fade-in items-center gap-2.5 px-3.5">
                                        <button
                                            type="button"
                                            title="Recording. Click or press your hotkey to stop."
                                            on:click=move |_| spawn_local(async move { let _ = api::toggle_dictation().await; })
                                            class="relative flex size-6 shrink-0 items-center justify-center"
                                        >
                                            <span class="absolute size-2.5 animate-ping rounded-full bg-recording/35" />
                                            <span class="relative size-2.5 rounded-full bg-recording" />
                                        </button>

                                        <div class="flex h-[22px] min-w-0 flex-1 items-center justify-end gap-[2px] overflow-hidden">
                                            {move || levels.get().into_iter().map(|lvl| {
                                                let h_px = (lvl * WAVE_HEIGHT).max(3.0);
                                                view! {
                                                    <span
                                                        class="w-[2.5px] shrink-0 rounded-full bg-white/90 transition-[height] duration-100 ease-out"
                                                        style=format!("height:{h_px}px")
                                                    />
                                                }
                                            }).collect_view()}
                                        </div>

                                        <span class="shrink-0 type-caption font-medium text-white/60 tabular-nums">{elapsed}</span>

                                        {(expanded && s_opt.is_some()).then(|| {
                                            let s = s_opt.unwrap();
                                            let mode_ico = if s.recording_mode == RecordingMode::Hold { IconKind::Hand } else { IconKind::Repeat };
                                            let mode_lbl = if s.recording_mode == RecordingMode::Hold { "Hold" } else { "Toggle" };
                                            let lang_lbl = if s.language == "auto" { "Auto".into() } else { s.language.to_uppercase() };
                                            view! {
                                                <div class="flex shrink-0 animate-pop-in items-center gap-1.5 pl-1">
                                                    <PillChip
                                                        icon=IconKind::Mic
                                                        label=device_name.get()
                                                        on_click=Callback::new(move |_| spawn_local(async move { let _ = api::popup_microphone_menu().await; }))
                                                    />
                                                    <PillChip
                                                        icon=mode_ico
                                                        label=mode_lbl
                                                        on_click=Callback::new(move |_| spawn_local(async move { let _ = api::popup_mode_menu().await; }))
                                                    />
                                                    <PillChip
                                                        icon=IconKind::Globe
                                                        label=lang_lbl
                                                        on_click=Callback::new(move |_| spawn_local(async move { let _ = api::popup_language_menu().await; }))
                                                    />
                                                </div>
                                            }
                                        })}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                }
            }}
        </div>
    }
}

#[component]
fn PillChip(icon: IconKind, #[prop(into)] label: String, on_click: Callback<()>) -> impl IntoView {
    view! {
        <button
            type="button"
            on:click=move |_| on_click.run(())
            class="flex h-6 max-w-[96px] items-center gap-1 rounded-full bg-white/12 px-2 type-caption font-medium text-white/90 transition-colors hover:bg-white/20"
        >
            <Icon kind=icon size=11 />
            <span class="truncate">{label}</span>
            <Icon kind=IconKind::ChevronsUpDown size=10 class="text-white/45" />
        </button>
    }
}
