use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    accuracy_tier, describe_import, format_languages, format_model_size, speed_tier,
};
use crate::icons::{Icon, IconKind, LogoMark, ProviderBadge, ProviderLogo};
use crate::screens::models::LocalModelImport;
use crate::screens::settings::{HotkeyPicker, PermissionList};
use crate::store::use_store;
use crate::tauri::api;
use crate::types::{ImportSummary, ModelStatus};
use crate::ui::{
    AccentBadge, Badge, Button, ButtonSize, ButtonVariant, Card, IconButton, IconTile, ProgressBar,
    Tone,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Permissions,
    Model,
    Ready,
}

fn sort_onboarding_models(
    models: &[ModelStatus],
    recommended_id: Option<&str>,
) -> Vec<ModelStatus> {
    let mut out = models.to_vec();
    out.sort_by_key(|m| {
        if m.downloaded {
            0
        } else if Some(m.id.as_str()) == recommended_id {
            1
        } else {
            2
        }
    });
    out
}

#[component]
pub fn OnboardingScreen() -> impl IntoView {
    let store = use_store();
    let step_idx = RwSignal::new(0_usize);
    let imported = RwSignal::new(None::<ImportSummary>);

    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(st) = api::get_legacy_status().await {
                imported.set(st.imported);
            }
        });
    });

    let steps = move || {
        let is_mac = store.status.get().is_some_and(|s| s.os == "macos");
        if is_mac {
            vec![Step::Welcome, Step::Permissions, Step::Model, Step::Ready]
        } else {
            vec![Step::Welcome, Step::Model, Step::Ready]
        }
    };

    let current_step = move || {
        let list = steps();
        let idx = step_idx.get().min(list.len().saturating_sub(1));
        list[idx]
    };

    let can_continue =
        move || current_step() != Step::Model || store.models.get().iter().any(|m| m.downloaded);

    let finish = move |_| {
        store.save_settings_with(|s| {
            s.has_completed_onboarding = true;
            s.has_shown_model_prompt = true;
        });
    };

    view! {
        <div class="relative flex h-full flex-col bg-app">
            <div class="pointer-events-none absolute inset-x-0 top-0 h-[70%] bg-glow" />

            <header data-tauri-drag-region="" class="relative flex h-14 shrink-0 items-center justify-center">
                <div class="pointer-events-none flex items-center gap-2">
                    <LogoMark class="size-6 rounded-inner" />
                    <span class="type-label">"Typer"</span>
                </div>
            </header>

            <div class="relative flex flex-1 animate-fade-in flex-col items-center overflow-y-auto px-10">
                <div class="my-auto w-full max-w-[600px] py-8">
                    {move || match current_step() {
                        Step::Welcome => view! { <Welcome imported=imported.get() /> }.into_any(),
                        Step::Permissions => view! { <Permissions /> }.into_any(),
                        Step::Model => view! { <ModelStep /> }.into_any(),
                        Step::Ready => view! { <Ready /> }.into_any(),
                    }}
                </div>
            </div>

            <footer class="relative flex shrink-0 items-center px-8 pt-4 pb-7">
                <div class="flex-1">
                    <Show when=move || { step_idx.get() > 0 }>
                        <Button
                            variant=ButtonVariant::Ghost
                            icon=IconKind::ArrowLeft
                            on_click=Callback::new(move |_| step_idx.update(|i| *i = i.saturating_sub(1)))
                        >
                            "Back"
                        </Button>
                    </Show>
                </div>
                <div class="flex gap-1.5">
                    {move || steps().into_iter().enumerate().map(|(i, _)| {
                        let cls = if i == step_idx.get() { "w-6 bg-primary" } else { "w-1.5 bg-line-strong" };
                        view! { <span class=format!("h-1.5 rounded-full transition-all duration-300 {cls}") /> }
                    }).collect_view()}
                </div>
                <div class="flex flex-1 justify-end">
                    {move || if current_step() == Step::Ready {
                        view! {
                            <Button variant=ButtonVariant::Accent size=ButtonSize::Lg on_click=Callback::new(finish)>
                                "Start dictating"
                                <Icon kind=IconKind::ArrowRight size=16 />
                            </Button>
                        }.into_any()
                    } else {
                        let lbl = if can_continue() {
                            if current_step() == Step::Welcome { "Get started" } else { "Continue" }
                        } else {
                            "Set up later"
                        };
                        view! {
                            <Button
                                variant=ButtonVariant::Accent
                                size=ButtonSize::Lg
                                on_click=Callback::new(move |_| {
                                    let max = steps().len().saturating_sub(1);
                                    step_idx.update(|i| *i = (*i + 1).min(max));
                                })
                            >
                                {lbl}
                                <Icon kind=IconKind::ArrowRight size=16 />
                            </Button>
                        }.into_any()
                    }}
                </div>
            </footer>
        </div>
    }
}

#[component]
fn Welcome(imported: Option<ImportSummary>) -> impl IntoView {
    let bars = [
        0.35, 0.6, 0.9, 0.55, 1.0, 0.7, 0.4, 0.85, 0.5, 0.95, 0.65, 0.3, 0.75, 0.55, 0.9, 0.45,
    ];
    let features = [
        (
            IconKind::Lock,
            "Private",
            "Your voice never leaves this computer.",
        ),
        (
            IconKind::Zap,
            "Fast",
            "Speech becomes text in about a second.",
        ),
        (
            IconKind::Feather,
            "Lightweight",
            "Tiny footprint, easy on your battery.",
        ),
    ];

    view! {
        <div class="flex flex-col items-center">
            <div aria-hidden="true" class="mb-10 flex h-12 items-center gap-3 rounded-full bg-pill px-4 shadow-elevated ring-1 ring-white/10">
                <span class="relative flex size-2.5">
                    <span class="absolute inset-0 animate-ping rounded-full bg-recording/40" />
                    <span class="relative size-2.5 rounded-full bg-recording" />
                </span>
                <div class="flex h-6 items-center gap-[3px]">
                    {bars.into_iter().enumerate().map(|(i, h)| {
                        view! {
                            <span
                                class="w-[3px] origin-center animate-wave rounded-full bg-white/90"
                                style=format!("height:{}%; animation-delay:{:.2}s", h * 100.0, (i % 7) as f64 * -0.13)
                            />
                        }
                    }).collect_view()}
                </div>
                <span class="type-caption font-medium text-white/60 tabular-nums">"0:03"</span>
            </div>

            <div class="text-center">
                <h1 class="type-display">
                    {if imported.is_some() { "Welcome back!" } else { "Welcome to Typer!" }}
                </h1>
                <p class="mx-auto mt-3 max-w-[460px] type-body-lg text-ink-secondary">
                    {if let Some(imp) = imported {
                        format!(
                            "We brought over {} from SpeakType 1. A few quick steps and you're dictating again.",
                            describe_import(imp.transcripts, imp.dictionary, imp.settings)
                        )
                    } else {
                        "Hold a key, speak naturally, and your words appear in whatever app you're using.".into()
                    }}
                </p>
            </div>

            <div class="mt-12 grid w-full grid-cols-3 gap-3">
                {features.into_iter().map(|(ico, title, desc)| {
                    view! {
                        <Card interactive=true padding="lg" class="flex flex-col items-center text-center">
                            <IconTile icon=ico tone=Tone::Brand />
                            <h3 class="mt-4 type-section">{title}</h3>
                            <p class="mt-1.5 type-body text-ink-secondary">{desc}</p>
                        </Card>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn Permissions() -> impl IntoView {
    view! {
        <div>
            <div class="text-center">
                <h1 class="type-display">"Allow access"</h1>
                <p class="mx-auto mt-3 max-w-[460px] type-body-lg text-ink-secondary">
                    "Typer only listens while you dictate, and types the result where your cursor is."
                </p>
            </div>
            <div class="mt-10">
                <PermissionList />
            </div>
        </div>
    }
}

#[component]
fn ModelStep() -> impl IntoView {
    let store = use_store();
    let focused_id = RwSignal::new(String::new());

    view! {
        <div>
            <div class="text-center">
                <h1 class="type-display">"Get a speech model"</h1>
                <p class="mx-auto mt-3 max-w-[460px] type-body-lg text-ink-secondary">
                    "Transcription happens on your computer. Pick any model below to get started; you can switch any time."
                </p>
            </div>

            <Card padding="none" class="mt-8 max-h-[320px] overflow-y-auto">
                <div role="radiogroup" aria-label="Speech model" class="divide-y divide-line-subtle">
                    {move || {
                        let models = store.models.get();
                        let rec_id = store.device_report.get().map(|r| r.recommendation.model_id);
                        let sorted = sort_onboarding_models(&models, rec_id.as_deref());
                        let any_dl = models.iter().any(|m| m.downloaded);
                        let selected = if any_dl {
                            store.settings.get().map(|s| s.selected_model).unwrap_or_default()
                        } else if !focused_id.get().is_empty() {
                            focused_id.get()
                        } else {
                            rec_id.clone().unwrap_or_else(|| sorted.first().map(|m| m.id.clone()).unwrap_or_default())
                        };

                        sorted.into_iter().map(|model| {
                            let is_selected = model.id == selected;
                            let is_rec = Some(model.id.as_str()) == rec_id.as_deref();
                            let mid = model.id.clone();
                            let mid_dl = model.id.clone();
                            let mid_cancel = model.id.clone();
                            let is_downloaded = model.downloaded;
                            let is_downloading = model.downloading;
                            let prog = store.progress.get().get(&model.id).cloned();
                            let frac = prog.and_then(|p| if p.total > 0 { Some(p.downloaded as f64 / p.total as f64) } else { None }).unwrap_or(0.0);
                            let err = if !is_downloaded && !is_downloading {
                                store.download_errors.get().get(&model.id).cloned()
                            } else {
                                None
                            };

                            view! {
                                <div
                                    role="radio"
                                    on:click=move |_| {
                                        focused_id.set(mid.clone());
                                        if is_downloaded {
                                            let target = mid.clone();
                                            store.save_settings_with(move |s| s.selected_model = target);
                                        }
                                    }
                                    class=format!(
                                        "cursor-pointer px-4 py-3.5 transition-colors first:rounded-t-card last:rounded-b-card {}",
                                        if is_selected { "bg-accent-soft/40" } else { "hover:bg-hover/50" }
                                    )
                                >
                                    <div class="flex items-center gap-3.5">
                                        <span class=format!(
                                            "grid size-[18px] shrink-0 place-items-center rounded-full transition-colors {}",
                                            if is_downloaded && is_selected {
                                                "bg-primary text-accent"
                                            } else if is_selected {
                                                "border-2 border-accent"
                                            } else {
                                                "border-[1.5px] border-line-strong"
                                            }
                                        )>
                                            {(is_downloaded && is_selected).then(|| view! { <Icon kind=IconKind::Check size=11 /> })}
                                            {(!is_downloaded && is_selected).then(|| view! { <span class="size-2 rounded-full bg-accent" /> })}
                                        </span>

                                        <ProviderLogo engine=model.engine tile=true size=16 />

                                        <div class="min-w-0 flex-1">
                                            <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                                                <span class="type-label">{model.name}</span>
                                                <ProviderBadge engine=model.engine />
                                                {is_rec.then(|| view! { <AccentBadge>"Recommended"</AccentBadge> })}
                                            </div>
                                            <p class="mt-0.5 type-caption text-ink-muted">
                                                {format!(
                                                    "{} · {} · {} · {}",
                                                    format_languages(model.english_only, &model.languages),
                                                    speed_tier(model.speed),
                                                    accuracy_tier(model.accuracy),
                                                    format_model_size(if is_downloaded { model.size_mb } else { model.download_mb })
                                                )}
                                            </p>
                                            {is_downloading.then(|| view! {
                                                <ProgressBar value=frac class="mt-2 h-1" />
                                            })}
                                        </div>

                                        <div class="shrink-0" on:click=move |e| e.stop_propagation()>
                                            {if is_downloaded {
                                                view! { <Badge tone=Tone::Success icon=IconKind::Check>"Ready"</Badge> }.into_any()
                                            } else if is_downloading {
                                                view! {
                                                    <div class="flex items-center gap-2">
                                                        <span class="type-small font-medium text-ink-secondary tabular-nums">
                                                            {format!("{}%", (frac * 100.0).round())}
                                                        </span>
                                                        <IconButton
                                                            icon=IconKind::X
                                                            label="Cancel download"
                                                            size="sm"
                                                            on_click=Callback::new(move |_| {
                                                                let cid = mid_cancel.clone();
                                                                spawn_local(async move {
                                                                    let _ = api::cancel_download(&cid).await;
                                                                });
                                                            })
                                                        />
                                                    </div>
                                                }.into_any()
                                            } else {
                                                let has_err = err.is_some();
                                                view! {
                                                    <Button
                                                        variant=if is_selected || is_rec { ButtonVariant::Accent } else { ButtonVariant::Secondary }
                                                        size=ButtonSize::Sm
                                                        icon=if has_err { IconKind::RotateCw } else { IconKind::ArrowDown }
                                                        on_click=Callback::new(move |_| {
                                                            focused_id.set(mid_dl.clone());
                                                            store.download_model(mid_dl.clone(), None);
                                                        })
                                                    >
                                                        {if has_err { "Try again" } else { "Download" }}
                                                    </Button>
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>

                                    {err.map(|e| view! { <p class="mt-2 pl-8 type-small text-danger">{e}</p> })}
                                </div>
                            }
                        }).collect_view()
                    }}
                </div>
            </Card>

            {move || {
                let models = store.models.get();
                if models.iter().any(|m| m.downloaded) {
                    return ().into_any();
                }
                let any_dl = models.iter().any(|m| m.downloading);
                view! {
                    <p class="mt-4 text-center type-small text-ink-muted">
                        {if any_dl {
                            "You can continue once the download finishes, or set up later."
                        } else {
                            "Download or import a local model, or set one up later from Speech Models."
                        }}
                    </p>
                }.into_any()
            }}

            <LocalModelImport default_expanded=false />
        </div>
    }
}

#[component]
fn Ready() -> impl IntoView {
    let store = use_store();
    let hold = move || {
        store
            .settings
            .get()
            .is_some_and(|s| s.recording_mode == crate::types::RecordingMode::Hold)
    };
    view! {
        <div>
            <div class="text-center">
                <h1 class="type-display">"Pick your hotkey"</h1>
                <p class="mx-auto mt-3 max-w-[460px] type-body-lg text-ink-secondary">
                    {move || format!(
                        "Click into any text field, {} it and speak.",
                        if hold() { "hold" } else { "press" }
                    )}
                </p>
            </div>
            <Card class="mt-10 flex flex-col items-center gap-4 py-8">
                <HotkeyPicker />
                <p class="type-small text-ink-muted">"You can change this later in Settings."</p>
            </Card>
        </div>
    }
}
