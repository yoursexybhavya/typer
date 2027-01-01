use leptos::prelude::*;
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    format_clock, format_day, format_duration, format_number, format_time, start_of_day_ms,
};
use crate::icons::{Icon, IconKind};
use crate::store::use_store;
use crate::tauri::{api, copy_to_clipboard, now_ms};
use crate::types::HistoryItem;
use crate::ui::{
    Button, ButtonSize, ButtonVariant, Card, ConfirmDialog, EmptyState, Hotkey, IconButton, Page,
    PageHeader, Spinner, Tone,
};

fn group_history(items: &[HistoryItem], query: &str) -> Vec<(i64, Vec<HistoryItem>)> {
    let q = query.trim().to_lowercase();
    let mut map: BTreeMap<i64, Vec<HistoryItem>> = BTreeMap::new();
    for item in items {
        if !q.is_empty() && !item.transcript.to_lowercase().contains(&q) {
            continue;
        }
        let day = start_of_day_ms(item.created_at) as i64;
        map.entry(day).or_default().push(item.clone());
    }
    let mut out: Vec<_> = map.into_iter().collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.0));
    out
}

#[component]
pub fn HistoryScreen() -> impl IntoView {
    let store = use_store();
    let query = RwSignal::new(String::new());
    let expanded = RwSignal::new(None::<String>);
    let deleting = RwSignal::new(None::<HistoryItem>);
    let clearing = RwSignal::new(false);
    let now = now_ms();

    let reveal_label = move || match store.status.get().as_ref().map(|s| s.os.as_str()) {
        Some("macos") => "Show in Finder",
        Some("windows") => "Show in Explorer",
        _ => "Show in folder",
    };

    view! {
        <Page>
            <PageHeader
                title="History"
                description=Signal::derive(move || {
                    let len = store.history.get().len();
                    if len > 0 { format!("{} transcriptions", format_number(len)) } else { String::new() }
                })
                actions=Box::new(move || view! {
                    <Show when=move || !store.history.get().is_empty()>
                        <Button
                            variant=ButtonVariant::Ghost
                            icon=IconKind::Trash
                            on_click=Callback::new(move |_| clearing.set(true))
                        >
                            "Clear all"
                        </Button>
                    </Show>
                }.into_any())
            />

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
                        <Card>
                            <EmptyState icon=IconKind::History title="No transcriptions yet">
                                <span class="inline-flex flex-wrap items-center justify-center gap-1.5">
                                    {verb} <Hotkey value=hk /> "in any app and start talking."
                                </span>
                            </EmptyState>
                        </Card>
                    }.into_any();
                }

                let groups = group_history(&items, &query.get());
                let q_trim = query.get().trim().to_string();
                view! {
                    <div>
                        <div class="relative mb-6">
                            <span class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-ink-muted">
                                <Icon kind=IconKind::Search size=15 />
                            </span>
                            <input
                                type="text"
                                prop:value=move || query.get()
                                on:input=move |ev| query.set(event_target_value(&ev))
                                placeholder="Search transcripts"
                                class="h-9 w-full rounded-control border border-line bg-surface pr-3 pl-9 type-body text-ink outline-none transition-colors placeholder:text-ink-muted focus:border-accent-ring"
                            />
                        </div>

                        {if groups.is_empty() {
                            view! {
                                <p class="py-10 text-center type-body text-ink-muted">
                                    {format!("No transcripts match “{q_trim}”.")}
                                </p>
                            }.into_any()
                        } else {
                            view! {
                                <div class="flex flex-col gap-7">
                                    {groups
                                        .into_iter()
                                        .map(|(day, day_items)| {
                                            view! {
                                                <section>
                                                    <h2 class="mb-2.5 px-1 type-overline text-ink-muted">{format_day(day as f64, now)}</h2>
                                                    <div class="flex flex-col gap-2">
                                                        {day_items
                                                            .into_iter()
                                                            .map(|item| {
                                                                view! {
                                                                    <HistoryCard
                                                                        item=item
                                                                        expanded=expanded
                                                                        deleting=deleting
                                                                        reveal_label=reveal_label()
                                                                    />
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                </section>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                }.into_any()
            }}

            <ConfirmDialog
                open=clearing
                on_close=Callback::new(move |_| clearing.set(false))
                on_confirm=Callback::new(move |_| {
                    spawn_local(async move {
                        if let Err(e) = api::clear_history().await {
                            store.show_toast(e, true);
                        } else {
                            store.refresh_history();
                        }
                    });
                })
                title="Clear all history?"
                description="This removes your saved transcripts and recordings. Your statistics are kept."
                confirm_label="Clear all"
            />
            <ConfirmDialog
                open=Signal::derive(move || deleting.get().is_some())
                on_close=Callback::new(move |_| deleting.set(None))
                on_confirm=Callback::new(move |_| {
                    if let Some(item) = deleting.get_untracked() {
                        spawn_local(async move {
                            if let Err(e) = api::delete_history_item(&item.id).await {
                                store.show_toast(e, true);
                            } else {
                                store.refresh_history();
                            }
                        });
                    }
                })
                title="Delete transcript?"
                description=Signal::derive(move || {
                    if deleting.get().is_some_and(|d| d.audio_path.is_some()) {
                        "This removes the transcript and its recording.".to_string()
                    } else {
                        "This removes the transcript from your history.".to_string()
                    }
                })
                confirm_label="Delete"
            />
        </Page>
    }
}

#[component]
fn HistoryCard(
    item: HistoryItem,
    expanded: RwSignal<Option<String>>,
    deleting: RwSignal<Option<HistoryItem>>,
    reveal_label: &'static str,
) -> impl IntoView {
    let store = use_store();
    let copied = RwSignal::new(false);
    let id = item.id.clone();
    let id_toggle = item.id.clone();
    let id_show = item.id.clone();
    let id_reveal = item.id.clone();
    let id_audio = item.id.clone();
    let is_exp = Signal::derive(move || expanded.get().as_deref() == Some(id.as_str()));
    let is_exp_show = move || expanded.get().as_deref() == Some(id_show.as_str());
    let transcript_preview = item.transcript.clone();
    let transcript_full = StoredValue::new(item.transcript.clone());
    let transcript_copy = StoredValue::new(item.transcript.clone());
    let has_audio = item.audio_path.is_some();
    let item_for_del = StoredValue::new(item.clone());
    let model_name = StoredValue::new(item.model.clone());
    let id_reveal_sv = StoredValue::new(id_reveal);
    let id_audio_sv = StoredValue::new(id_audio);

    view! {
        <Card padding="none" interactive=true>
            <button
                type="button"
                on:click=move |_| {
                    expanded.update(|cur| {
                        if cur.as_deref() == Some(id_toggle.as_str()) {
                            *cur = None;
                        } else {
                            *cur = Some(id_toggle.clone());
                        }
                    });
                }
                class="flex w-full items-start gap-4 p-4 text-left"
            >
                <div class="min-w-0 flex-1">
                    <Show when=move || !is_exp.get()>
                        <p class="mb-1.5 line-clamp-2 type-body text-ink">{transcript_preview.clone()}</p>
                    </Show>
                    <div class="flex items-center gap-4 type-caption text-ink-muted">
                        <span class="inline-flex items-center gap-1.5"><Icon kind=IconKind::Clock size=12 />{format_time(item.created_at)}</span>
                        <span class="inline-flex items-center gap-1.5"><Icon kind=IconKind::TypeIcon size=12 />{format!("{} {}", item.word_count, if item.word_count == 1 { "word" } else { "words" })}</span>
                        <span class="inline-flex items-center gap-1.5"><Icon kind=IconKind::Timer size=12 />{format_duration(item.duration_secs)}</span>
                    </div>
                </div>
                <Icon
                    kind=IconKind::ChevronDown
                    size=16
                    class=Signal::derive(move || format!("mt-1 text-ink-muted transition-transform duration-200 {}", if is_exp.get() { "rotate-180" } else { "" }))
                />
            </button>

            <Show when=is_exp_show>
                <div class="border-t border-line-subtle px-4 pt-3.5 pb-4 space-y-3">
                    <p data-selectable="true" class="type-body text-ink whitespace-pre-wrap">{transcript_full.get_value()}</p>
                    {has_audio.then(|| view! { <AudioPlayer item_id=id_audio_sv.get_value() /> })}
                    <div class="flex flex-wrap items-center gap-2 pt-1">
                        <Button
                            size=ButtonSize::Sm
                            icon=if copied.get() { IconKind::Check } else { IconKind::Copy }
                            on_click=Callback::new(move |_| {
                                copy_to_clipboard(&transcript_copy.get_value());
                                copied.set(true);
                                spawn_local(async move {
                                    gloo_timers::future::TimeoutFuture::new(1500).await;
                                    copied.set(false);
                                });
                            })
                        >
                            {move || if copied.get() { "Copied" } else { "Copy" }}
                        </Button>
                        {has_audio.then(|| {
                            view! {
                                <Button
                                    size=ButtonSize::Sm
                                    variant=ButtonVariant::Ghost
                                    icon=IconKind::FolderOpen
                                    on_click=Callback::new(move |_| {
                                        let id_req = id_reveal_sv.get_value();
                                        spawn_local(async move {
                                            if let Err(e) = api::reveal_history_audio(&id_req).await {
                                                store.show_toast(e, true);
                                            }
                                        });
                                    })
                                >
                                    {reveal_label}
                                </Button>
                            }
                        })}
                        <span class="inline-flex items-center gap-1.5 ml-2 type-caption text-ink-muted">
                            <Icon kind=IconKind::Cpu size=12 />
                            {model_name.get_value()}
                        </span>
                        <div class="flex-1" />
                        <IconButton
                            icon=IconKind::Trash
                            label="Delete transcript"
                            tone=Tone::Danger
                            size="sm"
                            on_click=Callback::new(move |_| deleting.set(Some(item_for_del.get_value())))
                        />
                    </div>
                </div>
            </Show>
        </Card>
    }
}

#[component]
fn AudioPlayer(item_id: String) -> impl IntoView {
    let playing = RwSignal::new(false);
    let ready = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let current_time = RwSignal::new(0.0_f64);
    let duration = RwSignal::new(0.0_f64);
    let audio_el: RwSignal<Option<web_sys::HtmlAudioElement>, LocalStorage> =
        RwSignal::new_local(None);

    Effect::new(move |_| {
        let id = item_id.clone();
        spawn_local(async move {
            match api::read_history_audio(&id).await {
                Err(e) => error.set(Some(e)),
                Ok(bytes) => {
                    let u8_arr = js_sys::Uint8Array::from(bytes.as_slice());
                    let parts = js_sys::Array::of1(&u8_arr);
                    let bag = web_sys::BlobPropertyBag::new();
                    bag.set_type("audio/wav");
                    if let Ok(blob) =
                        web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag)
                        && let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob)
                        && let Ok(el) = web_sys::HtmlAudioElement::new_with_src(&url)
                    {
                        let el_time = el.clone();
                        let on_time = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                            current_time.set(el_time.current_time());
                        })
                            as Box<dyn FnMut()>);
                        el.set_ontimeupdate(Some(on_time.as_ref().unchecked_ref()));
                        on_time.forget();

                        let el_meta = el.clone();
                        let on_meta = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                            duration.set(el_meta.duration());
                            ready.set(true);
                        })
                            as Box<dyn FnMut()>);
                        el.set_onloadedmetadata(Some(on_meta.as_ref().unchecked_ref()));
                        on_meta.forget();

                        let on_play = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                            playing.set(true);
                        })
                            as Box<dyn FnMut()>);
                        el.set_onplay(Some(on_play.as_ref().unchecked_ref()));
                        on_play.forget();

                        let on_pause = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                            playing.set(false);
                        })
                            as Box<dyn FnMut()>);
                        el.set_onpause(Some(on_pause.as_ref().unchecked_ref()));
                        on_pause.forget();

                        let el_end = el.clone();
                        let on_end = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                            playing.set(false);
                            el_end.set_current_time(0.0);
                            current_time.set(0.0);
                        })
                            as Box<dyn FnMut()>);
                        el.set_onended(Some(on_end.as_ref().unchecked_ref()));
                        on_end.forget();

                        audio_el.set(Some(el));
                        ready.set(true);
                    }
                }
            }
        });
    });

    on_cleanup(move || {
        if let Some(el) = audio_el.get_untracked() {
            let _ = el.pause();
        }
    });

    view! {
        {move || match error.get() {
            Some(_) => view! {
                <p class="type-small text-ink-muted">"The recording for this transcript is missing."</p>
            }.into_any(),
            None => {
                let pct = move || {
                    let d = duration.get();
                    if d > 0.0 { (current_time.get() / d).clamp(0.0, 1.0) * 100.0 } else { 0.0 }
                };
                view! {
                    <div class="flex items-center gap-4 rounded-card border border-line-subtle bg-surface-sunken px-3 py-2.5">
                        <button
                            type="button"
                            aria-label=move || if playing.get() { "Pause" } else { "Play" }
                            disabled=move || !ready.get()
                            on:click=move |_| {
                                if let Some(el) = audio_el.get_untracked() {
                                    if el.paused() {
                                        let _ = el.play();
                                    } else {
                                        let _ = el.pause();
                                    }
                                }
                            }
                            class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary text-on-primary transition-transform active:scale-95 disabled:opacity-50"
                        >
                            {move || if !ready.get() {
                                view! { <Spinner size=14 /> }.into_any()
                            } else if playing.get() {
                                view! { <Icon kind=IconKind::Pause size=15 /> }.into_any()
                            } else {
                                view! { <Icon kind=IconKind::Play size=15 /> }.into_any()
                            }}
                        </button>
                        <div class="h-2 flex-1 overflow-hidden rounded-full bg-hover">
                            <div class="h-full rounded-full bg-accent transition-[width] duration-75" style=move || format!("width:{}%", pct()) />
                        </div>
                        <span class="w-[76px] shrink-0 text-right type-caption text-ink-muted tabular-nums">
                            {move || format!("{} / {}", format_clock(current_time.get()), format_clock(duration.get()))}
                        </span>
                    </div>
                }.into_any()
            }
        }}
    }
}
