use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::icons::{BrandLogo, Icon, IconKind};
use crate::screens::models::TTS_BENCHMARKS;
use crate::store::use_store;
use crate::tauri::api;
use crate::types::{Route, TtsVoice};
use crate::ui::{Badge, Button, ButtonSize, ButtonVariant, Card, IconTile, Page, PageHeader, Tone};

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
        "Action items from today's standup: verify all 63 speech models, review the comparison graph, and test offline WAV export.",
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
enum TtsCatalogFilter {
    All,
    OpenWeights,
    BuiltIn,
    Arena,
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
    let catalog_filter = RwSignal::new(TtsCatalogFilter::All);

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
                description="Synthesize natural local speech from any text or clipboard note — 100% offline, with WAV export."
                actions=Box::new(move || view! {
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
                    rows="5"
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
                        "Active engine: Built-in OS Neural / Speech Synthesizer (100% offline)."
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

            <section>
                <div class="mb-3 flex flex-wrap items-center justify-between gap-2 px-1">
                    <div>
                        <h2 class="type-section">"Text-to-Speech Models & Engines"</h2>
                        <p class="mt-0.5 type-small text-ink-secondary">
                            "On-device voices running in Typer right now plus open-weight & Speech Arena TTS architectures."
                        </p>
                    </div>
                    <div class="flex flex-wrap items-center gap-1.5">
                        {[
                            (TtsCatalogFilter::All, "All Models"),
                            (TtsCatalogFilter::BuiltIn, "Built-in Active"),
                            (TtsCatalogFilter::OpenWeights, "Open Weights"),
                            (TtsCatalogFilter::Arena, "Arena Leaders"),
                        ].into_iter().map(|(f, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| catalog_filter.set(f)
                                    class=move || format!(
                                        "rounded-full border px-3 py-1 type-caption font-medium transition-colors {}",
                                        if catalog_filter.get() == f {
                                            "border-ink bg-primary text-on-primary"
                                        } else {
                                            "border-line bg-surface-sunken text-ink-secondary hover:text-ink"
                                        }
                                    )
                                >
                                    {lbl}
                                </button>
                            }
                        }).collect_view()}
                        {on_navigate.map(|nav| view! {
                            <Button
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Ghost
                                icon=IconKind::ArrowUpRight
                                on_click=Callback::new(move |_| nav.run(Route::Models))
                            >
                                "Arena Graph"
                            </Button>
                        })}
                    </div>
                </div>

                <Card padding="none" class="divide-y divide-line-subtle">
                    {move || {
                        let f = catalog_filter.get();
                        let voice_total = voices.get().len();
                        TTS_BENCHMARKS
                            .iter()
                            .filter(|entry| match f {
                                TtsCatalogFilter::All => true,
                                TtsCatalogFilter::BuiltIn => entry.availability == "Built-in Offline",
                                TtsCatalogFilter::OpenWeights => entry.availability == "Open Weights Ref",
                                TtsCatalogFilter::Arena => entry.availability == "Speech Arena Ref",
                            })
                            .map(|entry| {
                                let is_active = entry.availability == "Built-in Offline";
                                let detail = if is_active && voice_total > 0 {
                                    format!("{voice_total} local voices active now ({})", entry.detail)
                                } else {
                                    entry.detail.to_string()
                                };
                                view! {
                                    <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-3.5">
                                        <div class="flex min-w-0 items-start gap-3">
                                            <BrandLogo brand=entry.brand tile=true size=15 />
                                            <div class="min-w-0">
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <h3 class="type-label">{entry.name}</h3>
                                                    {if is_active {
                                                        view! { <Badge tone=Tone::Success icon=IconKind::Check>"Active Offline"</Badge> }.into_any()
                                                    } else {
                                                        view! { <Badge>{entry.availability}</Badge> }.into_any()
                                                    }}
                                                </div>
                                                <p class="mt-0.5 type-small text-ink-secondary">{detail}</p>
                                                <p class="mt-0.5 type-caption text-ink-muted tabular-nums">
                                                    {format!("Arena Elo {} ± {} · Speed {:.1}/10 · Quality {:.1}/10 · {}", entry.elo, entry.ci_half, entry.speed_score, entry.quality_score, entry.latency_label)}
                                                </p>
                                            </div>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </Card>
            </section>
          </div>
        </Page>
    }
}
