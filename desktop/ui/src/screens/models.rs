use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    HardwareFit, RamTier, accuracy_tier, assess_hardware_fit, engine_label, format_languages,
    format_model_size, provider_name, speed_tier,
};
use crate::icons::{Icon, IconKind, ProviderBadge, ProviderLogo};
#[cfg(test)]
use crate::screens::chart::{CompareGrouping, build_stt_benchmark_entries};
use crate::screens::chart::{CompareModality, ComparisonCard};
use crate::screens::tts::TtsModelsSection;
use crate::store::use_store;
use crate::tauri::api;
use crate::types::{Accelerator, EngineKind, ModelStatus, Route};
use crate::ui::{
    AccentBadge, Badge, Button, ButtonSize, ButtonVariant, Card, ConfirmDialog, IconButton, Page,
    PageHeader, ProgressBar, Spinner, Tone,
};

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
