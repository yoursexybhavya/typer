use leptos::prelude::*;
use std::collections::BTreeMap;
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    HardwareFit, RamTier, accuracy_tier, assess_hardware_fit, engine_label, format_languages,
    format_model_size, provider_name, speed_tier,
};
use crate::icons::{BrandKind, BrandLogo, Icon, IconKind, ProviderBadge, ProviderLogo, brand_meta};
use crate::screens::tts::TtsModelsSection;
use crate::store::use_store;
use crate::tauri::api;
use crate::types::{Accelerator, EngineKind, ModelStatus, Route, TtsModelStatus};
use crate::ui::{
    AccentBadge, Badge, Button, ButtonSize, ButtonVariant, Card, ConfirmDialog, IconButton, Page,
    PageHeader, ProgressBar, Spinner, Tone,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareModality {
    SpeechToText,
    TextToSpeech,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareView {
    LineCurve,
    Rankings,
    Pareto,
    Bars,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareGrouping {
    Models,
    Labs,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EngineFilter {
    All,
    Parakeet,
    Whisper,
    TinyAsr,
    Downloaded,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RamFilter {
    All,
    Fits,
    Lite,
    Standard,
    Heavy,
}

#[derive(Clone, PartialEq)]
pub struct BenchmarkEntry {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub brand: BrandKind,
    pub score: u32,
    pub ci_half: u32,
    pub speed_score: f64,
    pub quality_score: f64,
    pub min_ram_gb: u32,
    pub metric_label: String,
    pub detail: String,
    pub pareto: bool,
    pub show_label: bool,
    pub x: f64,
    pub y: f64,
    pub label_dy: f64,
}

const PLOT_W: f64 = 660.0;
const PLOT_H: f64 = 270.0;
const PAD_L: f64 = 48.0;
const PAD_R: f64 = 28.0;
const PAD_T: f64 = 24.0;
const PAD_B: f64 = 38.0;
const MIN_SPD: f64 = 4.5;
const MAX_SPD: f64 = 10.3;
const MIN_ACC: f64 = 5.2;
const MAX_ACC: f64 = 10.1;

pub fn filter_models(
    models: &[ModelStatus],
    engine: EngineFilter,
    query: &str,
) -> Vec<ModelStatus> {
    let q = query.trim().to_lowercase();
    models
        .iter()
        .filter(|m| {
            match engine {
                EngineFilter::Downloaded if !m.downloaded => return false,
                EngineFilter::Parakeet if m.engine != EngineKind::Parakeet => return false,
                EngineFilter::Whisper if m.engine != EngineKind::Whisper => return false,
                EngineFilter::TinyAsr if m.engine != EngineKind::TinyAsr => return false,
                _ => {}
            }
            if q.is_empty() {
                return true;
            }
            let langs = m
                .languages
                .as_ref()
                .map(|l| l.join(" "))
                .unwrap_or_else(|| "multilingual 99".into());
            m.name.to_lowercase().contains(&q)
                || m.id.to_lowercase().contains(&q)
                || m.description.to_lowercase().contains(&q)
                || engine_label(m.engine).to_lowercase().contains(&q)
                || provider_name(m.engine).to_lowercase().contains(&q)
                || langs.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

fn benchmark_score(speed: f64, quality: f64) -> u32 {
    (700.0 + (quality * 0.60 + speed * 0.40) * 80.0).round() as u32
}

pub fn build_stt_benchmark_entries(
    models: &[ModelStatus],
    grouping: CompareGrouping,
) -> Vec<BenchmarkEntry> {
    let mut raw: Vec<BenchmarkEntry> = models
        .iter()
        .map(|m| {
            let clean = m
                .name
                .replace("Whisper ", "")
                .replace("TinyASR ", "")
                .replace(" (English)", " EN");
            let sz = format_model_size(if m.downloaded {
                m.size_mb
            } else {
                m.download_mb
            });
            BenchmarkEntry {
                id: m.id.clone(),
                name: m.name.clone(),
                short_name: clean,
                brand: BrandKind::from(m.engine),
                score: benchmark_score(m.speed, m.accuracy),
                ci_half: if m.downloaded { 8 } else { 12 },
                speed_score: m.speed,
                quality_score: m.accuracy,
                min_ram_gb: m.min_ram_gb,
                metric_label: sz,
                detail: format!(
                    "{} · {} GB RAM · {}",
                    provider_name(m.engine),
                    m.min_ram_gb,
                    format_languages(m.english_only, &m.languages)
                ),
                pareto: false,
                show_label: false,
                x: 0.0,
                y: 0.0,
                label_dy: -18.0,
            }
        })
        .collect();

    if grouping == CompareGrouping::Labs {
        raw = group_by_lab(raw);
    }
    finalize_plot_layout(raw)
}

pub fn build_tts_benchmark_entries(
    models: &[TtsModelStatus],
    grouping: CompareGrouping,
) -> Vec<BenchmarkEntry> {
    let mut raw: Vec<BenchmarkEntry> = models
        .iter()
        .map(|m| {
            let sz = if m.size_mb == 0 {
                "Built-in".to_string()
            } else {
                format_model_size(m.size_mb)
            };
            BenchmarkEntry {
                id: m.id.clone(),
                name: m.name.clone(),
                short_name: m
                    .name
                    .replace("Piper ", "")
                    .replace("English US — ", "")
                    .replace("English UK — ", "UK "),
                brand: BrandKind::from(m.engine),
                score: benchmark_score(m.speed, m.quality),
                ci_half: if m.downloaded { 8 } else { 13 },
                speed_score: m.speed,
                quality_score: m.quality,
                min_ram_gb: m.min_ram_gb,
                metric_label: sz,
                detail: format!("{} · {} GB RAM", m.language, m.min_ram_gb),
                pareto: false,
                show_label: false,
                x: 0.0,
                y: 0.0,
                label_dy: -18.0,
            }
        })
        .collect();

    if grouping == CompareGrouping::Labs {
        raw = group_by_lab(raw);
    }
    finalize_plot_layout(raw)
}

fn group_by_lab(entries: Vec<BenchmarkEntry>) -> Vec<BenchmarkEntry> {
    let mut best_by_lab: BTreeMap<&'static str, BenchmarkEntry> = BTreeMap::new();
    for entry in entries {
        let lab = brand_meta(entry.brand).0;
        if best_by_lab.get(lab).is_none_or(|p| entry.score > p.score) {
            let mut e = entry;
            e.short_name = lab.to_string();
            best_by_lab.insert(lab, e);
        }
    }
    best_by_lab.into_values().collect()
}

fn finalize_plot_layout(mut entries: Vec<BenchmarkEntry>) -> Vec<BenchmarkEntry> {
    let inner_w = PLOT_W - PAD_L - PAD_R;
    let inner_h = PLOT_H - PAD_T - PAD_B;

    let snapshot = entries.clone();
    let mut bucket_counts: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for entry in &mut entries {
        let key = (
            (entry.speed_score * 10.0).round() as u32,
            (entry.quality_score * 10.0).round() as u32,
        );
        let idx = bucket_counts.entry(key).or_insert(0);
        let k = *idx;
        *idx += 1;

        let sx = ((entry.speed_score - MIN_SPD) / (MAX_SPD - MIN_SPD)).clamp(0.0, 1.0);
        let sy = ((entry.quality_score - MIN_ACC) / (MAX_ACC - MIN_ACC)).clamp(0.0, 1.0);
        let (jx, jy) = if k == 0 {
            (0.0, 0.0)
        } else {
            let col = ((k % 6) as f64) - 2.5;
            let row = ((k / 6) as f64) - 2.5;
            (col * 5.0, row * 5.0)
        };
        entry.x = (PAD_L + sx * inner_w + jx).clamp(PAD_L + 6.0, PLOT_W - PAD_R - 6.0);
        entry.y = (PAD_T + (1.0 - sy) * inner_h + jy).clamp(PAD_T + 8.0, PLOT_H - PAD_B - 8.0);
        entry.pareto = !snapshot.iter().any(|other| {
            other.id != entry.id
                && other.speed_score >= entry.speed_score
                && other.quality_score >= entry.quality_score
                && (other.speed_score > entry.speed_score
                    || other.quality_score > entry.quality_score)
        });
    }

    entries.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));

    let mut labeled_buckets: BTreeMap<(&'static str, u32, u32), bool> = BTreeMap::new();
    let mut placed: Vec<(f64, f64)> = Vec::new();
    for entry in &mut entries {
        if !entry.pareto {
            continue;
        }
        let bkey = (
            brand_meta(entry.brand).0,
            (entry.speed_score * 10.0).round() as u32,
            (entry.quality_score * 10.0).round() as u32,
        );
        if labeled_buckets.contains_key(&bkey) {
            continue;
        }
        labeled_buckets.insert(bkey, true);
        entry.show_label = true;

        let mut dy = if entry.y < PAD_T + 34.0 { 22.0 } else { -20.0 };
        for &(px, py) in &placed {
            if (entry.x - px).abs() < 110.0 && ((entry.y + dy) - py).abs() < 22.0 {
                dy = if dy < 0.0 { 22.0 } else { -22.0 };
            }
        }
        entry.label_dy = dy;
        placed.push((entry.x, entry.y + dy));
    }

    entries
}

#[component]
pub fn ModelsScreen(#[prop(optional)] on_navigate: Option<Callback<Route>>) -> impl IntoView {
    let store = use_store();
    let modality = RwSignal::new(CompareModality::SpeechToText);
    let engine_filter = RwSignal::new(EngineFilter::All);
    let ram_filter = RwSignal::new(RamFilter::All);
    let query = RwSignal::new(String::new());
    let highlighted_id = RwSignal::new(None::<String>);

    let jump_to = Callback::new(move |id: String| {
        highlighted_id.set(Some(id.clone()));
        if let Some(win) = web_sys::window()
            && let Some(doc) = win.document()
            && let Some(el) = doc.get_element_by_id(&format!("model-row-{id}"))
        {
            el.scroll_into_view();
        }
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(2200).await;
            highlighted_id.update(|cur| {
                if cur.as_deref() == Some(id.as_str()) {
                    *cur = None;
                }
            });
        });
    });

    let rec_id = Memo::new(move |_| store.device_report.get().map(|r| r.recommendation.model_id));
    let filtered_models = Memo::new(move |_| {
        let base = filter_models(&store.models.get(), engine_filter.get(), &query.get());
        let rf = ram_filter.get();
        let dev = store.device_report.get().map(|r| r.device);
        base.into_iter()
            .filter(|m| match rf {
                RamFilter::All => true,
                RamFilter::Fits => matches!(
                    assess_hardware_fit(dev.as_ref(), m.min_ram_gb, m.size_mb, false),
                    HardwareFit::Compatible
                ),
                RamFilter::Lite => RamTier::from_ram(m.min_ram_gb) == RamTier::Lite,
                RamFilter::Standard => RamTier::from_ram(m.min_ram_gb) == RamTier::Standard,
                RamFilter::Heavy => RamTier::from_ram(m.min_ram_gb) == RamTier::Heavy,
            })
            .collect::<Vec<_>>()
    });
    let installed_ids = Memo::new(move |_| {
        filtered_models
            .get()
            .into_iter()
            .filter(|m| m.downloaded)
            .map(|m| m.id)
            .collect::<Vec<_>>()
    });
    let available_ids = Memo::new(move |_| {
        let rid = rec_id.get();
        let mut avail: Vec<_> = filtered_models
            .get()
            .into_iter()
            .filter(|m| !m.downloaded)
            .collect();
        avail.sort_by_key(|m| if Some(&m.id) == rid.as_ref() { 0 } else { 1 });
        avail.into_iter().map(|m| m.id).collect::<Vec<_>>()
    });

    let tabs = [
        (EngineFilter::All, None, "All Engines"),
        (
            EngineFilter::Parakeet,
            Some(EngineKind::Parakeet),
            "NVIDIA Parakeet",
        ),
        (
            EngineFilter::Whisper,
            Some(EngineKind::Whisper),
            "OpenAI Whisper",
        ),
        (
            EngineFilter::TinyAsr,
            Some(EngineKind::TinyAsr),
            "Telegram TinyASR",
        ),
        (EngineFilter::Downloaded, None, "Installed"),
    ];

    view! {
        <Page>
            <PageHeader
                title="Speech Models"
                description="Compare Speech-to-Text and Text-to-Speech engines across speed, quality, and your device RAM & GPU fit."
                actions=Box::new(move || view! {
                    {move || store.device_report.get().map(|rep| view! {
                        <span class="flex items-center gap-2 type-small text-ink-muted">
                            <Icon kind=IconKind::Laptop size=14 />
                            {rep.device.summary}
                        </span>
                    })}
                }.into_any())
            />

            <div class="mb-5 flex flex-wrap items-center justify-between gap-3">
                <div class="inline-flex rounded-control border border-line bg-surface-sunken p-1" role="tablist">
                    <button
                        type="button"
                        role="tab"
                        on:click=move |_| modality.set(CompareModality::SpeechToText)
                        class=move || format!(
                            "inline-flex items-center gap-2 rounded-inner px-3.5 py-1.5 type-small font-medium transition-colors {}",
                            if modality.get() == CompareModality::SpeechToText {
                                "bg-surface text-ink shadow-card"
                            } else {
                                "text-ink-muted hover:text-ink"
                            }
                        )
                    >
                        <Icon kind=IconKind::Mic size=14 />
                        "Speech-to-Text"
                        <span class="rounded-full bg-surface-sunken px-1.5 py-0.5 type-caption tabular-nums text-ink-muted">
                            {move || store.models.get().len()}
                        </span>
                    </button>
                    <button
                        type="button"
                        role="tab"
                        on:click=move |_| modality.set(CompareModality::TextToSpeech)
                        class=move || format!(
                            "inline-flex items-center gap-2 rounded-inner px-3.5 py-1.5 type-small font-medium transition-colors {}",
                            if modality.get() == CompareModality::TextToSpeech {
                                "bg-surface text-ink shadow-card"
                            } else {
                                "text-ink-muted hover:text-ink"
                            }
                        )
                    >
                        <Icon kind=IconKind::AudioLines size=14 />
                        "Text-to-Speech"
                        <span class="rounded-full bg-surface-sunken px-1.5 py-0.5 type-caption tabular-nums text-ink-muted">
                            {move || store.tts_models.get().len()}
                        </span>
                    </button>
                </div>

                {on_navigate.map(|nav| view! {
                    <Button
                        variant=ButtonVariant::Secondary
                        size=ButtonSize::Sm
                        icon=IconKind::ArrowUpRight
                        on_click=Callback::new(move |_| nav.run(Route::Tts))
                    >
                        "Open Text to Speech Studio"
                    </Button>
                })}
            </div>

            <Show
                when=move || modality.get() == CompareModality::SpeechToText
                fallback=move || view! {
                    <div>
                        <ComparisonCard
                            modality=CompareModality::TextToSpeech
                            models=Signal::derive(Vec::new)
                            tts_models=store.tts_models.into()
                            selected_id=Signal::derive(move || store.settings.get().map(|s| s.selected_tts_model).unwrap_or_default())
                            on_select=jump_to
                        />
                        <TtsModelsSection highlighted=highlighted_id />
                    </div>
                }
            >
                <div>
                    {move || {
                        let rep = store.device_report.get()?;
                        let rid = rep.recommendation.model_id.clone();
                        let m = store.models.get().into_iter().find(|m| m.id == rid && !m.downloaded)?;
                        let rec_engine = m.engine;
                        let rec_provider = provider_name(rec_engine);
                        let rec_name = m.name.clone();
                        let rec_mid = m.id.clone();
                        Some(view! {
                            <Card padding="none" class="mb-6 flex items-center gap-4 px-5 py-4">
                                <ProviderLogo engine=rec_engine tile=true size=20 />
                                <div class="min-w-0 flex-1">
                                    <div class="type-label">{format!("{rec_provider} {rec_name} is recommended for your {}", rep.device.chip)}</div>
                                    <p class="mt-0.5 type-small text-ink-secondary">{rep.recommendation.reason}</p>
                                </div>
                                <div class="w-[148px] shrink-0">
                                    <DownloadAction model_id=rec_mid accent=true />
                                </div>
                            </Card>
                        })
                    }}

                    <div class="mb-3 flex flex-wrap items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-1.5" role="tablist">
                            {tabs.into_iter().map(|(tab, icon_eng, lbl)| {
                                let tab_count = move || {
                                    let models = store.models.get();
                                    match tab {
                                        EngineFilter::All => models.len(),
                                        EngineFilter::Parakeet => models.iter().filter(|m| m.engine == EngineKind::Parakeet).count(),
                                        EngineFilter::Whisper => models.iter().filter(|m| m.engine == EngineKind::Whisper).count(),
                                        EngineFilter::TinyAsr => models.iter().filter(|m| m.engine == EngineKind::TinyAsr).count(),
                                        EngineFilter::Downloaded => models.iter().filter(|m| m.downloaded).count(),
                                    }
                                };
                                view! {
                                    <button
                                        type="button"
                                        role="tab"
                                        on:click=move |_| engine_filter.set(tab)
                                        class=move || format!(
                                            "inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 type-small font-medium transition-colors {}",
                                            if engine_filter.get() == tab {
                                                "border-primary bg-primary text-accent"
                                            } else {
                                                "border-line bg-surface text-ink-secondary hover:bg-hover hover:text-ink"
                                            }
                                        )
                                    >
                                        {icon_eng.map(|eng| view! { <ProviderLogo engine=eng size=13 /> })}
                                        {lbl} <span class="opacity-70 tabular-nums">{tab_count}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div class="relative w-full max-w-[280px]">
                            <span class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-ink-muted">
                                <Icon kind=IconKind::Search size=14 />
                            </span>
                            <input
                                type="text"
                                prop:value=move || query.get()
                                on:input=move |ev| query.set(event_target_value(&ev))
                                placeholder="Search model or brand (e.g. telegram, nvidia)"
                                class="h-9 w-full rounded-control border border-line bg-surface pr-3 pl-8 type-small text-ink outline-none focus:border-accent-ring"
                            />
                        </div>
                    </div>

                    <div class="mb-5 flex flex-wrap items-center gap-1.5">
                        {[
                            (RamFilter::All, "All RAM Tiers"),
                            (RamFilter::Fits, "Fits Device"),
                            (RamFilter::Lite, "Lite · ≤2 GB RAM"),
                            (RamFilter::Standard, "Standard · 4–6 GB RAM"),
                            (RamFilter::Heavy, "Heavy · 8+ GB RAM"),
                        ]
                        .into_iter()
                        .map(|(rf, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| ram_filter.set(rf)
                                    class=move || format!(
                                        "rounded-full border px-2.5 py-1 type-caption font-medium transition-colors {}",
                                        if ram_filter.get() == rf {
                                            "border-accent bg-accent-soft text-accent-ink"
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
                    </div>

                    <ComparisonCard
                        modality=CompareModality::SpeechToText
                        models=filtered_models.into()
                        tts_models=Signal::derive(Vec::new)
                        selected_id=Signal::derive(move || store.settings.get().map(|s| s.selected_model).unwrap_or_default())
                        on_select=jump_to
                    />

                    <Show when=move || !installed_ids.get().is_empty()>
                        <section class="mb-8">
                            <div class="mb-3 px-1">
                                <h2 class="type-section">"On this computer"</h2>
                                <p class="mt-0.5 type-small text-ink-secondary">"Click a model to use it for dictation."</p>
                            </div>
                            <Card padding="none">
                                <div class="hidden border-b border-line-subtle px-5 py-2.5 type-caption text-ink-muted @min-[760px]:grid @min-[760px]:grid-cols-[minmax(0,1fr)_112px_112px_64px_148px] items-center gap-x-6">
                                    <span>"Model"</span>
                                    <span>"Speed"</span>
                                    <span>"Accuracy"</span>
                                    <span class="text-right">"Size"</span>
                                    <span />
                                </div>
                                <div class="divide-y divide-line-subtle">
                                    <For
                                        each=move || installed_ids.get()
                                        key=|id| id.clone()
                                        children=move |id| view! { <ModelRow model_id=id rec_id=rec_id highlighted=highlighted_id /> }
                                    />
                                </div>
                            </Card>
                        </section>
                    </Show>

                    <Show when=move || !available_ids.get().is_empty()>
                        <section class="mb-8">
                            <div class="mb-3 px-1">
                                <h2 class="type-section">"Available to download"</h2>
                                <p class="mt-0.5 type-small text-ink-secondary">"Separated by speed, accuracy, and detected device RAM & GPU fit."</p>
                            </div>
                            <Card padding="none">
                                <div class="hidden border-b border-line-subtle px-5 py-2.5 type-caption text-ink-muted @min-[760px]:grid @min-[760px]:grid-cols-[minmax(0,1fr)_112px_112px_64px_148px] items-center gap-x-6">
                                    <span>"Model"</span>
                                    <span>"Speed"</span>
                                    <span>"Accuracy"</span>
                                    <span class="text-right">"Size"</span>
                                    <span />
                                </div>
                                <div class="divide-y divide-line-subtle">
                                    <For
                                        each=move || available_ids.get()
                                        key=|id| id.clone()
                                        children=move |id| view! { <ModelRow model_id=id rec_id=rec_id highlighted=highlighted_id /> }
                                    />
                                </div>
                            </Card>
                        </section>
                    </Show>

                    <Show when=move || filtered_models.get().is_empty()>
                        <Card class="mb-8 py-10 text-center">
                            <p class="type-label">{move || format!("No models match “{}”", query.get())}</p>
                            <p class="mt-1 type-small text-ink-secondary">"Try clearing your search or switching back to All Engines."</p>
                        </Card>
                    </Show>

                    <LocalModelImport default_expanded=false />
                </div>
            </Show>
        </Page>
    }
}

#[component]
fn ComparisonCard(
    modality: CompareModality,
    models: Signal<Vec<ModelStatus>>,
    tts_models: Signal<Vec<TtsModelStatus>>,
    selected_id: Signal<String>,
    on_select: Callback<String>,
) -> impl IntoView {
    let store = use_store();
    let view_mode = RwSignal::new(CompareView::LineCurve);
    let grouping = RwSignal::new(CompareGrouping::Models);
    let hovered_id = RwSignal::new(None::<String>);

    let title = if modality == CompareModality::SpeechToText {
        "Speech-to-Text Performance & Scaling"
    } else {
        "Text-to-Speech Performance & Hardware Fit"
    };
    let pillar_tag = if modality == CompareModality::SpeechToText {
        "STT LOCAL ENGINES · NVIDIA · OPENAI · TELEGRAM"
    } else {
        "TTS LOCAL MODELS · PIPER VITS · KOKORO ONNX · SYSTEM"
    };

    let entries_memo = Memo::new(move |_| {
        let grp = grouping.get();
        match modality {
            CompareModality::SpeechToText => build_stt_benchmark_entries(&models.get(), grp),
            CompareModality::TextToSpeech => build_tts_benchmark_entries(&tts_models.get(), grp),
        }
    });

    view! {
        <Card padding="lg" class="mb-8">
            <div class="mb-4 flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p class="type-overline text-ink-muted">{pillar_tag}</p>
                    <div class="mt-1 flex flex-wrap items-center gap-2">
                        <h2 class="type-section">{title}</h2>
                        <Badge>{move || format!("{} models", entries_memo.get().len())}</Badge>
                    </div>
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <div class="inline-flex flex-wrap rounded-control border border-line bg-surface-sunken p-0.5">
                        {[
                            (CompareView::LineCurve, "Line Graph"),
                            (CompareView::Rankings, "Leaderboard"),
                            (CompareView::Pareto, "Pareto Scatter"),
                            (CompareView::Bars, "RAM & Fit"),
                        ]
                        .into_iter()
                        .map(|(v, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| view_mode.set(v)
                                    class=move || format!(
                                        "rounded-inner px-2.5 py-1.5 type-small font-medium transition-colors {}",
                                        if view_mode.get() == v { "bg-surface text-ink shadow-card" } else { "text-ink-muted hover:text-ink" }
                                    )
                                >
                                    {lbl}
                                </button>
                            }
                        })
                        .collect_view()}
                    </div>

                    <div class="inline-flex rounded-control border border-line bg-surface-sunken p-0.5">
                        {[(CompareGrouping::Models, "Models"), (CompareGrouping::Labs, "Engines")].into_iter().map(|(g, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| grouping.set(g)
                                    class=move || format!(
                                        "rounded-inner px-2.5 py-1.5 type-small font-medium transition-colors {}",
                                        if grouping.get() == g { "bg-surface text-ink shadow-card" } else { "text-ink-muted hover:text-ink" }
                                    )
                                >
                                    {lbl}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>

            {move || {
                let entries = entries_memo.get();
                if entries.is_empty() {
                    return view! {
                        <div class="flex h-[200px] items-center justify-center rounded-control border border-dashed border-line type-small text-ink-muted">
                            "No models match the active filter."
                        </div>
                    }.into_any();
                }

                let frontier_leader = entries.first().cloned();
                let balanced_pick = entries
                    .iter()
                    .find(|e| e.brand == BrandKind::OpenAi || e.brand == BrandKind::Kokoro)
                    .or_else(|| entries.get(1))
                    .cloned();
                let efficient = entries
                    .iter()
                    .max_by(|a, b| a.speed_score.total_cmp(&b.speed_score))
                    .cloned();

                let callouts = [
                    ("TOP SCORE", frontier_leader),
                    ("BALANCED", balanced_pick),
                    ("FASTEST", efficient),
                ];

                let active_view = view_mode.get();
                let inner_w = PLOT_W - PAD_L - PAD_R;
                let inner_h = PLOT_H - PAD_T - PAD_B;
                let x_for = move |s: f64| PAD_L + ((s - MIN_SPD) / (MAX_SPD - MIN_SPD)) * inner_w;
                let y_for = move |a: f64| PAD_T + (1.0 - (a - MIN_ACC) / (MAX_ACC - MIN_ACC)) * inner_h;

                let mut frontier_entries: Vec<BenchmarkEntry> =
                    entries.iter().filter(|e| e.pareto).cloned().collect();
                frontier_entries.sort_by(|a, b| a.x.total_cmp(&b.x));
                let step_path = if frontier_entries.is_empty() {
                    String::new()
                } else {
                    let mut d = format!("M {:.1} {:.1}", frontier_entries[0].x, frontier_entries[0].y);
                    for win in frontier_entries.windows(2) {
                        d.push_str(&format!(" L {:.1} {:.1} L {:.1} {:.1}", win[0].x, win[1].y, win[1].x, win[1].y));
                    }
                    d
                };
                let mut frontier_ranked: Vec<BenchmarkEntry> =
                    entries.iter().filter(|e| e.show_label).cloned().collect();
                frontier_ranked.sort_by_key(|a| std::cmp::Reverse(a.score));

                let entries_for_tip = entries.clone();
                let score_min = entries.iter().map(|e| e.score).min().unwrap_or(900).saturating_sub(80);
                let score_max = entries.iter().map(|e| e.score).max().unwrap_or(1500) + 40;
                let score_span = (score_max - score_min).max(1) as f64;
                let bar_color = if modality == CompareModality::SpeechToText {
                    "bg-[#4ADE80]"
                } else {
                    "bg-[#38BDF8]"
                };
                let line_color = if modality == CompareModality::SpeechToText {
                    "#4ADE80"
                } else {
                    "#38BDF8"
                };

                // Build multi-series scaling curves per brand sorted by speed_score ascending.
                let mut brand_curves: BTreeMap<&'static str, (BrandKind, String, Vec<BenchmarkEntry>)> = BTreeMap::new();
                for e in &entries {
                    let lab = brand_meta(e.brand).0;
                    brand_curves
                        .entry(lab)
                        .or_insert_with(|| (e.brand, String::new(), Vec::new()))
                        .2
                        .push(e.clone());
                }
                for (brand, color, pts) in brand_curves.values_mut() {
                    pts.sort_by(|a, b| a.speed_score.total_cmp(&b.speed_score));
                    *color = match brand {
                        BrandKind::Nvidia => "#76B900".into(),
                        BrandKind::OpenAi => "#E5E7EB".into(),
                        BrandKind::TinyAsr => "#26A5E4".into(),
                        BrandKind::Piper => "#22C55E".into(),
                        BrandKind::Kokoro => "#EC4899".into(),
                        BrandKind::AppleSystem => "#38BDF8".into(),
                    };
                }

                let device_ram = store.device_report.get().map(|r| r.device.ram_gb).unwrap_or(16).max(1);

                view! {
                    <div>
                        <div class="mb-5 grid grid-cols-1 gap-3 border-y border-line-subtle py-4 md:grid-cols-3">
                            {callouts.into_iter().map(|(kicker, item)| {
                                match item {
                                    Some(it) => view! {
                                        <button
                                            type="button"
                                            on:click=move |_| on_select.run(it.id.clone())
                                            class="flex flex-col items-start rounded-control px-2 py-1 text-left transition-colors hover:bg-hover/60"
                                        >
                                            <span class="type-overline text-ink-muted">{kicker}</span>
                                            <div class="mt-1.5 flex items-center gap-2">
                                                <BrandLogo brand=it.brand size=16 />
                                                <span class="truncate type-label">{it.name}</span>
                                            </div>
                                            <p class="mt-1 type-caption text-ink-secondary">
                                                {format!("Score {} · {} · {}", it.score, it.metric_label, it.detail)}
                                            </p>
                                        </button>
                                    }.into_any(),
                                    None => ().into_any(),
                                }
                            }).collect_view()}
                        </div>

                        {match active_view {
                            CompareView::LineCurve => {
                                let curves: Vec<_> = brand_curves.into_iter().collect();
                                let curve_entries = entries.clone();
                                view! {
                                    <div>
                                        <div class="mb-3 flex flex-wrap items-center gap-4">
                                            {curves.iter().map(|(lab, (_, clr, _))| view! {
                                                <span class="inline-flex items-center gap-2 type-caption text-ink-secondary">
                                                    <span class="h-2.5 w-2.5 rounded-full" style=format!("background:{clr}") />
                                                    {*lab}
                                                </span>
                                            }).collect_view()}
                                        </div>
                                        <div class="rounded-control border border-line-subtle bg-surface-sunken p-3">
                                            <svg viewBox=format!("0 0 {PLOT_W} {PLOT_H}") class="h-auto w-full select-none overflow-visible">
                                                {[6, 7, 8, 9, 10].into_iter().map(|acc| {
                                                    let y = y_for(acc as f64);
                                                    view! {
                                                        <g>
                                                            <line x1=PAD_L y1=y x2=PLOT_W - PAD_R y2=y stroke="var(--line-subtle)" stroke-width="1" />
                                                            <text x=PAD_L - 8.0 y=y + 3.0 text-anchor="end" font-size="10" fill="var(--ink-muted)">{acc}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                                {[5, 6, 7, 8, 9, 10].into_iter().map(|spd| {
                                                    let x = x_for(spd as f64);
                                                    view! {
                                                        <g>
                                                            <line x1=x y1=PAD_T x2=x y2=PLOT_H - PAD_B stroke="var(--line-subtle)" stroke-width="1" />
                                                            <text x=x y=PLOT_H - PAD_B + 16.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">{spd}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                                <text x=PAD_L + inner_w / 2.0 y=PLOT_H - 5.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">
                                                    "Throughput Speed Score (→ faster)"
                                                </text>
                                                <text
                                                    x="13"
                                                    y=PAD_T + inner_h / 2.0
                                                    text-anchor="middle"
                                                    font-size="10"
                                                    fill="var(--ink-muted)"
                                                    transform=format!("rotate(-90 13 {})", PAD_T + inner_h / 2.0)
                                                >
                                                    "Quality / Accuracy"
                                                </text>

                                                {curves.into_iter().map(|(_, (_, clr, pts))| {
                                                    let d = pts
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, p)| format!("{} {:.1} {:.1}", if i == 0 { "M" } else { "L" }, p.x, p.y))
                                                        .collect::<Vec<_>>()
                                                        .join(" ");
                                                    let area_d = if pts.len() >= 2 {
                                                        let first = &pts[0];
                                                        let last = &pts[pts.len() - 1];
                                                        let base_y = PLOT_H - PAD_B;
                                                        format!("{d} L {:.1} {:.1} L {:.1} {:.1} Z", last.x, base_y, first.x, base_y)
                                                    } else {
                                                        String::new()
                                                    };
                                                    view! {
                                                        <g>
                                                            {(!area_d.is_empty()).then(|| view! {
                                                                <path d=area_d fill=clr.clone() fill-opacity="0.08" />
                                                            })}
                                                            {(pts.len() >= 2).then(|| view! {
                                                                <path d=d fill="none" stroke=clr.clone() stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" />
                                                            })}
                                                        </g>
                                                    }
                                                }).collect_view()}

                                                {curve_entries.into_iter().map(|e| {
                                                    let id_enter = e.id.clone();
                                                    let id_leave = e.id.clone();
                                                    let id_click = e.id.clone();
                                                    let id_hov = e.id.clone();
                                                    let clr = match e.brand {
                                                        BrandKind::Nvidia => "#76B900",
                                                        BrandKind::OpenAi => "#E5E7EB",
                                                        BrandKind::TinyAsr => "#26A5E4",
                                                        BrandKind::Piper => "#22C55E",
                                                        BrandKind::Kokoro => "#EC4899",
                                                        BrandKind::AppleSystem => "#38BDF8",
                                                    };
                                                    let is_hovered = Signal::derive(move || hovered_id.get().as_deref() == Some(id_hov.as_str()));
                                                    view! {
                                                        <g
                                                            class="cursor-pointer"
                                                            on:mouseenter=move |_| hovered_id.set(Some(id_enter.clone()))
                                                            on:mouseleave=move |_| hovered_id.update(|cur| {
                                                                if cur.as_deref() == Some(id_leave.as_str()) {
                                                                    *cur = None;
                                                                }
                                                            })
                                                            on:click=move |_| on_select.run(id_click.clone())
                                                        >
                                                            <circle
                                                                cx=e.x
                                                                cy=e.y
                                                                r=move || if is_hovered.get() { "7" } else { "4.8" }
                                                                fill=clr
                                                                stroke="var(--surface)"
                                                                stroke-width="1.5"
                                                            />
                                                        </g>
                                                    }
                                                }).collect_view()}
                                            </svg>

                                            {move || {
                                                let hid = hovered_id.get()?;
                                                let item = entries_for_tip.iter().find(|e| e.id == hid)?;
                                                Some(view! {
                                                    <div class="mt-2.5 flex flex-wrap items-center justify-between gap-2 rounded-control border border-line bg-surface px-3.5 py-2">
                                                        <div class="flex items-center gap-2">
                                                            <BrandLogo brand=item.brand size=15 />
                                                            <span class="type-small font-medium">{item.name.clone()}</span>
                                                        </div>
                                                        <span class="type-caption tabular-nums text-ink-secondary">
                                                            {format!("Score {} ± {} · Speed {:.1} · Quality {:.1} · {}", item.score, item.ci_half, item.speed_score, item.quality_score, item.metric_label)}
                                                        </span>
                                                    </div>
                                                })
                                            }}
                                        </div>
                                        <p class="mt-2 type-caption text-ink-muted">
                                            "Multi-engine performance trajectory curves showing quality scaling vs throughput speed. Hover or click any node to jump to the model."
                                        </p>
                                    </div>
                                }.into_any()
                            }
                            CompareView::Rankings => {
                                let bar_entries = entries.clone();
                                view! {
                                    <div>
                                        <div class="overflow-x-auto pb-2">
                                            <div class="flex w-max min-w-full flex-nowrap items-end gap-3 border-b border-line-subtle px-2 pt-8 pb-2">
                                                {bar_entries.into_iter().map(|e| {
                                                    let id_click = e.id.clone();
                                                    let h_px = (32.0 + ((e.score - score_min) as f64 / score_span) * 148.0).clamp(32.0, 180.0);
                                                    let ci_px = ((e.ci_half as f64 / score_span) * 140.0).clamp(6.0, 18.0);
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_select.run(id_click.clone())
                                                            class="group flex w-[68px] shrink-0 flex-col items-center text-center"
                                                        >
                                                            <span class="mb-1.5 type-caption font-medium tabular-nums text-ink-secondary group-hover:text-ink">
                                                                {e.score}
                                                            </span>
                                                            <div class="relative flex w-10 items-end justify-center" style="height:184px;">
                                                                <div
                                                                    class=format!("relative w-full rounded-t-[4px] transition-opacity group-hover:opacity-85 {bar_color}")
                                                                    style=format!("height:{h_px:.1}px;")
                                                                >
                                                                    <span
                                                                        aria-hidden="true"
                                                                        class="pointer-events-none absolute left-1/2 -translate-x-1/2 border-x border-transparent"
                                                                        style=format!("top:-{:.1}px; height:{:.1}px;", ci_px / 2.0, ci_px)
                                                                    >
                                                                        <span class="mx-auto block h-full w-[1.5px] bg-ink/70" />
                                                                        <span class="absolute top-0 left-1/2 h-[1.5px] w-2.5 -translate-x-1/2 bg-ink/70" />
                                                                        <span class="absolute bottom-0 left-1/2 h-[1.5px] w-2.5 -translate-x-1/2 bg-ink/70" />
                                                                    </span>
                                                                </div>
                                                            </div>
                                                            <div class="mt-2.5 flex flex-col items-center gap-1">
                                                                <BrandLogo brand=e.brand size=15 />
                                                                <span class="line-clamp-2 max-w-[66px] text-[11px] leading-[13px] text-ink-secondary group-hover:text-ink">
                                                                    {e.short_name}
                                                                </span>
                                                            </div>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                        <p class="mt-2 type-caption text-ink-muted">
                                            "Ranked by composite Speed × Accuracy score with 95% variance whiskers."
                                        </p>
                                    </div>
                                }.into_any()
                            }
                            CompareView::Pareto => {
                                let pareto_entries = entries.clone();
                                let sel_clone = selected_id.get();
                                view! {
                                    <div class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1.4fr)_280px]">
                                        <div class="relative rounded-control border border-line-subtle bg-surface-sunken p-3">
                                            <svg viewBox=format!("0 0 {PLOT_W} {PLOT_H}") class="h-auto w-full select-none overflow-visible">
                                                {[6, 7, 8, 9, 10].into_iter().map(|acc| {
                                                    let y = y_for(acc as f64);
                                                    view! {
                                                        <g>
                                                            <line x1=PAD_L y1=y x2=PLOT_W - PAD_R y2=y stroke="var(--line-subtle)" stroke-width="1" />
                                                            <text x=PAD_L - 8.0 y=y + 3.0 text-anchor="end" font-size="10" fill="var(--ink-muted)">{acc}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                                {[5, 6, 7, 8, 9, 10].into_iter().map(|spd| {
                                                    let x = x_for(spd as f64);
                                                    view! {
                                                        <g>
                                                            <line x1=x y1=PAD_T x2=x y2=PLOT_H - PAD_B stroke="var(--line-subtle)" stroke-width="1" />
                                                            <text x=x y=PLOT_H - PAD_B + 16.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">{spd}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                                <text x=PAD_L + inner_w / 2.0 y=PLOT_H - 5.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">
                                                    "Speed / Latency Score (→ faster)"
                                                </text>
                                                <text
                                                    x="13"
                                                    y=PAD_T + inner_h / 2.0
                                                    text-anchor="middle"
                                                    font-size="10"
                                                    fill="var(--ink-muted)"
                                                    transform=format!("rotate(-90 13 {})", PAD_T + inner_h / 2.0)
                                                >
                                                    "Accuracy / Quality"
                                                </text>

                                                {(!step_path.is_empty()).then(|| view! {
                                                    <path d=step_path fill="none" stroke=line_color stroke-width="2" stroke-opacity="0.85" />
                                                })}

                                                {pareto_entries.into_iter().map(|e| {
                                                    let id_enter = e.id.clone();
                                                    let id_leave = e.id.clone();
                                                    let id_click = e.id.clone();
                                                    let id_hov = e.id.clone();
                                                    let is_hovered = Signal::derive(move || hovered_id.get().as_deref() == Some(id_hov.as_str()));
                                                    let is_sel = e.id == sel_clone;
                                                    let svg_paths = brand_meta(e.brand).1;
                                                    let show_pill = e.show_label || is_sel;
                                                    let pill_w = (e.short_name.len() as f64 * 6.0 + 16.0).max(52.0);
                                                    let pill_x = (e.x - pill_w / 2.0).clamp(PAD_L, PLOT_W - PAD_R - pill_w);
                                                    let pill_y = e.y + e.label_dy - 9.0;
                                                    view! {
                                                        <g
                                                            class="cursor-pointer"
                                                            on:mouseenter=move |_| hovered_id.set(Some(id_enter.clone()))
                                                            on:mouseleave=move |_| hovered_id.update(|cur| {
                                                                if cur.as_deref() == Some(id_leave.as_str()) {
                                                                    *cur = None;
                                                                }
                                                            })
                                                            on:click=move |_| on_select.run(id_click.clone())
                                                        >
                                                            {if show_pill {
                                                                view! {
                                                                    <g>
                                                                        <rect
                                                                            x=e.x - 11.0
                                                                            y=e.y - 11.0
                                                                            width="22"
                                                                            height="22"
                                                                            rx="5"
                                                                            fill=line_color
                                                                            stroke="var(--surface)"
                                                                            stroke-width="1.5"
                                                                        />
                                                                        <g
                                                                            transform=format!("translate({:.1}, {:.1}) scale(0.58)", e.x - 7.0, e.y - 7.0)
                                                                            color="#0a0a0a"
                                                                            inner_html=svg_paths
                                                                        />
                                                                        <rect
                                                                            x=pill_x
                                                                            y=pill_y
                                                                            width=pill_w
                                                                            height="18"
                                                                            rx="4"
                                                                            fill="var(--surface)"
                                                                            stroke="var(--line)"
                                                                            stroke-width="1"
                                                                        />
                                                                        <text
                                                                            x=pill_x + pill_w / 2.0
                                                                            y=pill_y + 12.2
                                                                            text-anchor="middle"
                                                                            font-size="9.5"
                                                                            font-weight="600"
                                                                            fill="var(--ink)"
                                                                        >
                                                                            {e.short_name.clone()}
                                                                        </text>
                                                                    </g>
                                                                }.into_any()
                                                            } else {
                                                                view! {
                                                                    <rect
                                                                        x=move || if is_hovered.get() { e.x - 6.0 } else { e.x - 4.5 }
                                                                        y=move || if is_hovered.get() { e.y - 6.0 } else { e.y - 4.5 }
                                                                        width=move || if is_hovered.get() { "12" } else { "9" }
                                                                        height=move || if is_hovered.get() { "12" } else { "9" }
                                                                        rx="2.5"
                                                                        fill="var(--ink-muted)"
                                                                        fill-opacity="0.55"
                                                                        stroke="var(--surface)"
                                                                        stroke-width="1"
                                                                    />
                                                                }.into_any()
                                                            }}
                                                        </g>
                                                    }
                                                }).collect_view()}
                                            </svg>

                                            {move || {
                                                let hid = hovered_id.get()?;
                                                let item = entries_for_tip.iter().find(|e| e.id == hid)?;
                                                Some(view! {
                                                    <div class="mt-2.5 flex flex-wrap items-center justify-between gap-2 rounded-control border border-line bg-surface px-3.5 py-2">
                                                        <div class="flex items-center gap-2">
                                                            <BrandLogo brand=item.brand size=15 />
                                                            <span class="type-small font-medium">{item.name.clone()}</span>
                                                        </div>
                                                        <span class="type-caption tabular-nums text-ink-secondary">
                                                            {format!("Score {} · Speed {:.1} · Quality {:.1} · {}", item.score, item.speed_score, item.quality_score, item.metric_label)}
                                                        </span>
                                                    </div>
                                                })
                                            }}
                                        </div>

                                        <div class="flex flex-col rounded-control border border-line-subtle bg-surface-sunken p-4">
                                            <div class="mb-3 flex items-center justify-between">
                                                <span class="type-label">"Pareto Frontier"</span>
                                                <span class="type-caption text-ink-muted">"Score · Footprint"</span>
                                            </div>
                                            <div class="divide-y divide-line-subtle">
                                                {frontier_ranked.into_iter().enumerate().map(|(idx, f)| {
                                                    let fid = f.id.clone();
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_select.run(fid.clone())
                                                            class="flex w-full items-center justify-between gap-2 py-2.5 text-left transition-colors hover:bg-hover/60"
                                                        >
                                                            <div class="flex min-w-0 items-center gap-2">
                                                                <span class="w-4 type-caption tabular-nums text-ink-muted">{idx + 1}</span>
                                                                <BrandLogo brand=f.brand size=14 />
                                                                <span class="truncate type-small font-medium">{f.short_name}</span>
                                                            </div>
                                                            <span class="shrink-0 type-caption tabular-nums text-ink-secondary">
                                                                {format!("{} · {}", f.score, f.metric_label)}
                                                            </span>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            CompareView::Bars => {
                                let bar_list = entries;
                                view! {
                                    <div class="max-h-[420px] space-y-2 overflow-y-auto pr-1">
                                        {bar_list.into_iter().map(|e| {
                                            let id = e.id.clone();
                                            let ram_pct = ((e.min_ram_gb as f64 / device_ram as f64) * 100.0).clamp(6.0, 100.0);
                                            let over_ram = e.min_ram_gb > device_ram;
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| on_select.run(id.clone())
                                                    class="grid w-full grid-cols-[minmax(150px,1.25fr)_1fr_1fr_92px] items-center gap-3 rounded-control px-2.5 py-1.5 text-left transition-colors hover:bg-hover"
                                                >
                                                    <div class="flex min-w-0 items-center gap-2">
                                                        <BrandLogo brand=e.brand size=14 />
                                                        <span class="truncate type-small font-medium">{e.name}</span>
                                                    </div>
                                                    <div class="flex items-center gap-2">
                                                        <div class="h-2 flex-1 overflow-hidden rounded-full bg-hover">
                                                            <div class=format!("h-full rounded-full {bar_color}") style=format!("width:{}%", e.speed_score * 10.0) />
                                                        </div>
                                                        <span class="w-7 text-right type-caption tabular-nums text-ink-muted">{format!("{:.1}", e.speed_score)}</span>
                                                    </div>
                                                    <div class="flex items-center gap-2">
                                                        <div class="h-2 flex-1 overflow-hidden rounded-full bg-hover">
                                                            <div
                                                                class=format!("h-full rounded-full {}", if over_ram { "bg-danger" } else { "bg-ink" })
                                                                style=format!("width:{ram_pct:.1}%")
                                                            />
                                                        </div>
                                                        <span class="w-12 text-right type-caption tabular-nums text-ink-muted">{format!("{} GB", e.min_ram_gb)}</span>
                                                    </div>
                                                    <span class="text-right type-caption tabular-nums text-ink-secondary">{e.metric_label}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                }.into_any()
            }}
        </Card>
    }
}

#[component]
fn ModelRow(
    model_id: String,
    rec_id: Memo<Option<String>>,
    highlighted: RwSignal<Option<String>>,
) -> impl IntoView {
    let store = use_store();
    let mid = StoredValue::new(model_id);
    let confirming = RwSignal::new(false);

    let live_model = Memo::new(move |_| {
        let target = mid.get_value();
        store.models.get().into_iter().find(|m| m.id == target)
    });

    let active = Signal::derive(move || {
        live_model.get().is_some_and(|m| m.downloaded)
            && store
                .settings
                .get()
                .is_some_and(|s| s.selected_model == mid.get_value())
    });
    let selectable =
        Signal::derive(move || live_model.get().is_some_and(|m| m.downloaded) && !active.get());

    view! {
        <Show when=move || live_model.get().is_some()>
            {move || {
                let model = live_model.get()?;
                let dev = store.device_report.get().map(|r| r.device);
                let fit = assess_hardware_fit(dev.as_ref(), model.min_ram_gb, model.size_mb, false);
                let speed_str = speed_tier(model.speed);
                let acc_str = accuracy_tier(model.accuracy);
                let langs_str = format_languages(model.english_only, &model.languages);
                let sz_str = format_model_size(if model.downloaded {
                    model.size_mb
                } else {
                    model.download_mb
                });
                let accel_mb = model.accelerator_mb;
                let accel_mid = model.id.clone();
                let is_dl = model.downloaded;
                let is_downloading = model.downloading;
                let recommended = rec_id.get().as_deref() == Some(model.id.as_str());
                let ram_badge = RamTier::from_ram(model.min_ram_gb).badge();
                let mname_del = model.name.clone();
                let msize_del = model.size_mb;
                let row_id = mid.get_value();
                let click_id = mid.get_value();
                let hl_id = mid.get_value();
                let err_id = mid.get_value();
                let del_id = mid.get_value();

                Some(view! {
                    <div
                        id=format!("model-row-{row_id}")
                        on:click=move |_| {
                            if selectable.get() {
                                let target = click_id.clone();
                                store.save_settings_with(move |s| s.selected_model = target);
                            }
                        }
                        class=move || format!(
                            "group/row px-5 py-4 transition-colors first:rounded-t-card last:rounded-b-card {} {} {}",
                            if selectable.get() { "cursor-pointer hover:bg-hover/50" } else { "" },
                            if active.get() { "bg-accent-soft/40" } else { "" },
                            if highlighted.get().as_deref() == Some(hl_id.as_str()) { "ring-2 ring-accent ring-inset" } else { "" }
                        )
                    >
                        <div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 @min-[760px]:grid-cols-[minmax(0,1fr)_112px_112px_64px_148px]">
                            <div class="flex min-w-0 items-start gap-3.5">
                                {is_dl.then(|| view! {
                                    <span
                                        aria-hidden="true"
                                        class=move || format!(
                                            "mt-0.5 grid size-[18px] shrink-0 place-items-center rounded-full transition-colors {}",
                                            if active.get() { "bg-primary text-accent" } else { "border-[1.5px] border-line-strong group-hover/row:border-ink-muted" }
                                        )
                                    >
                                        {move || active.get().then(|| view! { <Icon kind=IconKind::Check size=11 /> })}
                                    </span>
                                })}
                                <ProviderLogo engine=model.engine tile=true size=16 />
                                <div class="min-w-0">
                                    <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                                        <h3 class="type-label">{model.name.clone()}</h3>
                                        <ProviderBadge engine=model.engine with_engine=true />
                                        {recommended.then(|| view! { <AccentBadge>"Recommended"</AccentBadge> })}
                                        {match fit {
                                            HardwareFit::Compatible => view! { <Badge>{ram_badge}</Badge> }.into_any(),
                                            HardwareFit::TooHeavy(msg) => view! {
                                                <Badge tone=Tone::Danger icon=IconKind::TriangleAlert>{msg}</Badge>
                                            }.into_any(),
                                        }}
                                    </div>
                                    <p class="mt-0.5 line-clamp-1 type-small text-ink-secondary">{model.description.clone()}</p>
                                    <div class="mt-1.5 flex flex-wrap items-center gap-x-3 gap-y-1 type-caption text-ink-muted">
                                        <span>{langs_str}</span>
                                        <span>{format!("{} GB RAM", model.min_ram_gb)}</span>
                                        <span class="@min-[760px]:hidden">{format!("{speed_str} · {acc_str} · {sz_str}")}</span>
                                        {(model.accelerator == Accelerator::Installed).then(|| view! {
                                            <span class="inline-flex items-center gap-1 text-ink-secondary">
                                                <Icon kind=IconKind::Zap size=11 /> "Neural Engine"
                                            </span>
                                        })}
                                        {(is_dl && model.accelerator == Accelerator::Missing && !is_downloading).then(|| {
                                            let amid = accel_mid.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |ev| {
                                                        ev.stop_propagation();
                                                        store.download_model(amid.clone(), Some(true));
                                                    }
                                                    class="inline-flex items-center gap-1 font-medium text-accent-ink hover:underline"
                                                >
                                                    <Icon kind=IconKind::Zap size=11 />
                                                    {format!("Speed up with the Neural Engine · {}", format_model_size(accel_mb))}
                                                </button>
                                            }
                                        })}
                                    </div>
                                </div>
                            </div>

                            <Meter score=model.speed tier=speed_str class="hidden @min-[760px]:block" />
                            <Meter score=model.accuracy tier=acc_str class="hidden @min-[760px]:block" />
                            <span class="hidden text-right type-small text-ink-secondary tabular-nums @min-[760px]:block">{sz_str}</span>

                            <div class="flex items-center justify-end gap-1.5">
                                {if is_dl && !is_downloading {
                                    view! {
                                        <div class="flex items-center gap-1.5">
                                            {move || if active.get() {
                                                let is_loading = store.engine_status.get().loading.as_deref() == Some(mid.get_value().as_str());
                                                if is_loading {
                                                    view! {
                                                        <span class="flex items-center gap-1.5 type-small text-ink-secondary">
                                                            <Spinner size=12 /> "Loading"
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    view! { <AccentBadge icon=IconKind::Check>"In use"</AccentBadge> }.into_any()
                                                }
                                            } else {
                                                view! {
                                                    <span class="type-small font-medium text-ink-secondary opacity-0 transition-opacity group-hover/row:opacity-100">
                                                        "Use"
                                                    </span>
                                                }.into_any()
                                            }}
                                            <div on:click=move |e| e.stop_propagation()>
                                                <IconButton
                                                    icon=IconKind::Trash
                                                    label="Delete model"
                                                    tone=Tone::Danger
                                                    size="sm"
                                                    on_click=Callback::new(move |_| confirming.set(true))
                                                />
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <DownloadAction model_id=model.id.clone() accent=false /> }.into_any()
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
                                    if let Err(e) = api::delete_model(&target).await {
                                        store.show_toast(e, true);
                                    } else {
                                        store.refresh_models();
                                    }
                                });
                            })
                            title=format!("Delete {mname_del}?")
                            description=format!("This frees {}. You can download it again at any time.", format_model_size(msize_del))
                            confirm_label="Delete"
                        />
                    </div>
                })
            }}
        </Show>
    }
}

#[component]
fn Meter(score: f64, tier: &'static str, #[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <div class=class>
            <div class="type-small text-ink">{tier}</div>
            <div class="mt-1.5 flex gap-1">
                {(0..5).map(|i| {
                    let fill = (score / 2.0 - (i as f64)).clamp(0.0, 1.0);
                    view! {
                        <span class="h-1 flex-1 overflow-hidden rounded-full bg-hover">
                            <span class="block h-full rounded-full bg-ink" style=format!("width:{}%", fill * 100.0) />
                        </span>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn DownloadAction(model_id: String, accent: bool) -> impl IntoView {
    let store = use_store();
    let mid_dl = StoredValue::new(model_id.clone());
    let mid_prog = StoredValue::new(model_id.clone());
    let mid_cancel = StoredValue::new(model_id.clone());
    let mid_err = StoredValue::new(model_id.clone());
    let mid_live = StoredValue::new(model_id);

    let is_downloading = Signal::derive(move || {
        let target = mid_live.get_value();
        store
            .models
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
                            on_click=Callback::new(move |_| store.download_model(mid_dl.get_value(), None))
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
                            let _ = api::cancel_download(&cid).await;
                        });
                    })
                />
            </div>
        </Show>
    }
}

#[component]
pub fn LocalModelImport(default_expanded: bool) -> impl IntoView {
    let store = use_store();
    let open = RwSignal::new(default_expanded);
    let models_dir = RwSignal::new(String::new());
    let selected_id = RwSignal::new(String::new());
    let source_path = RwSignal::new(String::new());
    let importing = RwSignal::new(false);
    let refreshing = RwSignal::new(false);

    Effect::new(move |_| {
        if open.get() {
            spawn_local(async move {
                if let Ok(d) = api::get_models_dir().await {
                    models_dir.set(d);
                }
            });
        }
    });

    Effect::new(move |_| {
        let models = store.models.get();
        if selected_id.get().is_empty()
            && let Some(first) = models.first()
        {
            selected_id.set(first.id.clone());
        }
    });

    let handle_import = move || {
        let mid = selected_id.get_untracked();
        let src = source_path.get_untracked().trim().to_string();
        if mid.is_empty() || src.is_empty() {
            return;
        }
        importing.set(true);
        spawn_local(async move {
            match api::import_model(&mid, &src).await {
                Ok(_) => {
                    source_path.set(String::new());
                    store.refresh_models();
                    store.show_toast("Local model imported", false);
                }
                Err(e) => store.show_toast(e, true),
            }
            importing.set(false);
        });
    };

    view! {
        <Show
            when=move || open.get()
            fallback=move || view! {
                <div class="mt-4 text-center">
                    <button
                        type="button"
                        on:click=move |_| open.set(true)
                        class="type-small font-medium text-ink-secondary underline-offset-4 hover:text-ink hover:underline"
                    >
                        "Already have a local model or can't reach Hugging Face?"
                    </button>
                </div>
            }
        >
            <Card class="mt-4 space-y-4">
                <div class="flex items-start justify-between gap-3">
                    <div>
                        <h3 class="type-label">"Use a local model"</h3>
                        <p class="mt-0.5 type-small text-ink-secondary">
                            "Import an existing model file or drop files directly into Typer's models folder."
                        </p>
                    </div>
                    {(!default_expanded).then(|| view! {
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=Callback::new(move |_| open.set(false))>
                            "Hide"
                        </Button>
                    })}
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        variant=ButtonVariant::Secondary
                        size=ButtonSize::Sm
                        icon=IconKind::FolderOpen
                        on_click=Callback::new(move |_| {
                            spawn_local(async move {
                                let _ = api::open_models_dir().await;
                            });
                        })
                    >
                        "Open models folder"
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        icon=IconKind::RotateCw
                        loading=refreshing
                        on_click=Callback::new(move |_| {
                            refreshing.set(true);
                            spawn_local(async move {
                                store.refresh_models();
                                gloo_timers::future::TimeoutFuture::new(300).await;
                                refreshing.set(false);
                            });
                        })
                    >
                        "Check folder"
                    </Button>
                    {move || {
                        let dir = models_dir.get();
                        (!dir.is_empty()).then(|| view! {
                            <span class="min-w-0 flex-1 truncate type-caption text-ink-muted">{dir}</span>
                        })
                    }}
                </div>

                <div class="grid grid-cols-1 gap-2 @min-[640px]:grid-cols-[200px_1fr_auto]">
                    <select
                        prop:value=move || selected_id.get()
                        on:change=move |ev| selected_id.set(event_target_value(&ev))
                        class="h-9 rounded-control border border-line bg-surface px-2.5 type-small text-ink outline-none focus:border-accent-ring"
                    >
                        {move || store.models.get().into_iter().map(|m| {
                            view! { <option value=m.id>{m.name}</option> }
                        }).collect_view()}
                    </select>
                    <input
                        type="text"
                        prop:value=move || source_path.get()
                        on:input=move |ev| source_path.set(event_target_value(&ev))
                        placeholder="/path/to/ggml-base.bin, .tzf, or Parakeet folder"
                        class="h-9 rounded-control border border-line bg-surface-sunken px-3 type-small text-ink outline-none focus:border-accent-ring"
                    />
                    <Button
                        variant=ButtonVariant::Primary
                        size=ButtonSize::Sm
                        loading=importing
                        disabled=Signal::derive(move || source_path.get().trim().is_empty())
                        on_click=Callback::new(move |_| handle_import())
                    >
                        "Import"
                    </Button>
                </div>
            </Card>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stub(
        id: &str,
        name: &str,
        engine: EngineKind,
        spd: f64,
        acc: f64,
        mb: u32,
        dl: bool,
    ) -> ModelStatus {
        ModelStatus {
            id: id.into(),
            name: name.into(),
            engine,
            size_mb: mb,
            download_mb: mb,
            accelerator_mb: 0,
            accelerator: Accelerator::None,
            english_only: false,
            languages: Some(vec!["en".into(), "hi".into()]),
            description: "desc".into(),
            speed: spd,
            accuracy: acc,
            min_ram_gb: 2,
            downloaded: dl,
            downloading: false,
        }
    }

    #[test]
    fn filters_and_computes_pareto_points() {
        let models = vec![
            stub(
                "p3",
                "Parakeet v3",
                EngineKind::Parakeet,
                9.7,
                9.2,
                640,
                true,
            ),
            stub(
                "t1",
                "TinyASR Hindi",
                EngineKind::TinyAsr,
                9.9,
                7.5,
                41,
                false,
            ),
            stub(
                "wb",
                "Whisper Base",
                EngineKind::Whisper,
                9.0,
                7.3,
                142,
                false,
            ),
        ];
        assert_eq!(filter_models(&models, EngineFilter::TinyAsr, "").len(), 1);
        assert_eq!(
            filter_models(&models, EngineFilter::Downloaded, "").len(),
            1
        );
        assert_eq!(filter_models(&models, EngineFilter::All, "hi").len(), 3);
        assert_eq!(filter_models(&models, EngineFilter::All, "nvidia").len(), 1);
        assert_eq!(filter_models(&models, EngineFilter::All, "openai").len(), 1);
        assert_eq!(
            filter_models(&models, EngineFilter::All, "telegram").len(),
            1
        );

        let mut many_tiny = models.clone();
        for i in 0..8 {
            many_tiny.push(stub(
                &format!("t_extra_{i}"),
                &format!("TinyASR Lang {i}"),
                EngineKind::TinyAsr,
                9.9,
                7.5,
                40,
                false,
            ));
        }
        let entries = build_stt_benchmark_entries(&many_tiny, CompareGrouping::Models);
        assert_eq!(entries.len(), many_tiny.len());
        assert!(entries.iter().any(|e| e.pareto && e.id == "p3"));
        assert!(entries.iter().any(|e| e.pareto && e.id == "t1"));
        assert!(entries.iter().any(|e| !e.pareto && e.id == "wb"));
        assert_eq!(entries.iter().filter(|e| e.show_label).count(), 2);
        let labs = build_stt_benchmark_entries(&many_tiny, CompareGrouping::Labs);
        assert_eq!(labs.len(), 3);
    }
}
