use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::icons::{Icon, IconKind, LogoMark};
use crate::screens::{
    dashboard::DashboardScreen, dictionary::DictionaryScreen, history::HistoryScreen,
    models::ModelsScreen, onboarding::OnboardingScreen, settings::SettingsScreen,
    statistics::StatisticsScreen, tts::TtsScreen,
};
use crate::store::{provide_store, use_store};
use crate::tauri::{api, listen, open_url};
use crate::types::{Route, UpdateInfo};
use crate::ui::{Button, ButtonVariant, Card, IconTile, Spinner, ToastHost, Tone};

#[component]
pub fn App() -> impl IntoView {
    let store = provide_store();
    let route = RwSignal::new(Route::Dashboard);
    let update_info = RwSignal::new(None::<UpdateInfo>);

    listen::<String>("navigate", move |target| {
        if let Some(r) = Route::from_str(&target) {
            route.set(r);
        }
    });

    // First launch without a model: jump to Speech Models once
    Effect::new(move |_| {
        let Some(s) = store.settings.get() else {
            return;
        };
        let models = store.models.get();
        if !s.has_shown_model_prompt && !models.is_empty() && !models.iter().any(|m| m.downloaded) {
            route.set(Route::Models);
            store.save_settings_with(|st| st.has_shown_model_prompt = true);
        }
    });

    // Daily update check when onboarding is complete
    Effect::new(move |_| {
        let Some(s) = store.settings.get() else {
            return;
        };
        if s.auto_update && s.has_completed_onboarding {
            spawn_local(async move {
                if let Ok(info) = api::check_for_update().await
                    && info.available
                {
                    update_info.set(Some(info));
                }
            });
        }
    });

    view! {
        <Show
            when=move || store.settings.get().is_some() && store.status.get().is_some()
            fallback=move || view! { <StartupScreen /> }
        >
            <Show
                when=move || store.settings.get().is_some_and(|s| s.has_completed_onboarding)
                fallback=move || view! { <OnboardingScreen /> }
            >
                <div class="flex h-full">
                    <UpdateDialog info=update_info />
                    <Sidebar route=route />
                    <main class="h-full min-w-0 flex-1 animate-fade-in bg-app">
                        {move || match route.get() {
                            Route::Dashboard => view! { <DashboardScreen on_navigate=Callback::new(move |r| route.set(r)) /> }.into_any(),
                            Route::History => view! { <HistoryScreen /> }.into_any(),
                            Route::Dictionary => view! { <DictionaryScreen /> }.into_any(),
                            Route::Statistics => view! { <StatisticsScreen /> }.into_any(),
                            Route::Models => view! { <ModelsScreen on_navigate=Callback::new(move |r| route.set(r)) /> }.into_any(),
                            Route::Tts => view! { <TtsScreen on_navigate=Callback::new(move |r| route.set(r)) /> }.into_any(),
                            Route::Settings => view! { <SettingsScreen /> }.into_any(),
                        }}
                    </main>
                    <ToastHost />
                </div>
            </Show>
        </Show>
    }
}

#[component]
fn Sidebar(route: RwSignal<Route>) -> impl IntoView {
    let store = use_store();
    let mac_chrome = move || store.status.get().is_some_and(|s| s.os == "macos");

    view! {
        <nav class="flex h-full w-[232px] shrink-0 flex-col bg-sidebar text-white">
            <div
                data-tauri-drag-region=""
                class=move || format!("shrink-0 {}", if mac_chrome() { "h-11" } else { "h-4" })
            />

            <div data-tauri-drag-region="" class="flex items-center gap-2.5 px-5 pt-1 pb-7">
                <LogoMark class="pointer-events-none size-8 rounded-control ring-1 ring-white/15" />
                <span class="pointer-events-none type-section">"Typer"</span>
            </div>

            <div class="flex flex-col gap-0.5 px-3">
                {Route::all()
                    .iter()
                    .copied()
                    .map(|r| {
                        let icon = match r {
                            Route::Dashboard => IconKind::Dashboard,
                            Route::History => IconKind::History,
                            Route::Dictionary => IconKind::Dictionary,
                            Route::Statistics => IconKind::Statistics,
                            Route::Models => IconKind::Models,
                            Route::Tts => IconKind::Tts,
                            Route::Settings => IconKind::Settings,
                        };
                        view! {
                            <button
                                type="button"
                                aria-current=move || if route.get() == r { Some("page") } else { None }
                                on:click=move |_| route.set(r)
                                class=move || format!(
                                    "group flex h-9 items-center gap-3 rounded-control px-3 text-left type-label transition-colors duration-150 {}",
                                    if route.get() == r {
                                        "bg-white/10 font-medium text-white"
                                    } else {
                                        "text-white/60 hover:bg-white/5 hover:text-white"
                                    }
                                )
                            >
                                <Icon
                                    kind=icon
                                    size=17
                                    class=Signal::derive(move || format!(
                                        "transition-colors {}",
                                        if route.get() == r {
                                            "text-accent"
                                        } else {
                                            "text-white/45 group-hover:text-white/80"
                                        }
                                    ))
                                />
                                {r.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flex-1" />

            <div
                aria-label="Typer Studio"
                class="mx-5 mb-6 flex justify-between border-t border-white/10 pt-5 type-section text-white/25"
            >
                {"TYPER STUDIO"
                    .chars()
                    .map(|ch| {
                        let cls = if ch == ' ' { "w-2" } else { "" };
                        view! { <span aria-hidden="true" class=cls>{ch.to_string()}</span> }
                    })
                    .collect_view()}
            </div>
        </nav>
    }
}

#[component]
fn StartupScreen() -> impl IntoView {
    let store = use_store();
    view! {
        {move || match store.startup_error.get() {
            None => view! {
                <div class="flex h-full items-center justify-center bg-app">
                    <Spinner size=22 class="text-ink-muted" />
                </div>
            }.into_any(),
            Some(err) => view! {
                <div class="flex h-full items-center justify-center bg-app p-10">
                    <Card padding="lg" class="flex max-w-[460px] flex-col items-center text-center">
                        <IconTile icon=IconKind::TriangleAlert tone=Tone::Danger />
                        <h1 class="mt-4 type-section">"Typer couldn't start"</h1>
                        <p class="mt-1.5 type-body text-ink-secondary">
                            "Something went wrong while the app was starting up. Trying again usually fixes it."
                        </p>
                        <p class="mt-4 w-full rounded-control bg-surface-sunken px-3 py-2 type-small break-words text-ink-muted">
                            {err}
                        </p>
                        <Button
                            variant=ButtonVariant::Accent
                            icon=IconKind::RotateCw
                            class="mt-6"
                            on_click=Callback::new(move |_| store.start())
                        >
                            "Try again"
                        </Button>
                    </Card>
                </div>
            }.into_any(),
        }}
    }
}

#[component]
fn UpdateDialog(info: RwSignal<Option<UpdateInfo>>) -> impl IntoView {
    view! {
        <Show when=move || info.get().is_some()>
            {move || info.get().map(|u| {
                let url = u.url.clone();
                let notes: Vec<String> = u
                    .notes
                    .lines()
                    .map(|l| l.trim().trim_start_matches(['-', '*', '•']).trim().to_string())
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .collect();
                let notes_val = StoredValue::new(notes);
                view! {
                    <div
                        class="fixed inset-0 z-50 grid place-items-center bg-black/45 p-6 animate-fade-in"
                        on:click=move |_| info.set(None)
                    >
                        <div
                            class="w-full max-w-[520px] rounded-panel border border-line bg-surface p-6 shadow-elevated animate-pop-in"
                            on:click=move |e| e.stop_propagation()
                        >
                            <h2 class="type-section">"A new version of Typer is available"</h2>
                            <p class="mt-1 type-small text-ink-secondary">
                                {format!("Typer {} is out. You have {}.", u.latest_version, u.current_version)}
                            </p>
                            <Show when=move || !notes_val.get_value().is_empty()>
                                <div class="mt-4 rounded-card border border-line-subtle bg-surface-sunken p-4">
                                    <p class="mb-2 type-overline text-ink-muted">"What's new"</p>
                                    <ul class="max-h-56 space-y-1.5 overflow-y-auto">
                                        {move || notes_val.get_value().into_iter().map(|n| view! {
                                            <li class="type-small text-ink-secondary">{format!("• {n}")}</li>
                                        }).collect_view()}
                                    </ul>
                                </div>
                            </Show>
                            <div class="mt-6 flex justify-end gap-2">
                                <Button on_click=Callback::new(move |_| info.set(None))>"Remind me later"</Button>
                                <Button
                                    variant=ButtonVariant::Primary
                                    icon=IconKind::Download
                                    on_click=Callback::new(move |_| {
                                        let link = url.clone();
                                        spawn_local(async move {
                                            let _ = open_url(&link).await;
                                        });
                                        info.set(None);
                                    })
                                >
                                    "Get the update"
                                </Button>
                            </div>
                        </div>
                    </div>
                }
            })}
        </Show>
    }
}
