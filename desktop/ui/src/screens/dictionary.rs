use leptos::prelude::*;

use crate::icons::{Icon, IconKind};
use crate::store::use_store;
use crate::tauri::random_uuid;
use crate::types::DictionaryEntry;
use crate::ui::{
    Badge, Button, ButtonVariant, Callout, Card, ConfirmDialog, EmptyState, IconButton, Page,
    PageHeader, Switch, Tone,
};

#[component]
pub fn DictionaryScreen() -> impl IntoView {
    let store = use_store();
    let editing = RwSignal::new(None::<Option<DictionaryEntry>>); // Some(None) = new, Some(Some(e)) = edit
    let deleting = RwSignal::new(None::<DictionaryEntry>);

    let entries = move || {
        store
            .settings
            .get()
            .map(|s| s.dictionary)
            .unwrap_or_default()
    };

    let save_entries = move |next: Vec<DictionaryEntry>| {
        store.save_settings_with(move |s| {
            s.dictionary = next;
        });
    };

    view! {
        <Page>
            <PageHeader
                title="Dictionary"
                description=Signal::derive(move || {
                    let len = entries().len();
                    if len > 0 { format!("{len} {}", if len == 1 { "rule" } else { "rules" }) } else { String::new() }
                })
                actions=Box::new(move || view! {
                    <Show when=move || !entries().is_empty()>
                        <Button
                            variant=ButtonVariant::Primary
                            icon=IconKind::Plus
                            on_click=Callback::new(move |_| editing.set(Some(None)))
                        >
                            "Add rule"
                        </Button>
                    </Show>
                }.into_any())
            />

            <div class="mb-6">
                <Callout icon=IconKind::Wand tone=Tone::Neutral title="Turn what you say into the text you want">
                    "Say a trigger like “my email” and Typer types your real address. Or fix a name the model keeps mishearing. Everything runs offline."
                </Callout>
            </div>

            {move || {
                let list = entries();
                if list.is_empty() {
                    return view! {
                        <Card>
                            <EmptyState
                                icon=IconKind::Dictionary
                                title="No rules yet"
                                action=Box::new(move || view! {
                                    <Button
                                        variant=ButtonVariant::Primary
                                        icon=IconKind::Plus
                                        on_click=Callback::new(move |_| editing.set(Some(None)))
                                    >
                                        "Add rule"
                                    </Button>
                                }.into_any())
                            >
                                "Add your first rule to replace a spoken phrase with any text."
                            </EmptyState>
                        </Card>
                    }.into_any();
                }

                view! {
                    <div class="flex flex-col gap-2">
                        {list
                            .into_iter()
                            .map(|entry| {
                                let e_edit = entry.clone();
                                let e_edit2 = entry.clone();
                                let e_del = entry.clone();
                                let e_tog_id = entry.id.clone();
                                let enabled = entry.is_enabled;
                                let trig = entry.trigger.trim().to_string();
                                let trig_lbl = trig.clone();
                                let repl = entry.replacement.clone();
                                let whole = entry.match_whole_word;
                                view! {
                                    <Card padding="none" interactive=true class="group flex items-center gap-4 px-5 py-3.5">
                                        <button
                                            type="button"
                                            on:click=move |_| editing.set(Some(Some(e_edit.clone())))
                                            class=format!("flex min-w-0 flex-1 items-center gap-3 text-left {}", if enabled { "" } else { "opacity-45" })
                                        >
                                            <span class="truncate type-label text-ink">{trig}</span>
                                            <Icon kind=IconKind::ArrowRight size=14 class="text-ink-muted" />
                                            {if repl.is_empty() {
                                                view! { <span class="type-body text-ink-muted italic">"removed"</span> }.into_any()
                                            } else {
                                                view! { <span class="truncate type-body text-ink-secondary">{repl}</span> }.into_any()
                                            }}
                                            {(!whole).then(|| view! {
                                                <Badge>"Partial match"</Badge>
                                            })}
                                        </button>
                                        <div class="flex items-center gap-0.5 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100">
                                            <IconButton
                                                icon=IconKind::Pencil
                                                label="Edit rule"
                                                size="sm"
                                                on_click=Callback::new(move |_| editing.set(Some(Some(e_edit2.clone()))))
                                            />
                                            <IconButton
                                                icon=IconKind::Trash
                                                label="Delete rule"
                                                size="sm"
                                                tone=Tone::Danger
                                                on_click=Callback::new(move |_| deleting.set(Some(e_del.clone())))
                                            />
                                        </div>
                                        <Switch
                                            checked=enabled
                                            label=format!("Enable “{trig_lbl}”")
                                            on_change=Callback::new(move |val| {
                                                let tid = e_tog_id.clone();
                                                let next = entries()
                                                    .into_iter()
                                                    .map(|mut item| {
                                                        if item.id == tid {
                                                            item.is_enabled = val;
                                                        }
                                                        item
                                                    })
                                                    .collect();
                                                save_entries(next);
                                            })
                                        />
                                    </Card>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_any()
            }}

            <RuleEditor
                editing=editing
                on_save=Callback::new(move |saved: DictionaryEntry| {
                    let mut list = entries();
                    if let Some(pos) = list.iter().position(|e| e.id == saved.id) {
                        list[pos] = saved;
                    } else {
                        list.insert(0, saved);
                    }
                    save_entries(list);
                })
            />

            <ConfirmDialog
                open=Signal::derive(move || deleting.get().is_some())
                on_close=Callback::new(move |_| deleting.set(None))
                on_confirm=Callback::new(move |_| {
                    if let Some(del) = deleting.get_untracked() {
                        let next = entries().into_iter().filter(|e| e.id != del.id).collect();
                        save_entries(next);
                    }
                })
                title="Delete rule?"
                description=Signal::derive(move || {
                    deleting
                        .get()
                        .map(|d| format!("“{}” will no longer be replaced.", d.trigger.trim()))
                        .unwrap_or_default()
                })
                confirm_label="Delete"
            />
        </Page>
    }
}

#[component]
fn RuleEditor(
    editing: RwSignal<Option<Option<DictionaryEntry>>>,
    on_save: Callback<DictionaryEntry>,
) -> impl IntoView {
    let trigger = RwSignal::new(String::new());
    let replacement = RwSignal::new(String::new());
    let whole_word = RwSignal::new(true);

    Effect::new(move |_| {
        if let Some(maybe_entry) = editing.get() {
            if let Some(e) = maybe_entry {
                trigger.set(e.trigger);
                replacement.set(e.replacement);
                whole_word.set(e.match_whole_word);
            } else {
                trigger.set(String::new());
                replacement.set(String::new());
                whole_word.set(true);
            }
        }
    });

    let submit = move || {
        let trig = trigger.get_untracked().trim().to_string();
        if trig.is_empty() {
            return;
        }
        let existing = editing.get_untracked().flatten();
        on_save.run(DictionaryEntry {
            id: existing
                .as_ref()
                .map(|e| e.id.clone())
                .unwrap_or_else(random_uuid),
            trigger: trig,
            replacement: replacement.get_untracked(),
            is_enabled: existing.as_ref().map(|e| e.is_enabled).unwrap_or(true),
            match_whole_word: whole_word.get_untracked(),
        });
        editing.set(None);
    };

    view! {
        <Show when=move || editing.get().is_some()>
            <div
                class="fixed inset-0 z-50 grid place-items-center bg-black/45 p-6 animate-fade-in"
                on:click=move |_| editing.set(None)
            >
                <div
                    class="w-full max-w-[460px] rounded-panel border border-line bg-surface p-6 shadow-elevated animate-pop-in"
                    on:click=move |e| e.stop_propagation()
                >
                    <h2 class="type-section">
                        {move || if editing.get().flatten().is_some() { "Edit rule" } else { "New rule" }}
                    </h2>
                    <div class="mt-5 flex flex-col gap-5">
                        <div>
                            <div class="mb-2">
                                <div class="type-label">"When I say"</div>
                                <div class="type-small text-ink-secondary">"The word or phrase to listen for."</div>
                            </div>
                            <input
                                type="text"
                                prop:value=move || trigger.get()
                                on:input=move |ev| trigger.set(event_target_value(&ev))
                                placeholder="my email"
                                class="h-9 w-full rounded-control border border-line bg-surface-sunken px-3 type-body text-ink outline-none focus:border-accent-ring"
                            />
                        </div>
                        <div>
                            <div class="mb-2">
                                <div class="type-label">"Replace with"</div>
                                <div class="type-small text-ink-secondary">"Any text. Leave it empty to remove the phrase."</div>
                            </div>
                            <textarea
                                rows="3"
                                prop:value=move || replacement.get()
                                on:input=move |ev| replacement.set(event_target_value(&ev))
                                placeholder="jane.doe@example.com"
                                class="w-full rounded-control border border-line bg-surface-sunken p-3 type-body text-ink outline-none focus:border-accent-ring"
                            />
                        </div>
                        <div class="flex items-center gap-4 border-t border-line-subtle pt-4">
                            <span class="flex-1">
                                <span class="block type-label">"Match whole words only"</span>
                                <span class="block type-small text-ink-secondary">"Won't fire inside longer words."</span>
                            </span>
                            <Switch
                                checked=whole_word
                                label="Match whole words only"
                                on_change=Callback::new(move |v| whole_word.set(v))
                            />
                        </div>
                    </div>
                    <div class="mt-6 flex justify-end gap-2">
                        <Button on_click=Callback::new(move |_| editing.set(None))>"Cancel"</Button>
                        <Button
                            variant=ButtonVariant::Primary
                            disabled=Signal::derive(move || trigger.get().trim().is_empty())
                            on_click=Callback::new(move |_| submit())
                        >
                            {move || if editing.get().flatten().is_some() { "Save" } else { "Add rule" }}
                        </Button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
