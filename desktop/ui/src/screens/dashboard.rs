use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    TYPING_WORDS_PER_MINUTE, format_duration, format_minutes_saved, format_number, format_relative,
    start_of_day_ms,
};
use crate::icons::{Icon, IconKind, ProviderLogo};
use crate::store::use_store;
use crate::tauri::{api, copy_to_clipboard, now_ms};
use crate::types::{PermissionKind, Route};
use crate::ui::{
    Button, ButtonSize, ButtonVariant, Callout, Card, EmptyState, Hotkey, IconButton, IconTile,
    Spinner, Tone,
};

const WORDS_PER_PAGE: usize = 500;
const RECENT_COUNT: usize = 10;

fn greeting(hour: u32) -> &'static str {
    if (6..12).contains(&hour) {
        "Good morning"
    } else if (12..17).contains(&hour) {
        "Good afternoon"
    } else if (17..22).contains(&hour) {
        "Good evening"
    } else {
        "Welcome back"
    }
}

fn pages_line(words: usize) -> String {
    if words == 0 {
        return "Your words and time saved will add up here.".into();
    }
    if words < WORDS_PER_PAGE {
        return format!(
            "{} words to go until your first full page.",
            format_number(WORDS_PER_PAGE - words)
        );
    }
    let pages = ((words as f64) / (WORDS_PER_PAGE as f64)).round() as usize;
    format!(
        "That's about {} {} you didn't have to type.",
        format_number(pages),
        if pages == 1 { "page" } else { "pages" }
    )
}

#[component]
pub fn DashboardScreen(on_navigate: Callback<Route>) -> impl IntoView {
    let now = RwSignal::new(now_ms());

    Effect::new(move |_| {
        let handle = send_wrapper::SendWrapper::new(gloo_timers::callback::Interval::new(
            60_000,
            move || now.set(now_ms()),
        ));
        on_cleanup(move || drop(handle));
    });

    view! {
        <div class="@container h-full overflow-y-auto px-10 pt-10 pb-14">
            <div class="mx-auto w-full max-w-[920px]">
                <ReadinessBar on_navigate=on_navigate />
                <div class="grid grid-cols-1 gap-5 @min-[780px]:grid-cols-[minmax(0,1.5fr)_minmax(300px,1fr)]">
                    <OverviewCard now=now />
                    <WeekCard now=now />
                </div>
                <RecentCard now=now on_navigate=on_navigate />
            </div>
        </div>
    }
}

#[component]
fn ReadinessBar(on_navigate: Callback<Route>) -> impl IntoView {
    let store = use_store();
    let needs_accessibility = RwSignal::new(false);

    Effect::new(move |_| {
        let check = move || {
            spawn_local(async move {
                if let Ok(list) = api::get_permissions().await {
                    let missing = list
                        .into_iter()
                        .find(|p| p.kind == PermissionKind::Accessibility)
                        .is_some_and(|p| !p.granted);
                    if needs_accessibility.get_untracked() != missing {
                        needs_accessibility.set(missing);
                    }
                }
            });
        };
        check();
        let handle =
            send_wrapper::SendWrapper::new(gloo_timers::callback::Interval::new(2000, check));
        on_cleanup(move || drop(handle));
    });

    let active_model = move || {
        let s = store.settings.get()?;
        store
            .models
            .get()
            .into_iter()
            .find(|m| m.id == s.selected_model && m.downloaded)
    };

    view! {
        <div class="mb-6 space-y-3">
            {move || match active_model() {
                None => view! {
                    <Callout
                        icon=IconKind::Sparkles
                        tone=Tone::Brand
                        title="Download a model to start dictating"
                        action=Box::new(move || view! {
                            <Button
                                variant=ButtonVariant::Accent
                                size=ButtonSize::Sm
                                icon=IconKind::ArrowRight
                                on_click=Callback::new(move |_| on_navigate.run(Route::Models))
                            >
                                "Choose a model"
                            </Button>
                        }.into_any())
                    >
                        "Models run entirely on this computer. Your voice never leaves it."
                    </Callout>
                }.into_any(),
                Some(model) => {
                    let s = store.settings.get().unwrap();
                    let engine = store.engine_status.get();
                    let verb = if s.recording_mode == crate::types::RecordingMode::Hold {
                        "Hold"
                    } else {
                        "Press"
                    };
                    let is_loading = engine.loading.as_deref() == Some(model.id.as_str());
                    let is_loaded = engine.loaded.as_deref() == Some(model.id.as_str());
                    view! {
                        <div class="flex items-center gap-4 rounded-card border border-line bg-surface px-5 py-3.5">
                            <div class="flex items-center gap-2.5 type-body text-ink-secondary">
                                {verb}
                                <Hotkey value=s.hotkey.clone() />
                                "to dictate anywhere"
                            </div>
                            <div class="flex-1" />
                            <div class="flex items-center gap-2 type-small text-ink-secondary">
                                {if is_loading {
                                    view! {
                                        <Spinner size=12 class="text-accent-ink" />
                                        {format!("Loading {}", model.name)}
                                    }.into_any()
                                } else {
                                    let dot_cls = if is_loaded { "bg-success" } else { "bg-ink-disabled" };
                                    view! {
                                        <span class="relative flex size-2">
                                            <span class=format!("absolute inline-flex size-full rounded-full {dot_cls}") />
                                        </span>
                                        <ProviderLogo engine=model.engine size=14 />
                                        {model.name.clone()}
                                    }.into_any()
                                }}
                            </div>
                            <Button
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Secondary
                                icon=IconKind::Tts
                                on_click=Callback::new(move |_| on_navigate.run(Route::Tts))
                            >
                                "Text to Speech"
                            </Button>
                        </div>
                    }.into_any()
                }
            }}

            <Show when=move || needs_accessibility.get()>
                <Callout
                    icon=IconKind::Shield
                    tone=Tone::Warning
                    title="Enable Accessibility for global Command / Fn hotkeys"
                    action=Box::new(move || view! {
                        <Button
                            variant=ButtonVariant::Primary
                            size=ButtonSize::Sm
                            on_click=Callback::new(move |_| {
                                spawn_local(async move {
                                    let _ = api::request_permission(PermissionKind::Accessibility).await;
                                    gloo_timers::future::TimeoutFuture::new(350).await;
                                    let _ = api::open_permission_settings(PermissionKind::Accessibility).await;
                                });
                            })
                        >
                            "Allow Accessibility"
                        </Button>
                    }.into_any())
                >
                    "macOS requires Accessibility permission for single-key shortcuts and pasting."
                </Callout>
            </Show>

            {move || {
                let mut notices = Vec::new();
                if let Some(st) = store.status.get() {
                    if let Some(err) = st.hotkey_error {
                        notices.push(format!("{err}. Choose another hotkey in Settings."));
                    }
                    notices.extend(st.setup_notes);
                }
                notices
                    .into_iter()
                    .map(|text| {
                        view! {
                            <Callout icon=IconKind::TriangleAlert>{text}</Callout>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
fn OverviewCard(now: RwSignal<f64>) -> impl IntoView {
    let store = use_store();

    let metrics = move || {
        let n = now.get();
        let today = start_of_day_ms(n);
        let stats = store.stats.get();
        let total_words: usize = stats.iter().map(|s| s.word_count).sum();
        let today_count = stats.iter().filter(|s| s.created_at >= today).count();
        let minutes_saved = total_words / TYPING_WORDS_PER_MINUTE;
        let average = if stats.is_empty() {
            0
        } else {
            ((total_words as f64) / (stats.len() as f64)).round() as usize
        };
        let hour = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(n)).get_hours();
        (
            hour,
            total_words,
            today_count,
            stats.len(),
            minutes_saved,
            average,
        )
    };

    view! {
        <Card padding="lg" class="relative flex flex-col overflow-hidden">
            {move || {
                let (hour, total_words, today_count, total_count, minutes_saved, average) = metrics();
                view! {
                    <h2 class="relative type-section">{greeting(hour)}</h2>
                    <div class="relative mt-4 flex flex-wrap items-baseline gap-x-3">
                        <span class="type-display tabular-nums">{format_number(total_words)}</span>
                        <span class="type-body-lg text-ink-secondary">"words transcribed"</span>
                    </div>
                    <p class="relative mt-2 type-small text-ink-muted">{pages_line(total_words)}</p>
                    <div class="relative mt-7 grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-x-6 gap-y-5 border-t border-line-subtle pt-6">
                        <StatItem icon=IconKind::Mic value=format_number(today_count) label="Transcriptions today" />
                        <StatItem icon=IconKind::AudioLines value=format_number(total_count) label="Total transcriptions" />
                        <StatItem icon=IconKind::Clock value=format_minutes_saved(minutes_saved) label="Time saved typing" />
                        <StatItem icon=IconKind::Hash value=format_number(average) label="Average words per note" />
                    </div>
                }
            }}
        </Card>
    }
}

#[component]
fn StatItem(icon: IconKind, value: String, label: &'static str) -> impl IntoView {
    view! {
        <div class="flex items-center gap-3">
            <IconTile icon=icon tone=Tone::Neutral />
            <div class="min-w-0">
                <div class="type-metric">{value}</div>
                <div class="type-caption text-ink-muted">{label}</div>
            </div>
        </div>
    }
}

#[component]
fn WeekCard(now: RwSignal<f64>) -> impl IntoView {
    let store = use_store();
    let short_days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let long_days = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];

    let week_data = move || {
        let stats = store.stats.get();
        let today_start = start_of_day_ms(now.get());
        let mut days = Vec::with_capacity(7);
        for offset in (0..7).rev() {
            let start = today_start - (offset as f64) * 86_400_000.0;
            let end = start + 86_400_000.0;
            let count = stats
                .iter()
                .filter(|s| s.created_at >= start && s.created_at < end)
                .count();
            let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(start));
            let wd = d.get_day() as usize % 7;
            days.push((start, short_days[wd], long_days[wd], count));
        }
        let total: usize = days.iter().map(|d| d.3).sum();
        let max = days.iter().map(|d| d.3).max().unwrap_or(0).max(1);
        let busiest = days
            .iter()
            .max_by_key(|d| d.3)
            .map(|d| d.2)
            .unwrap_or("Today");
        (days, total, max, busiest)
    };

    view! {
        <Card padding="lg" class="flex flex-col">
            {move || {
                let (days, total, max, busiest) = week_data();
                view! {
                    <h2 class="type-section">"This week"</h2>
                    <p class="mt-1 type-small text-ink-secondary">
                        <span class="font-medium text-ink tabular-nums">{total}</span>
                        " transcriptions"
                        {(total > 0).then(|| view! {
                            <span class="text-ink-muted">{format!(" · Most active on {busiest}")}</span>
                        })}
                    </p>
                    <div class="flex min-h-[168px] flex-1 gap-3 pt-6">
                        {days
                            .into_iter()
                            .enumerate()
                            .map(|(i, (_start, label, _long, count))| {
                                let is_today = i == 6;
                                let bar_cls = if count > 0 {
                                    if is_today { "bg-chart" } else { "bg-chart/55" }
                                } else {
                                    "bg-hover"
                                };
                                let pct = (count as f64) / (max as f64);
                                let lbl_cls = if is_today {
                                    "font-medium text-ink"
                                } else {
                                    "text-ink-muted"
                                };
                                view! {
                                    <div class="flex flex-1 flex-col items-center gap-2">
                                        <div class="flex w-full flex-1 flex-col items-center justify-end gap-2">
                                            <span class="h-4 type-caption text-ink-muted tabular-nums">
                                                {if count > 0 { count.to_string() } else { String::new() }}
                                            </span>
                                            <div
                                                class=format!("min-h-1.5 w-full max-w-7 rounded-t-inner transition-[height] duration-500 ease-out-soft {bar_cls}")
                                                style=format!("height: calc((100% - 24px) * {pct:.4})")
                                            />
                                        </div>
                                        <span class=format!("type-caption {lbl_cls}")>{label}</span>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                }
            }}
        </Card>
    }
}

#[component]
fn RecentCard(now: RwSignal<f64>, on_navigate: Callback<Route>) -> impl IntoView {
    let store = use_store();
    let copied_id = RwSignal::new(None::<String>);
    let playing_id = RwSignal::new(None::<String>);
    let audio_el: RwSignal<Option<web_sys::HtmlAudioElement>, LocalStorage> =
        RwSignal::new_local(None);

    let toggle_play = move |id: String| {
        let was_playing = playing_id.get() == Some(id.clone());
        if let Some(el) = audio_el.get_untracked() {
            let _ = el.pause();
        }
        audio_el.set(None);
        playing_id.set(None);
        if was_playing {
            return;
        }
        let target_id = id.clone();
        playing_id.set(Some(id));
        spawn_local(async move {
            let Ok(bytes) = api::read_history_audio(&target_id).await else {
                playing_id.set(None);
                return;
            };
            if playing_id.get_untracked().as_deref() != Some(target_id.as_str()) {
                return;
            }
            let u8_arr = js_sys::Uint8Array::from(bytes.as_slice());
            let parts = js_sys::Array::of1(&u8_arr);
            let bag = web_sys::BlobPropertyBag::new();
            bag.set_type("audio/wav");
            if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag)
                && let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob)
                && let Ok(el) = web_sys::HtmlAudioElement::new_with_src(&url)
            {
                let end_cb = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                    playing_id.set(None);
                    let _ = web_sys::Url::revoke_object_url(&url);
                })
                    as Box<dyn FnMut()>);
                el.set_onended(Some(end_cb.as_ref().unchecked_ref()));
                end_cb.forget();
                let _ = el.play();
                audio_el.set(Some(el));
            }
        });
    };

    view! {
        <Card padding="none" class="mt-5">
            <div class="flex items-center px-6 pt-5 pb-3">
                <h2 class="flex-1 type-section">"Recent transcriptions"</h2>
                <Show when=move || !store.history.get().is_empty()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=Callback::new(move |_| on_navigate.run(Route::History))
                    >
                        "View all"
                        <Icon kind=IconKind::ArrowRight size=14 />
                    </Button>
                </Show>
            </div>

            {move || {
                let items = store.history.get();
                if items.is_empty() {
                    let s = store.settings.get();
                    let verb = if s.as_ref().is_some_and(|st| st.recording_mode == crate::types::RecordingMode::Hold) {
                        "Hold"
                    } else {
                        "Press"
                    };
                    let hk = s.map(|st| st.hotkey).unwrap_or_else(|| "Fn".into());
                    return view! {
                        <EmptyState icon=IconKind::AudioLines title="No transcriptions yet" class="pt-6 pb-12">
                            <span class="inline-flex flex-wrap items-center justify-center gap-1.5">
                                {verb} <Hotkey value=hk /> "in any app and start talking."
                            </span>
                        </EmptyState>
                    }.into_any();
                }

                let n = now.get();
                view! {
                    <ol class="px-3 pb-3">
                        {items
                            .into_iter()
                            .take(RECENT_COUNT)
                            .map(|item| {
                                let id_copy = item.id.clone();
                                let id_play = item.id.clone();
                                let id_chk1 = item.id.clone();
                                let id_chk2 = item.id.clone();
                                let id_chk3 = item.id.clone();
                                let id_chk4 = item.id.clone();
                                let transcript_copy = item.transcript.clone();
                                let has_audio = item.audio_path.is_some();
                                let dur = format_duration(item.duration_secs);
                                let rel = format_relative(item.created_at, n);
                                let wc = item.word_count;
                                let words_str = format!("{wc} {}", if wc == 1 { "word" } else { "words" });
                                view! {
                                    <li class="group relative not-first:before:absolute not-first:before:inset-x-3 not-first:before:top-0 not-first:before:h-px not-first:before:bg-line-subtle hover:before:opacity-0 [&:hover+li]:before:opacity-0">
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                copy_to_clipboard(&transcript_copy);
                                                let cid = id_copy.clone();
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
                                            class="flex w-full cursor-pointer items-start gap-6 rounded-control py-3.5 pr-16 pl-3 text-left transition-colors hover:bg-hover/60 active:bg-hover"
                                        >
                                            <div class="w-[88px] shrink-0 pt-px">
                                                <div class="type-small font-medium text-ink tabular-nums">{rel}</div>
                                                <div class="mt-0.5 grid type-caption">
                                                    <span class=move || format!(
                                                        "col-start-1 row-start-1 text-ink-muted tabular-nums transition-opacity group-hover:opacity-0 {}",
                                                        if copied_id.get().as_deref() == Some(id_chk1.as_str()) { "opacity-0" } else { "" }
                                                    )>
                                                        {words_str}
                                                    </span>
                                                    <span class=move || format!(
                                                        "col-start-1 row-start-1 inline-flex items-center gap-1 font-medium whitespace-nowrap transition-opacity {}",
                                                        if copied_id.get().as_deref() == Some(id_chk2.as_str()) {
                                                            "text-success opacity-100"
                                                        } else {
                                                            "text-accent-ink opacity-0 group-hover:opacity-100"
                                                        }
                                                    )>
                                                        {move || if copied_id.get().as_deref() == Some(id_chk3.as_str()) {
                                                            view! { <Icon kind=IconKind::Check size=12 /> "Copied" }.into_any()
                                                        } else {
                                                            view! { <Icon kind=IconKind::Copy size=12 /> "Click to copy" }.into_any()
                                                        }}
                                                    </span>
                                                </div>
                                            </div>
                                            <p class="line-clamp-2 min-w-0 flex-1 pt-px type-body text-ink">{item.transcript}</p>
                                        </button>

                                        <div class="pointer-events-none absolute inset-y-0 right-3 grid w-10 items-center justify-items-end">
                                            <span class=move || format!(
                                                "col-start-1 row-start-1 type-caption text-ink-muted tabular-nums transition-opacity {} {}",
                                                if has_audio { "group-hover:opacity-0" } else { "" },
                                                if playing_id.get().as_deref() == Some(id_chk4.as_str()) { "opacity-0" } else { "" }
                                            )>
                                                {dur}
                                            </span>
                                            {has_audio.then(|| {
                                                let pid_play = id_play.clone();
                                                let pid_cls = id_play.clone();
                                                let pid_ico = id_play.clone();
                                                view! {
                                                    <IconButton
                                                        icon=if playing_id.get_untracked().as_deref() == Some(pid_ico.as_str()) { IconKind::Pause } else { IconKind::Play }
                                                        label="Play recording"
                                                        size="sm"
                                                        class=format!(
                                                            "pointer-events-auto col-start-1 row-start-1 transition-[opacity,background-color,color] {}",
                                                            if playing_id.get_untracked().as_deref() == Some(pid_cls.as_str()) {
                                                                "bg-hover text-ink"
                                                            } else {
                                                                "opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
                                                            }
                                                        )
                                                        on_click=Callback::new(move |_| toggle_play(pid_play.clone()))
                                                    />
                                                }
                                            })}
                                        </div>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                }.into_any()
            }}
        </Card>
    }
}
