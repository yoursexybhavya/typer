use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::format::{HardwareFit, RamTier, assess_hardware_fit, format_model_size};
use crate::icons::{BrandKind, BrandLogo, Icon, IconKind};
use crate::store::use_store;
use crate::tauri::api;
use crate::types::{Route, TtsEngineKind, TtsModelStatus, TtsVoice};
use crate::ui::{
    AccentBadge, Badge, Button, ButtonSize, ButtonVariant, Card, ConfirmDialog, IconButton,
    IconTile, Page, PageHeader, ProgressBar, Tone,
};

const SAMPLE_PROMPTS: &[(&str, &str)] = &[
    (
        "Studio Intro",
        "Welcome to Typer — your offline voice studio. Speak naturally to dictate into any app, or synthesize crisp local speech right here.",
    ),
    (
        "Multilingual Check",
        "Testing offline synthesis clarity across numbers 1, 2, 3, and punctuation: fast, private, and completely on-device.",
    ),
    (
        "Quick Notes",
        "Action items from today's standup: verify all 63 speech models, review the performance line graph, and test offline WAV export.",
    ),
];

const SPEED_PRESETS: &[f64] = &[0.75, 1.0, 1.25, 1.5, 2.0];

#[derive(Clone)]
struct TtsClip {
    text: String,
    voice: String,
    rate: f64,
    exported_path: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TtsRamFilter {
    All,
    Compatible,
    Lite,
    Standard,
    Heavy,
}

fn pick_default_voice(list: &[TtsVoice]) -> String {
    let preferred_names = ["Samantha", "Ava", "Daniel", "Alex", "Zoe"];
    for target in preferred_names {
        if let Some(found) = list
            .iter()
            .find(|v| v.name == target || v.name.starts_with(&format!("{target} ")))
        {
            return found.id.clone();
        }
    }
    list.iter()
        .find(|v| v.language.eq_ignore_ascii_case("en-US"))
        .or_else(|| {
            list.iter()
                .find(|v| v.language.eq_ignore_ascii_case("en-GB"))
        })
        .or_else(|| list.iter().find(|v| v.language.starts_with("en")))
        .or_else(|| list.first())
        .map(|v| v.id.clone())
        .unwrap_or_default()
}

fn match_voice_for_model(voices: &[TtsVoice], model: &TtsModelStatus) -> Option<String> {
    if model.engine == TtsEngineKind::SystemLocal {
        return None;
    }
    let lang = model.language.to_lowercase();
    let base_lang = lang.split('-').next().unwrap_or("en");
    voices
        .iter()
        .find(|v| v.language.eq_ignore_ascii_case(&lang))
        .or_else(|| {
            voices
                .iter()
                .find(|v| v.language.to_lowercase().starts_with(base_lang))
        })
        .map(|v| v.id.clone())
}

#[component]
pub fn TtsScreen(#[prop(optional)] on_navigate: Option<Callback<Route>>) -> impl IntoView {
    let store = use_store();
    let voices = RwSignal::new(Vec::<TtsVoice>::new());
    let voice_query = RwSignal::new(String::new());
    let selected_voice = RwSignal::new(String::new());
    let rate = RwSignal::new(1.0_f64);
    let text = RwSignal::new(SAMPLE_PROMPTS[0].1.to_string());
    let loading_voices = RwSignal::new(true);
    let exporting = RwSignal::new(false);
    let clips = RwSignal::new(Vec::<TtsClip>::new());
    let highlighted_id = RwSignal::new(None::<String>);

    Effect::new(move |_| {
        spawn_local(async move {
            match api::list_tts_voices().await {
                Ok(list) => {
                    selected_voice.set(pick_default_voice(&list));
                    voices.set(list);
                }
                Err(e) => store.show_toast(e, true),
            }
            loading_voices.set(false);
        });
    });

    // When a user activates a downloaded regional Piper/Kokoro voice model, pre-select matching OS language voice cleanly.
    Effect::new(move |_| {
        let sel_id = store
            .settings
            .get()
            .map(|s| s.selected_tts_model)
            .unwrap_or_default();
        if let Some(m) = store
            .tts_models
            .get()
            .into_iter()
            .find(|m| m.id == sel_id && m.downloaded)
            && let Some(matched) = match_voice_for_model(&voices.get(), &m)
        {
            selected_voice.set(matched);
        }
    });

    let filtered_voices = Memo::new(move |_| {
        let q = voice_query.get().trim().to_lowercase();
        let all = voices.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|v| {
                v.name.to_lowercase().contains(&q)
                    || v.language.to_lowercase().contains(&q)
                    || v.sample.to_lowercase().contains(&q)
            })
            .collect()
    });

    let speak = move |override_text: Option<String>,
                      override_voice: Option<String>,
                      override_rate: Option<f64>| {
        let content = override_text
            .unwrap_or_else(|| text.get_untracked())
            .trim()
            .to_string();
        if content.is_empty() {
            store.show_toast("Enter some text to speak", true);
            return;
        }
        let v_str = override_voice.unwrap_or_else(|| selected_voice.get_untracked());
        let r_val = override_rate.unwrap_or_else(|| rate.get_untracked());
        spawn_local(async move {
            let v_opt = if v_str.is_empty() {
                None
            } else {
                Some(v_str.as_str())
            };
            match api::speak_text(&content, v_opt, Some(r_val)).await {
                Ok(_) => {
                    store.refresh_tts();
                    clips.update(|c| {
                        c.insert(
                            0,
                            TtsClip {
                                text: content,
                                voice: if v_str.is_empty() {
                                    "System Default".into()
                                } else {
                                    v_str
                                },
                                rate: r_val,
                                exported_path: None,
                            },
                        );
                        c.truncate(8);
                    });
                }
                Err(e) => store.show_toast(e, true),
            }
        });
    };

    let stop = move || {
        spawn_local(async move {
            if let Err(e) = api::stop_speaking().await {
                store.show_toast(e, true);
            } else {
                store.refresh_tts();
            }
        });
    };

    let export_wav = move || {
        let content = text.get_untracked().trim().to_string();
        if content.is_empty() {
            store.show_toast("Enter some text to export", true);
            return;
        }
        let v_str = selected_voice.get_untracked();
        let r_val = rate.get_untracked();
        exporting.set(true);
        spawn_local(async move {
            let v_opt = if v_str.is_empty() {
                None
            } else {
                Some(v_str.as_str())
            };
            match api::export_tts_audio(&content, v_opt, Some(r_val), None).await {
                Ok(path) => {
                    store.show_toast(format!("Saved WAV audio to {path}"), false);
                    clips.update(|c| {
                        c.insert(
                            0,
                            TtsClip {
                                text: content,
                                voice: if v_str.is_empty() {
                                    "System Default".into()
                                } else {
                                    v_str
                                },
                                rate: r_val,
                                exported_path: Some(path),
                            },
                        );
                        c.truncate(8);
                    });
                }
                Err(e) => store.show_toast(e, true),
            }
            exporting.set(false);
        });
    };

    let paste = move || {
        spawn_local(async move {
            if let Some(win) = web_sys::window() {
                let p = win.navigator().clipboard().read_text();
                if let Ok(val) = wasm_bindgen_futures::JsFuture::from(p).await
                    && let Some(s) = val.as_string()
                {
                    if !s.trim().is_empty() {
                        text.set(s);
                    } else {
                        store.show_toast("Clipboard is empty", true);
                    }
                    return;
                }
            }
            store.show_toast("Clipboard read is unavailable here", true);
        });
    };

    let word_count = move || {
        let t = text.get();
        if t.trim().is_empty() {
            0
        } else {
            t.split_whitespace().count()
        }
    };
    let est_secs = move || {
        let wc = word_count() as f64;
        ((wc / (150.0 * rate.get())) * 60.0).round().max(1.0) as usize
    };
    let range_pct = move || (((rate.get() - 0.5) / 1.5) * 100.0).clamp(0.0, 100.0);

    view! {
        <Page>
          <div class="pb-16">
            <PageHeader
                title="Text to Speech"
                description="Synthesize natural local speech from any text or clipboard note — 100% offline, with downloadable local models and WAV export."
                actions=Box::new(move || view! {
                    <div class="flex flex-wrap items-center gap-2">
                        {move || store.device_report.get().map(|rep| view! {
                            <span class="flex items-center gap-1.5 type-small text-ink-muted">
                                <Icon kind=IconKind::Laptop size=14 />
                                {rep.device.summary}
                            </span>
                        })}
                        <Badge tone=if store.tts_status.get().speaking { Tone::Brand } else { Tone::Neutral }>
                            {move || {
                                let st = store.tts_status.get();
                                if st.speaking {
                                    format!("Speaking{}", st.voice.map(|v| format!(" · {v}")).unwrap_or_default())
                                } else {
                                    format!("{} local voices", voices.get().len())
                                }
                            }}
                        </Badge>
                    </div>
                }.into_any())
            />

            <Card padding="lg" class="mb-6">
                <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <div class="flex flex-wrap items-center gap-1.5">
                        {SAMPLE_PROMPTS
                            .iter()
                            .map(|(lbl, body)| {
                                let b = (*body).to_string();
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| text.set(b.clone())
                                        class="rounded-full border border-line bg-surface-sunken px-3 py-1 type-caption font-medium text-ink-secondary transition-colors hover:bg-hover hover:text-ink"
                                    >
                                        {*lbl}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="flex items-center gap-3">
                        <span class="type-caption text-ink-muted tabular-nums">
                            {move || format!("{} chars · {} words · ~{}s", text.get().len(), word_count(), est_secs())}
                        </span>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost icon=IconKind::ClipboardPaste on_click=Callback::new(move |_| paste())>
                            "Paste"
                        </Button>
                    </div>
                </div>

                <textarea
                    rows="4"
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                    placeholder="Type or paste text for Typer to read aloud…"
                    class="w-full resize-y rounded-control border border-line bg-surface-sunken p-4 type-body text-ink outline-none transition-colors focus:border-accent-ring"
                />

                <div class="mt-5 grid grid-cols-1 gap-6 @min-[700px]:grid-cols-2">
                    <div>
                        <div class="mb-1.5 flex items-center justify-between gap-2">
                            <label class="type-label">"Voice"</label>
                            <span class="type-caption text-ink-muted tabular-nums">
                                {move || format!("{} shown", filtered_voices.get().len())}
                            </span>
                        </div>
                        <div class="relative mb-2">
                            <span class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-ink-muted">
                                <Icon kind=IconKind::Search size=13 />
                            </span>
                            <input
                                type="text"
                                prop:value=move || voice_query.get()
                                on:input=move |ev| voice_query.set(event_target_value(&ev))
                                placeholder="Filter voices by name or language (e.g. en-US, hi-IN, Daniel)…"
                                class="h-8 w-full rounded-control border border-line bg-surface-sunken pr-3 pl-8 type-caption text-ink outline-none transition-colors focus:border-accent-ring"
                            />
                        </div>
                        {move || if loading_voices.get() {
                            view! {
                                <div class="flex h-10 items-center gap-2 type-small text-ink-muted">
                                    "Loading system voices…"
                                </div>
                            }.into_any()
                        } else {
                            let current = selected_voice.get();
                            let list = filtered_voices.get();
                            view! {
                                <select
                                    prop:value=current
                                    on:change=move |ev| selected_voice.set(event_target_value(&ev))
                                    class="h-10 w-full rounded-control border border-line bg-surface px-3 type-body text-ink outline-none focus:border-accent-ring"
                                >
                                    {list.into_iter().map(|v| {
                                        let val = v.id.clone();
                                        let lbl = format!("{} ({})", v.name, v.language);
                                        view! { <option value=val>{lbl}</option> }
                                    }).collect_view()}
                                </select>
                            }.into_any()
                        }}
                        {move || {
                            let cur = selected_voice.get();
                            voices
                                .get()
                                .into_iter()
                                .find(|v| v.id == cur && !v.sample.is_empty())
                                .map(|v| view! {
                                    <p class="mt-1.5 truncate type-caption text-ink-muted">{format!("“{}”", v.sample)}</p>
                                })
                        }}
                    </div>

                    <div>
                        <div class="mb-1.5 flex items-center justify-between gap-2">
                            <label class="type-label">"Speaking Speed"</label>
                            <div class="flex items-center gap-1.5">
                                {SPEED_PRESETS.iter().map(|&preset| {
                                    let active = move || (rate.get() - preset).abs() < 0.01;
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| rate.set(preset)
                                            class=move || format!(
                                                "rounded-inner border px-1.5 py-0.5 type-caption tabular-nums transition-colors {}",
                                                if active() {
                                                    "border-accent bg-accent-soft font-medium text-accent-ink"
                                                } else {
                                                    "border-line bg-surface-sunken text-ink-muted hover:text-ink"
                                                }
                                            )
                                        >
                                            {format!("{preset:.2}×")}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                        <input
                            type="range"
                            min="0.5"
                            max="2.0"
                            step="0.05"
                            prop:value=move || format!("{:.2}", rate.get())
                            style=move || format!("--range-pct: {:.2}%;", range_pct())
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                    rate.set(v);
                                }
                            }
                            class="typer-range mt-3 cursor-pointer"
                        />
                        <div class="relative mt-2 h-4 type-caption text-ink-muted">
                            <span class="absolute left-0">"0.5× Slow"</span>
                            <span class="absolute left-[33.33%] -translate-x-1/2 font-medium text-ink-secondary">"1.0× Natural"</span>
                            <span class="absolute right-0">"2.0× Fast"</span>
                        </div>
                    </div>
                </div>

                <div class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-line-subtle pt-5">
                    <div class="flex items-center gap-2.5">
                        <Show
                            when=move || store.tts_status.get().speaking
                            fallback=move || view! {
                                <Button
                                    variant=ButtonVariant::Accent
                                    icon=IconKind::Play
                                    on_click=Callback::new(move |_| speak(None, None, None))
                                >
                                    "Speak Aloud"
                                </Button>
                            }
                        >
                            <Button
                                variant=ButtonVariant::Primary
                                icon=IconKind::Square
                                on_click=Callback::new(move |_| stop())
                            >
                                "Stop Speaking"
                            </Button>
                        </Show>
                        <Button
                            variant=ButtonVariant::Secondary
                            icon=IconKind::Download
                            loading=exporting
                            on_click=Callback::new(move |_| export_wav())
                        >
                            "Export WAV"
                        </Button>
                    </div>
                    <span class="type-caption text-ink-muted">
                        "Runs locally on your computer with offline WAV export."
                    </span>
                </div>
            </Card>

            <Show when=move || !clips.get().is_empty()>
                <section class="mb-7">
                    <h2 class="mb-3 px-1 type-section">"Recent Syntheses"</h2>
                    <Card padding="none" class="divide-y divide-line-subtle">
                        {move || {
                            clips
                                .get()
                                .into_iter()
                                .map(|clip| {
                                    let txt_play = clip.text.clone();
                                    let voice_play = clip.voice.clone();
                                    let r_play = clip.rate;
                                    let has_export = clip.exported_path.is_some();
                                    view! {
                                        <div class="flex items-center gap-4 px-5 py-3.5">
                                            <IconTile icon=IconKind::Tts tone=if has_export { Tone::Brand } else { Tone::Neutral } size="sm" />
                                            <div class="min-w-0 flex-1">
                                                <p class="line-clamp-1 type-body text-ink">{clip.text}</p>
                                                <p class="mt-0.5 type-caption text-ink-muted">
                                                    {format!("{} · {:.2}×", clip.voice, clip.rate)}
                                                    {has_export.then(|| view! { <span class="ml-2 text-accent-ink">"· Exported WAV"</span> })}
                                                </p>
                                            </div>
                                            <Button
                                                size=ButtonSize::Sm
                                                variant=ButtonVariant::Ghost
                                                icon=IconKind::Play
                                                on_click=Callback::new(move |_| {
                                                    let v = if voice_play == "System Default" { None } else { Some(voice_play.clone()) };
                                                    speak(Some(txt_play.clone()), v, Some(r_play));
                                                })
                                            >
                                                "Replay"
                                            </Button>
                                        </div>
                                    }
                                })
                                .collect_view()
                        }}
                    </Card>
                </section>
            </Show>

            {if let Some(nav) = on_navigate {
                view! {
                    <TtsModelsSection
                        highlighted=highlighted_id
                        on_open_charts=Callback::new(move |_| nav.run(Route::Models))
                    />
                }.into_any()
            } else {
                view! {
                    <TtsModelsSection highlighted=highlighted_id />
                }.into_any()
            }}
          </div>
        </Page>
    }
}

#[component]
pub fn TtsModelsSection(
    #[prop(optional)] highlighted: Option<RwSignal<Option<String>>>,
    #[prop(optional)] on_open_charts: Option<Callback<()>>,
) -> impl IntoView {
    let store = use_store();
    let ram_filter = RwSignal::new(TtsRamFilter::All);
    let local_highlight = RwSignal::new(None::<String>);
    let hl_signal = highlighted.unwrap_or(local_highlight);

    let rec_id = Memo::new(move |_| {
        store
            .device_report
            .get()
            .map(|r| r.tts_recommendation.model_id)
    });

    let filtered_models = Memo::new(move |_| {
        let f = ram_filter.get();
        let dev = store.device_report.get().map(|r| r.device);
        store
            .tts_models
            .get()
            .into_iter()
            .filter(|m| match f {
                TtsRamFilter::All => true,
                TtsRamFilter::Compatible => matches!(
                    assess_hardware_fit(dev.as_ref(), m.min_ram_gb, m.size_mb, m.requires_gpu),
                    HardwareFit::Compatible
                ),
                TtsRamFilter::Lite => RamTier::from_ram(m.min_ram_gb) == RamTier::Lite,
                TtsRamFilter::Standard => RamTier::from_ram(m.min_ram_gb) == RamTier::Standard,
                TtsRamFilter::Heavy => RamTier::from_ram(m.min_ram_gb) == RamTier::Heavy,
            })
            .collect::<Vec<_>>()
    });

    let filtered_ids = Memo::new(move |_| {
        filtered_models
            .get()
            .into_iter()
            .map(|m| m.id)
            .collect::<Vec<_>>()
    });

    view! {
        <section>
            {move || {
                let rep = store.device_report.get()?;
                let rid = rep.tts_recommendation.model_id.clone();
                let m = store.tts_models.get().into_iter().find(|m| m.id == rid)?;
                let brand = BrandKind::from(m.engine);
                let rec_name = m.name.clone();
                let rec_downloaded = m.downloaded;
                let rec_mid = m.id.clone();
                Some(view! {
                    <Card padding="none" class="mb-5 flex flex-wrap items-center gap-4 px-5 py-4">
                        <BrandLogo brand=brand tile=true size=20 />
                        <div class="min-w-0 flex-1">
                            <div class="type-label">
                                {format!("{rec_name} is recommended for your {}", rep.device.chip)}
                            </div>
                            <p class="mt-0.5 type-small text-ink-secondary">{rep.tts_recommendation.reason}</p>
                        </div>
                        {if rec_downloaded {
                            view! {
                                <Button
                                    variant=ButtonVariant::Primary
                                    size=ButtonSize::Sm
                                    on_click=Callback::new(move |_| {
                                        let target = rec_mid.clone();
                                        store.save_settings_with(move |s| s.selected_tts_model = target);
                                    })
                                >
                                    "Use Recommended"
                                </Button>
                            }.into_any()
                        } else {
                            view! {
                                <div class="w-[152px] shrink-0">
                                    <TtsDownloadAction model_id=rec_mid accent=true />
                                </div>
                            }.into_any()
                        }}
                    </Card>
                })
            }}

            <div class="mb-3 flex flex-wrap items-center justify-between gap-2 px-1">
                <div>
                    <h2 class="type-section">"Text-to-Speech Models (Download & Hardware Fit)"</h2>
                    <p class="mt-0.5 type-small text-ink-secondary">
                        "Automatically checks your RAM and GPU to separate lightweight models from heavy models that exceed your hardware."
                    </p>
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    {[
                        (TtsRamFilter::All, "All Models"),
                        (TtsRamFilter::Compatible, "Fits Device"),
                        (TtsRamFilter::Lite, "Lite · ≤2 GB RAM"),
                        (TtsRamFilter::Standard, "Standard · 4–6 GB RAM"),
                        (TtsRamFilter::Heavy, "Heavy · 8+ GB RAM"),
                    ]
                    .into_iter()
                    .map(|(f, lbl)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| ram_filter.set(f)
                                class=move || format!(
                                    "rounded-full border px-3 py-1 type-caption font-medium transition-colors {}",
                                    if ram_filter.get() == f {
                                        "border-primary bg-primary text-accent"
                                    } else {
                                        "border-line bg-surface-sunken text-ink-secondary hover:text-ink"
                                    }
                                )
                            >
                                {lbl}
                            </button>
                        }
                    })
                    .collect_view()}
                    {on_open_charts.map(|open_charts| view! {
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            icon=IconKind::ArrowUpRight
                            on_click=open_charts
                        >
                            "Compare Charts"
                        </Button>
                    })}
                </div>
            </div>

            <Card padding="none">
                <div class="hidden border-b border-line-subtle px-5 py-2.5 type-caption text-ink-muted @min-[760px]:grid @min-[760px]:grid-cols-[minmax(0,1fr)_96px_64px_156px] items-center gap-x-5">
                    <span>"Voice Model & Hardware Fit"</span>
                    <span>"RAM Tier"</span>
                    <span class="text-right">"Size"</span>
                    <span />
                </div>
                <div class="divide-y divide-line-subtle">
                    <For
                        each=move || filtered_ids.get()
                        key=|id| id.clone()
                        children=move |id| view! { <TtsModelRow model_id=id rec_id=rec_id highlighted=hl_signal /> }
                    />
                </div>
            </Card>
        </section>
    }
}

#[component]
fn TtsModelRow(
    model_id: String,
    rec_id: Memo<Option<String>>,
    highlighted: RwSignal<Option<String>>,
) -> impl IntoView {
    let store = use_store();
    let mid = StoredValue::new(model_id);
    let confirming = RwSignal::new(false);

    let live_model = Memo::new(move |_| {
        let target = mid.get_value();
        store.tts_models.get().into_iter().find(|m| m.id == target)
    });

    let active = Signal::derive(move || {
        live_model.get().is_some_and(|m| m.downloaded)
            && store
                .settings
                .get()
                .is_some_and(|s| s.selected_tts_model == mid.get_value())
    });
    let selectable =
        Signal::derive(move || live_model.get().is_some_and(|m| m.downloaded) && !active.get());

    view! {
        <Show when=move || live_model.get().is_some()>
            {move || {
                let model = live_model.get()?;
                let dev = store.device_report.get().map(|r| r.device);
                let fit = assess_hardware_fit(
                    dev.as_ref(),
                    model.min_ram_gb,
                    model.size_mb,
                    model.requires_gpu,
                );
                let recommended = rec_id.get().as_deref() == Some(model.id.as_str());
                let ram_tier = RamTier::from_ram(model.min_ram_gb).badge();
                let size_str = if model.size_mb == 0 {
                    "Built-in".to_string()
                } else {
                    format_model_size(model.size_mb)
                };
                let is_builtin = model.engine == TtsEngineKind::SystemLocal;
                let is_dl = model.downloaded;
                let is_downloading = model.downloading;
                let brand = BrandKind::from(model.engine);
                let row_id = mid.get_value();
                let click_id = mid.get_value();
                let hl_id = mid.get_value();
                let err_id = mid.get_value();
                let del_id = mid.get_value();
                let del_name = model.name.clone();
                let del_size = model.size_mb;

                Some(view! {
                    <div
                        id=format!("model-row-{row_id}")
                        on:click=move |_| {
                            if selectable.get() {
                                let target = click_id.clone();
                                store.save_settings_with(move |s| s.selected_tts_model = target);
                            }
                        }
                        class=move || format!(
                            "group/row px-5 py-4 transition-colors first:rounded-t-card last:rounded-b-card {} {} {}",
                            if selectable.get() { "cursor-pointer hover:bg-hover/50" } else { "" },
                            if active.get() { "bg-accent-soft/40" } else { "" },
                            if highlighted.get().as_deref() == Some(hl_id.as_str()) { "ring-2 ring-accent ring-inset" } else { "" }
                        )
                    >
                        <div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-5 @min-[760px]:grid-cols-[minmax(0,1fr)_96px_64px_156px]">
                            <div class="flex min-w-0 items-start gap-3.5">
                                <BrandLogo brand=brand tile=true size=16 />
                                <div class="min-w-0">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <h3 class="type-label">{model.name.clone()}</h3>
                                        <Badge>{model.language.clone()}</Badge>
                                        {recommended.then(|| view! { <AccentBadge>"Recommended"</AccentBadge> })}
                                        {match fit {
                                            HardwareFit::Compatible if !recommended => view! {
                                                <Badge tone=Tone::Success icon=IconKind::Check>"Fits your device"</Badge>
                                            }.into_any(),
                                            HardwareFit::TooHeavy(msg) => view! {
                                                <Badge tone=Tone::Danger icon=IconKind::TriangleAlert>{msg}</Badge>
                                            }.into_any(),
                                            _ => ().into_any(),
                                        }}
                                    </div>
                                    <p class="mt-0.5 type-small text-ink-secondary">{model.description.clone()}</p>
                                    <p class="mt-1 type-caption text-ink-muted tabular-nums">
                                        {format!(
                                            "Speed {:.1}/10 · Quality {:.1}/10 · Needs {} GB RAM{}",
                                            model.speed,
                                            model.quality,
                                            model.min_ram_gb,
                                            if model.requires_gpu { " + GPU" } else { "" }
                                        )}
                                    </p>
                                </div>
                            </div>

                            <span class="hidden type-caption text-ink-secondary @min-[760px]:block">{ram_tier}</span>
                            <span class="hidden text-right type-small tabular-nums text-ink-secondary @min-[760px]:block">{size_str}</span>

                            <div class="flex items-center justify-end gap-1.5">
                                {if is_dl && !is_downloading {
                                    view! {
                                        <div class="flex items-center gap-1.5">
                                            {move || if active.get() {
                                                view! { <AccentBadge icon=IconKind::Check>"In use"</AccentBadge> }.into_any()
                                            } else {
                                                view! {
                                                    <Button
                                                        size=ButtonSize::Sm
                                                        variant=ButtonVariant::Secondary
                                                        on_click=Callback::new(move |_| {
                                                            let target = mid.get_value();
                                                            store.save_settings_with(move |s| s.selected_tts_model = target);
                                                        })
                                                    >
                                                        "Use"
                                                    </Button>
                                                }.into_any()
                                            }}
                                            {(!is_builtin).then(|| view! {
                                                <div on:click=move |e| e.stop_propagation()>
                                                    <IconButton
                                                        icon=IconKind::Trash
                                                        label="Delete voice model"
                                                        tone=Tone::Danger
                                                        size="sm"
                                                        on_click=Callback::new(move |_| confirming.set(true))
                                                    />
                                                </div>
                                            })}
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <TtsDownloadAction model_id=model.id.clone() accent=false /> }.into_any()
                                }}
                            </div>
                        </div>

                        {move || {
                            if !is_dl && !is_downloading {
                                store.download_errors.get().get(&err_id).cloned().map(|err| view! {
                                    <p class="mt-3 flex items-start gap-2 type-small text-danger">
                                        <Icon kind=IconKind::TriangleAlert size=14 class="mt-0.5" />
                                        {err}
                                    </p>
                                })
                            } else {
                                None
                            }
                        }}

                        <ConfirmDialog
                            open=confirming
                            on_close=Callback::new(move |_| confirming.set(false))
                            on_confirm=Callback::new(move |_| {
                                let target = del_id.clone();
                                spawn_local(async move {
                                    if let Err(e) = api::delete_tts_model(&target).await {
                                        store.show_toast(e, true);
                                    } else {
                                        store.refresh_tts_models();
                                    }
                                });
                            })
                            title=format!("Delete {del_name}?")
                            description=format!("This frees {}. You can download it again at any time.", format_model_size(del_size))
                            confirm_label="Delete"
                        />
                    </div>
                })
            }}
        </Show>
    }
}

#[component]
pub fn TtsDownloadAction(model_id: String, accent: bool) -> impl IntoView {
    let store = use_store();
    let mid_dl = StoredValue::new(model_id.clone());
    let mid_prog = StoredValue::new(model_id.clone());
    let mid_cancel = StoredValue::new(model_id.clone());
    let mid_err = StoredValue::new(model_id.clone());
    let mid_live = StoredValue::new(model_id);

    let is_downloading = Signal::derive(move || {
        let target = mid_live.get_value();
        store
            .tts_models
            .get()
            .into_iter()
            .find(|m| m.id == target)
            .is_some_and(|m| m.downloading)
    });

    view! {
        <Show
            when=move || is_downloading.get()
            fallback=move || {
                let failed = move || store.download_errors.get().contains_key(&mid_err.get_value());
                view! {
                    <div on:click=move |e| e.stop_propagation()>
                        <Button
                            variant=if accent { ButtonVariant::Accent } else { ButtonVariant::Secondary }
                            size=ButtonSize::Sm
                            icon=if failed() { IconKind::RotateCw } else { IconKind::ArrowDown }
                            class=if accent { "w-full" } else { "" }
                            on_click=Callback::new(move |_| store.download_tts_model(mid_dl.get_value()))
                        >
                            {move || if failed() { "Try again" } else { "Download" }}
                        </Button>
                    </div>
                }
            }
        >
            <div class="flex w-full items-center gap-2" on:click=move |e| e.stop_propagation()>
                <div class="min-w-0 flex-1">
                    <div class="flex items-center justify-between type-caption">
                        <span class="text-ink-muted">"Downloading"</span>
                        <span class="font-medium text-ink tabular-nums">
                            {move || {
                                let target = mid_prog.get_value();
                                let p = store.progress.get().get(&target).cloned();
                                let frac = p.and_then(|pr| if pr.total > 0 { Some(pr.downloaded as f64 / pr.total as f64) } else { None }).unwrap_or(0.0);
                                format!("{}%", (frac * 100.0).round())
                            }}
                        </span>
                    </div>
                    <ProgressBar
                        class="mt-1.5 h-1"
                        value=Signal::derive(move || {
                            let target = mid_prog.get_value();
                            store.progress.get().get(&target).and_then(|pr| if pr.total > 0 { Some(pr.downloaded as f64 / pr.total as f64) } else { None }).unwrap_or(0.0)
                        })
                    />
                </div>
                <IconButton
                    icon=IconKind::X
                    label="Cancel download"
                    size="sm"
                    on_click=Callback::new(move |_| {
                        let cid = mid_cancel.get_value();
                        spawn_local(async move {
                            let _ = api::cancel_tts_download(&cid).await;
                        });
                    })
                />
            </div>
        </Show>
    }
}
