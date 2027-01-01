use gloo_timers::{callback::Interval, future::TimeoutFuture};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::spawn_local;

use crate::format::{
    LANGUAGES, accelerator_from_key, describe_import, held_modifiers, modifier_hotkey_label,
};
use crate::icons::{Icon, IconKind};
use crate::store::use_store;
use crate::tauri::{api, open_url};
use crate::types::{
    InputDevice, LegacyStatus, Permission, PermissionKind, PillPosition, RecordingMode, Theme,
    UpdateInfo,
};
use crate::ui::{
    Badge, Button, ButtonSize, ButtonVariant, Card, EmptyState, Hotkey, Page, PageHeader, Section,
    SettingRow, Switch, Tone,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    General,
    Audio,
    Permissions,
}

#[component]
pub fn SettingsScreen() -> impl IntoView {
    let store = use_store();
    let tab = RwSignal::new(Tab::General);
    let is_mac = move || store.status.get().is_some_and(|s| s.os == "macos");

    view! {
        <Page>
            <PageHeader title="Settings" />
            <div class="mb-8 inline-flex w-[360px] rounded-control border border-line bg-surface-sunken p-0.5">
                <button
                    type="button"
                    on:click=move |_| tab.set(Tab::General)
                    class=move || tab_cls(tab.get() == Tab::General)
                >
                    <Icon kind=IconKind::Command size=14 /> "General"
                </button>
                <button
                    type="button"
                    on:click=move |_| tab.set(Tab::Audio)
                    class=move || tab_cls(tab.get() == Tab::Audio)
                >
                    <Icon kind=IconKind::Mic size=14 /> "Audio"
                </button>
                <Show when=is_mac>
                    <button
                        type="button"
                        on:click=move |_| tab.set(Tab::Permissions)
                        class=move || tab_cls(tab.get() == Tab::Permissions)
                    >
                        <Icon kind=IconKind::Shield size=14 /> "Permissions"
                    </button>
                </Show>
            </div>

            {move || match tab.get() {
                Tab::General => view! { <GeneralTab /> }.into_any(),
                Tab::Audio => view! { <AudioTab /> }.into_any(),
                Tab::Permissions => view! { <PermissionsTab /> }.into_any(),
            }}
        </Page>
    }
}

fn tab_cls(active: bool) -> &'static str {
    if active {
        "flex flex-1 items-center justify-center gap-1.5 rounded-inner bg-surface py-1.5 type-small font-medium text-ink shadow-card"
    } else {
        "flex flex-1 items-center justify-center gap-1.5 rounded-inner py-1.5 type-small font-medium text-ink-muted hover:text-ink"
    }
}

#[component]
fn GeneralTab() -> impl IntoView {
    let store = use_store();
    let is_mac = move || store.status.get().is_some_and(|s| s.os == "macos");

    view! {
        <div>
            <Section title="Appearance">
                <SettingRow icon=IconKind::Sun label="Theme" description="Follow your system, or pick a look.">
                    <div class="inline-flex rounded-control border border-line bg-surface-sunken p-0.5">
                        {[(Theme::System, "System", IconKind::Monitor), (Theme::Light, "Light", IconKind::Sun), (Theme::Dark, "Dark", IconKind::Moon)]
                            .into_iter()
                            .map(|(th, lbl, ico)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| store.save_settings_with(move |s| s.theme = th)
                                        class=move || format!(
                                            "inline-flex items-center gap-1.5 rounded-inner px-3 py-1 type-small font-medium transition-colors {}",
                                            if store.settings.get().is_some_and(|s| s.theme == th) {
                                                "bg-surface text-ink shadow-card"
                                            } else {
                                                "text-ink-muted hover:text-ink"
                                            }
                                        )
                                    >
                                        <Icon kind=ico size=13 /> {lbl}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </SettingRow>
            </Section>

            <Section title="Shortcuts">
                <SettingRow
                    icon=IconKind::Keyboard
                    label="Dictation hotkey"
                    description=if is_mac() { "Works in every app. Fn is the easiest to reach." } else { "Works in every app. Click to record a new one." }
                >
                    <HotkeyPicker />
                </SettingRow>
                <SettingRow
                    icon=IconKind::Hand
                    label="Recording mode"
                    description="Hold the hotkey while you talk, or toggle dictation on and off."
                >
                    <div class="inline-flex w-[220px] rounded-control border border-line bg-surface-sunken p-0.5">
                        {[(RecordingMode::Hold, "Hold to talk"), (RecordingMode::Toggle, "Toggle")]
                            .into_iter()
                            .map(|(rm, lbl)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| store.save_settings_with(move |s| s.recording_mode = rm)
                                        class=move || format!(
                                            "flex-1 rounded-inner py-1 type-small font-medium transition-colors {}",
                                            if store.settings.get().is_some_and(|s| s.recording_mode == rm) {
                                                "bg-surface text-ink shadow-card"
                                            } else {
                                                "text-ink-muted hover:text-ink"
                                            }
                                        )
                                    >
                                        {lbl}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </SettingRow>
            </Section>

            <Section title="Behavior">
                <SettingRow
                    icon=IconKind::Command
                    label=if is_mac() { "Show menu bar icon" } else { "Show tray icon" }
                    description="Quick access to dictation and Typer's window."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.show_tray_icon))
                        label="Show tray icon"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.show_tray_icon = v))
                    />
                </SettingRow>
                <SettingRow
                    icon=IconKind::ClipboardCheck
                    label="Restore clipboard after pasting"
                    description="Put back whatever you had copied after Typer pastes."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.restore_clipboard))
                        label="Restore clipboard"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.restore_clipboard = v))
                    />
                </SettingRow>
                <SettingRow
                    icon=IconKind::PanelBottom
                    label="Always show the recorder pill"
                    description="Keep the small floating recorder on screen even when idle."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.always_show_pill))
                        label="Always show pill"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.always_show_pill = v))
                    />
                </SettingRow>
                <SettingRow icon=IconKind::PanelBottom label="Recorder position" description="Where the pill appears on your screen.">
                    <PillPositionPicker />
                </SettingRow>
            </Section>

            <Section
                title="Memory & Performance"
                description="Speech engines run in short-lived workers in on-demand mode; hidden WebKit pages are parked when idle."
            >
                <SettingRow
                    icon=IconKind::Cpu
                    label="On-demand memory mode"
                    description="On: each transcription uses a temporary process and exits when done, releasing model arenas. Off: keep the selected model warm in this process."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_none_or(|s| s.on_demand_memory))
                        label="On-demand memory mode"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.on_demand_memory = v))
                    />
                </SettingRow>
                <SettingRow
                    icon=IconKind::Zap
                    label="Model process status"
                    description="Shows whether weights are resident in the GUI, a worker, or neither."
                >
                    <div class="flex items-center gap-2">
                        {move || {
                            let eng = store.engine_status.get();
                            let on_demand = store.settings.get().is_none_or(|s| s.on_demand_memory);
                            if let Some(worker) = eng.worker {
                                view! {
                                    <Badge tone=Tone::Brand>{format!("Worker: {worker} · exits when done")}</Badge>
                                    <Button
                                        size=ButtonSize::Sm
                                        variant=ButtonVariant::Secondary
                                        on_click=Callback::new(move |_| {
                                            spawn_local(async move {
                                                if api::unload_engine().await.is_ok() {
                                                    store.refresh_engine();
                                                }
                                            });
                                        })
                                    >
                                        "Stop & free"
                                    </Button>
                                }.into_any()
                            } else if let Some(loaded) = eng.loaded {
                                view! {
                                    <Badge tone=Tone::Warning>{format!("Resident in GUI: {loaded}")}</Badge>
                                    <Button
                                        size=ButtonSize::Sm
                                        variant=ButtonVariant::Secondary
                                        on_click=Callback::new(move |_| {
                                            spawn_local(async move {
                                                if api::unload_engine().await.is_ok() {
                                                    store.refresh_engine();
                                                }
                                            });
                                        })
                                    >
                                        "Free RAM"
                                    </Button>
                                }.into_any()
                            } else if let Some(loading) = eng.loading {
                                view! { <Badge tone=Tone::Brand>{format!("Loading: {loading}")}</Badge> }.into_any()
                            } else if on_demand {
                                view! {
                                    <Badge tone=Tone::Success>
                                        {format!("0 MB model RAM · {} hidden views parked", eng.webviews_reclaimed)}
                                    </Badge>
                                }.into_any()
                            } else {
                                view! { <Badge tone=Tone::Neutral>"Model warm · in-process engine"</Badge> }.into_any()
                            }
                        }}
                    </div>
                </SettingRow>
                <SettingRow
                    icon=IconKind::Monitor
                    label="Idle WebViews"
                    description="Hidden main, tray, and recorder pages navigate to about:blank and reload only when needed."
                >
                    <Badge tone=Tone::Success>
                        {move || format!("{} parked", store.engine_status.get().webviews_reclaimed)}
                    </Badge>
                </SettingRow>
            </Section>

            <Section title="Transcript cleanup" description="Light, offline tidying after each dictation.">
                <SettingRow
                    icon=IconKind::Wand
                    label="Remove filler words"
                    description="Takes out “um”, “uh” and similar words without changing meaning."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.auto_edit))
                        label="Remove filler words"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.auto_edit = v))
                    />
                </SettingRow>
                <SettingRow
                    icon=IconKind::Sparkles
                    label="Smart trailing punctuation"
                    description="Drops trailing period on single words, links, or emails so they paste cleanly."
                >
                    <Switch
                        checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.smart_trailing_punctuation))
                        label="Smart trailing punctuation"
                        on_change=Callback::new(move |v| store.save_settings_with(move |s| s.smart_trailing_punctuation = v))
                    />
                </SettingRow>
                <SettingRow
                    icon=IconKind::Dictionary
                    label="Replacements and snippets"
                    description="Word fixes and spoken snippets live in Dictionary."
                />
            </Section>

            <LanguageSection />
            <UpdatesSection />
            <ImportSection />
        </div>
    }
}

#[component]
pub fn HotkeyPicker() -> impl IntoView {
    let store = use_store();
    let is_mac = move || store.status.get().is_some_and(|s| s.os == "macos");
    let custom_mode = move || {
        let mods = store
            .status
            .get()
            .map(|s| s.modifier_hotkeys)
            .unwrap_or_default();
        let hk = store.settings.get().map(|s| s.hotkey).unwrap_or_default();
        mods.is_empty() || !mods.contains(&hk)
    };

    view! {
        {move || {
            let mods = store.status.get().map(|s| s.modifier_hotkeys).unwrap_or_default();
            let hk = store.settings.get().map(|s| s.hotkey).unwrap_or_else(|| "Fn".into());
            if mods.is_empty() {
                return view! { <HotkeyRecorder value=hk /> }.into_any();
            }
            let sel_val = if mods.contains(&hk) { hk.clone() } else { "__custom__".into() };
            view! {
                <div class="flex items-center gap-2">
                    <select
                        prop:value=sel_val
                        on:change=move |ev| {
                            let val = event_target_value(&ev);
                            if val == "__custom__" {
                                if !custom_mode() {
                                    store.save_settings_with(|s| s.hotkey = "Ctrl+Shift+Space".into());
                                }
                            } else {
                                store.save_settings_with(move |s| s.hotkey = val);
                            }
                        }
                        class="h-9 w-[200px] rounded-control border border-line bg-surface px-2.5 type-small text-ink outline-none focus:border-accent-ring"
                    >
                        {mods.into_iter().map(|key| {
                            let lbl = match modifier_hotkey_label(&key, is_mac()) {
                                Some("fn") => "fn (Globe) key".to_string(),
                                Some("⌘") => "⌘ Command (any)".to_string(),
                                Some(other) => format!("{other} key"),
                                None => key.clone(),
                            };
                            view! { <option value=key>{lbl}</option> }
                        }).collect_view()}
                        <option value="__custom__">"Custom shortcut…"</option>
                    </select>
                    {custom_mode().then(|| view! { <HotkeyRecorder value=hk /> })}
                </div>
            }.into_any()
        }}
    }
}

#[component]
fn HotkeyRecorder(value: String) -> impl IntoView {
    let store = use_store();
    let recording = RwSignal::new(false);
    let preview = RwSignal::new(String::new());

    Effect::new(move |_| {
        if !recording.get() {
            return;
        }
        let Some(win) = web_sys::window() else { return };
        let on_down = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            ev.prevent_default();
            ev.stop_propagation();
            let code = ev.code();
            if code == "Escape" {
                recording.set(false);
                return;
            }
            match accelerator_from_key(
                &code,
                ev.ctrl_key(),
                ev.alt_key(),
                ev.shift_key(),
                ev.meta_key(),
            ) {
                None => preview.set(held_modifiers(
                    ev.ctrl_key(),
                    ev.alt_key(),
                    ev.shift_key(),
                    ev.meta_key(),
                )),
                Some(acc) => {
                    recording.set(false);
                    store.save_settings_with(move |s| s.hotkey = acc);
                }
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

        let _ = win.add_event_listener_with_callback_and_bool(
            "keydown",
            on_down.as_ref().unchecked_ref(),
            true,
        );
        let win_cleanup = send_wrapper::SendWrapper::new(win.clone());
        let down_cleanup = send_wrapper::SendWrapper::new(on_down);
        on_cleanup(move || {
            let _ = win_cleanup.remove_event_listener_with_callback_and_bool(
                "keydown",
                down_cleanup.as_ref().unchecked_ref(),
                true,
            );
            drop(down_cleanup);
        });
    });

    view! {
        <button
            type="button"
            on:click=move |_| {
                preview.set(String::new());
                recording.update(|r| *r = !*r);
            }
            on:blur=move |_| recording.set(false)
            class=move || format!(
                "flex h-9 min-w-[180px] items-center justify-center gap-2 rounded-control border px-3 transition-colors {}",
                if recording.get() { "border-accent bg-accent-soft" } else { "border-line bg-surface hover:border-line-strong" }
            )
        >
            {move || if recording.get() {
                let p = preview.get();
                if p.is_empty() {
                    view! { <span class="type-small text-accent-ink">"Press a shortcut…"</span> }.into_any()
                } else {
                    view! { <Hotkey value=p /> }.into_any()
                }
            } else {
                view! { <Hotkey value=value.clone() /> }.into_any()
            }}
        </button>
    }
}

#[component]
fn PillPositionPicker() -> impl IntoView {
    let store = use_store();
    let positions = [
        (PillPosition::TopLeft, "Top left"),
        (PillPosition::TopCenter, "Top center"),
        (PillPosition::TopRight, "Top right"),
        (PillPosition::CenterLeft, "Middle left"),
        (PillPosition::Center, "Center"),
        (PillPosition::CenterRight, "Middle right"),
        (PillPosition::BottomLeft, "Bottom left"),
        (PillPosition::BottomCenter, "Bottom center"),
        (PillPosition::BottomRight, "Bottom right"),
    ];

    view! {
        <div
            role="radiogroup"
            aria-label="Recorder pill position"
            class="grid h-[104px] w-[168px] grid-cols-3 grid-rows-3 gap-1 rounded-control border border-line bg-surface-sunken p-1.5"
        >
            {positions.into_iter().map(|(pos, lbl)| {
                let selected = move || store.settings.get().is_some_and(|s| s.pill_position == pos);
                view! {
                    <button
                        type="button"
                        role="radio"
                        title=lbl
                        aria-label=lbl
                        on:click=move |_| store.save_settings_with(move |s| s.pill_position = pos)
                        class="group flex items-center justify-center rounded-inner transition-colors hover:bg-hover"
                    >
                        <span class=move || format!(
                            "h-2 rounded-full transition-all duration-200 {}",
                            if selected() { "w-7 bg-primary" } else { "w-4 bg-line-strong group-hover:bg-ink-muted" }
                        ) />
                    </button>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn LanguageSection() -> impl IntoView {
    let store = use_store();
    view! {
        <Section title="Spoken language">
            <SettingRow
                icon=IconKind::Globe
                label="Language you speak"
                description="A hint for transcription. Auto-detection is the safest choice."
            >
                <select
                    prop:value=move || store.settings.get().map(|s| s.language).unwrap_or_else(|| "auto".into())
                    on:change=move |ev| {
                        let lang = event_target_value(&ev);
                        store.save_settings_with(move |s| {
                            if lang != "auto" {
                                s.recent_languages.retain(|c| c != &lang);
                                s.recent_languages.insert(0, lang.clone());
                                s.recent_languages.truncate(5);
                            }
                            s.language = lang;
                        });
                    }
                    class="h-9 w-[240px] rounded-control border border-line bg-surface px-2.5 type-small text-ink outline-none focus:border-accent-ring"
                >
                    <option value="auto">"Detect automatically"</option>
                    {LANGUAGES.iter().map(|(code, name)| {
                        view! { <option value=*code>{*name}</option> }
                    }).collect_view()}
                </select>
            </SettingRow>
            <div class="px-5 py-3.5 type-small text-ink-muted">
                "For languages other than English, use a multilingual model or matching TinyASR pack."
            </div>
        </Section>
    }
}

#[component]
fn UpdatesSection() -> impl IntoView {
    let store = use_store();
    let checking = RwSignal::new(false);
    let found = RwSignal::new(None::<UpdateInfo>);
    let ver = move || {
        store
            .status
            .get()
            .map(|s| s.version)
            .unwrap_or_else(|| "2.0.0".into())
    };

    let check = move |_| {
        checking.set(true);
        spawn_local(async move {
            match api::check_for_update().await {
                Ok(info) => {
                    if info.available {
                        found.set(Some(info));
                    } else {
                        store.show_toast(
                            format!(
                                "You're up to date. Typer {} is the latest version.",
                                info.current_version
                            ),
                            false,
                        );
                    }
                }
                Err(e) => store.show_toast(e, true),
            }
            checking.set(false);
        });
    };

    view! {
        <Section title="Updates" description=Signal::derive(move || format!("Typer {}", ver()))>
            <SettingRow icon=IconKind::RefreshCw label="Check for updates automatically" description="Once a day, in the background.">
                <Switch
                    checked=Signal::derive(move || store.settings.get().is_some_and(|s| s.auto_update))
                    label="Check for updates"
                    on_change=Callback::new(move |v| store.save_settings_with(move |s| s.auto_update = v))
                />
            </SettingRow>
            <div class="px-5 py-4 flex items-center gap-3">
                <Button icon=IconKind::RotateCw loading=checking on_click=Callback::new(check)>
                    {move || if checking.get() { "Checking…" } else { "Check for updates" }}
                </Button>
                {move || found.get().map(|u| {
                    let link = u.url.clone();
                    view! {
                        <Button
                            variant=ButtonVariant::Accent
                            icon=IconKind::Download
                            on_click=Callback::new(move |_| {
                                let url = link.clone();
                                spawn_local(async move {
                                    let _ = open_url(&url).await;
                                });
                            })
                        >
                            {format!("Download {}", u.latest_version)}
                        </Button>
                    }
                })}
            </div>
        </Section>
    }
}

#[component]
fn ImportSection() -> impl IntoView {
    let store = use_store();
    let legacy = RwSignal::new(None::<LegacyStatus>);
    let importing = RwSignal::new(false);

    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(st) = api::get_legacy_status().await {
                legacy.set(Some(st));
            }
        });
    });

    view! {
        {move || {
            let Some(av) = legacy.get().and_then(|l| l.available) else {
                return ().into_any();
            };
            let desc = format!(
                "Found {} on this computer. Anything already here is skipped.",
                describe_import(av.transcripts, av.dictionary, false)
            );
            view! {
                <Section title="SpeakType 1">
                    <SettingRow icon=IconKind::Download label="Import from SpeakType 1" description=desc>
                        <Button
                            loading=importing
                            on_click=Callback::new(move |_| {
                                importing.set(true);
                                spawn_local(async move {
                                    match api::import_legacy().await {
                                        Ok(res) => {
                                            let what = describe_import(res.transcripts, res.dictionary, res.settings);
                                            let msg = if what.is_empty() {
                                                "Everything from SpeakType 1 is already here.".into()
                                            } else {
                                                format!("Imported {what} from SpeakType 1.")
                                            };
                                            store.show_toast(msg, false);
                                            store.refresh_history();
                                            store.refresh_settings();
                                        }
                                        Err(e) => store.show_toast(e, true),
                                    }
                                    importing.set(false);
                                });
                            })
                        >
                            "Import"
                        </Button>
                    </SettingRow>
                </Section>
            }.into_any()
        }}
    }
}

#[component]
fn AudioTab() -> impl IntoView {
    let store = use_store();
    let devices = RwSignal::new(Vec::<InputDevice>::new());
    let refreshing = RwSignal::new(false);

    let refresh = move || {
        refreshing.set(true);
        spawn_local(async move {
            if let Ok(list) = api::list_input_devices().await {
                devices.set(list);
            }
            refreshing.set(false);
        });
    };

    Effect::new(move |_| refresh());

    view! {
        <div>
            <div class="mb-3 flex items-end px-1">
                <div class="flex-1">
                    <h2 class="type-section">"Microphone"</h2>
                    <p class="mt-0.5 type-small text-ink-secondary">"Typer records from this input."</p>
                </div>
                <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost icon=IconKind::RotateCw loading=refreshing on_click=Callback::new(move |_| refresh())>
                    "Refresh"
                </Button>
            </div>

            {move || {
                let devs = devices.get();
                let current_id = store.settings.get().map(|s| s.input_device).unwrap_or_default();
                if devs.is_empty() && !refreshing.get() {
                    return view! {
                        <Card>
                            <EmptyState icon=IconKind::Mic title="No microphones found">"Connect a microphone, then refresh."</EmptyState>
                        </Card>
                    }.into_any();
                }

                let selected_exists = devs.iter().any(|d| d.id == current_id);
                let default_name = devs.iter().find(|d| d.is_default).map(|d| d.name.clone());
                let mut rows = vec![(String::new(), "System default".to_string(), default_name)];
                for d in devs {
                    rows.push((d.id, d.name, None));
                }

                view! {
                    <div class="flex flex-col gap-2">
                        {rows.into_iter().map(|(id, name, detail)| {
                            let selected = id == current_id || (id.is_empty() && !selected_exists);
                            let id_save = id.clone();
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let next = id_save.clone();
                                        store.save_settings_with(move |s| s.input_device = next);
                                    }
                                    class=format!(
                                        "flex items-center gap-3.5 rounded-card border bg-surface px-4 py-3.5 text-left transition-colors {}",
                                        if selected { "border-accent/50" } else { "border-line hover:border-line-strong" }
                                    )
                                >
                                    <span class=format!(
                                        "flex size-[18px] shrink-0 items-center justify-center rounded-full border-[1.5px] transition-colors {}",
                                        if selected { "border-accent" } else { "border-line-strong" }
                                    )>
                                        {selected.then(|| view! { <span class="size-2 rounded-full bg-accent" /> })}
                                    </span>
                                    <span class="min-w-0 flex-1">
                                        <span class="block truncate type-label">{name}</span>
                                        {detail.map(|dt| view! { <span class="block truncate type-caption text-ink-muted">{dt}</span> })}
                                    </span>
                                    {selected.then(|| view! { <Badge tone=Tone::Success icon=IconKind::Mic>"In use"</Badge> })}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn PermissionsTab() -> impl IntoView {
    view! {
        <div>
            <div class="mb-3 px-1">
                <h2 class="type-section">"App permissions"</h2>
                <p class="mt-0.5 type-small text-ink-secondary">"Typer needs both to dictate into other apps."</p>
            </div>
            <PermissionList />
        </div>
    }
}

#[component]
pub fn PermissionList() -> impl IntoView {
    let store = use_store();
    let permissions = RwSignal::new(Vec::<Permission>::new());
    let pending_kind = RwSignal::new(None::<PermissionKind>);

    Effect::new(move |_| {
        let fetch = move || {
            spawn_local(async move {
                if let Ok(p) = api::get_permissions().await
                    && permissions.get_untracked() != p
                {
                    permissions.set(p);
                }
            });
        };
        fetch();
        let handle = send_wrapper::SendWrapper::new(Interval::new(1000, fetch));
        on_cleanup(move || drop(handle));
    });

    view! {
        <Card padding="none" class="divide-y divide-line-subtle">
            {move || permissions.get().into_iter().map(|perm| {
                let (ico, title, desc) = match perm.kind {
                    PermissionKind::Microphone => (IconKind::Mic, "Microphone", "To hear and transcribe your voice."),
                    PermissionKind::Accessibility => (IconKind::Hand, "Accessibility", "To paste transcribed text into any app."),
                };
                let kind = perm.kind;
                view! {
                    <SettingRow icon=ico label=title description=desc>
                        {if perm.granted {
                            view! { <Badge tone=Tone::Success icon=IconKind::Shield>"Allowed"</Badge> }.into_any()
                        } else {
                            let is_pending = Signal::derive(move || pending_kind.get() == Some(kind));
                            view! {
                                <Button
                                    variant=ButtonVariant::Primary
                                    size=ButtonSize::Sm
                                    loading=is_pending
                                    disabled=is_pending
                                    on_click=Callback::new(move |_| {
                                        pending_kind.set(Some(kind));
                                        spawn_local(async move {
                                            if let Err(e) = api::request_permission(kind).await {
                                                store.show_toast(e, true);
                                            }
                                            // macOS suppresses repeat system prompts once triggered;
                                            // fall back to System Settings if permission is still off.
                                            TimeoutFuture::new(450).await;
                                            let latest = api::get_permissions().await.ok();
                                            if let Some(ref p) = latest
                                                && permissions.get_untracked() != *p
                                            {
                                                permissions.set(p.clone());
                                            }
                                            let still_denied = latest
                                                .as_ref()
                                                .and_then(|list| list.iter().find(|item| item.kind == kind))
                                                .is_none_or(|item| !item.granted);
                                            if still_denied
                                                && let Err(e) = api::open_permission_settings(kind).await
                                            {
                                                store.show_toast(e, true);
                                            }
                                            pending_kind.set(None);
                                        });
                                    })
                                >
                                    "Allow"
                                </Button>
                            }.into_any()
                        }}
                    </SettingRow>
                }
            }).collect_view()}
        </Card>
    }
}
