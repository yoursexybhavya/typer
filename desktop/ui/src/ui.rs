use crate::format::hotkey_parts;
use crate::icons::{Icon, IconKind};
use crate::store::use_store;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum Tone {
    #[default]
    Neutral,
    Brand,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Accent,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[component]
pub fn Page(children: Children) -> impl IntoView {
    view! {
        <div class="@container h-full overflow-y-auto px-10 pt-10 pb-14">
            <div class="mx-auto w-full max-w-[920px]">{children()}</div>
        </div>
    }
}

#[component]
pub fn PageHeader(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: Signal<String>,
    #[prop(optional)] actions: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="mb-7 flex flex-wrap items-end justify-between gap-4">
            <div class="min-w-0 flex-1">
                <h1 class="type-title text-ink">{title}</h1>
                {move || {
                    let d = description.get();
                    (!d.is_empty()).then(|| view! { <p class="mt-1 type-small text-ink-secondary">{d}</p> })
                }}
            </div>
            {actions.map(|a| view! { <div class="flex items-center gap-2">{a()}</div> })}
        </header>
    }
}

#[component]
pub fn Card(
    #[prop(optional, into)] class: String,
    #[prop(default = "md")] padding: &'static str,
    #[prop(optional)] interactive: bool,
    children: Children,
) -> impl IntoView {
    let pad = match padding {
        "none" => "",
        "sm" => "p-3.5",
        "lg" => "p-6",
        _ => "p-5",
    };
    let inter = if interactive {
        "transition-colors hover:border-line-strong"
    } else {
        ""
    };
    view! {
        <div class=format!("rounded-card border border-line bg-surface shadow-card {pad} {inter} {class}")>
            {children()}
        </div>
    }
}

#[component]
pub fn Section(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="mb-8">
            <div class="mb-3 px-1">
                <h2 class="type-section">{title}</h2>
                {move || {
                    let d = description.get();
                    (!d.is_empty()).then(|| view! { <p class="mt-0.5 type-small text-ink-secondary">{d}</p> })
                }}
            </div>
            <Card padding="none">
                <div class="divide-y divide-line-subtle">{children()}</div>
            </Card>
        </section>
    }
}

#[component]
pub fn IconTile(
    icon: IconKind,
    #[prop(default = Tone::Neutral)] tone: Tone,
    #[prop(default = "md")] size: &'static str,
) -> impl IntoView {
    let sz = if size == "sm" {
        "size-8 rounded-control"
    } else {
        "size-10 rounded-card"
    };
    let ico_sz = if size == "sm" { 15 } else { 18 };
    let cls = match tone {
        Tone::Brand => "bg-primary text-accent",
        Tone::Success => "bg-success-soft text-success",
        Tone::Warning => "bg-warning-soft text-warning",
        Tone::Danger => "bg-danger-soft text-danger",
        Tone::Neutral => "bg-surface-sunken text-ink-secondary border border-line-subtle",
    };
    view! {
        <div class=format!("grid shrink-0 place-items-center {sz} {cls}")>
            <Icon kind=icon size=ico_sz />
        </div>
    }
}

#[component]
pub fn Badge(
    #[prop(default = Tone::Neutral)] tone: Tone,
    #[prop(optional)] icon: Option<IconKind>,
    children: Children,
) -> impl IntoView {
    let cls = match tone {
        Tone::Brand => "bg-primary text-accent",
        Tone::Success => "bg-success-soft text-success",
        Tone::Warning => "bg-warning-soft text-warning",
        Tone::Danger => "bg-danger-soft text-danger",
        Tone::Neutral => "bg-surface-sunken text-ink-secondary border border-line-subtle",
    };
    view! {
        <span class=format!("inline-flex h-5.5 items-center gap-1 rounded-full px-2.5 type-caption font-medium {cls}")>
            {icon.map(|k| view! { <Icon kind=k size=11 /> })}
            {children()}
        </span>
    }
}

#[component]
pub fn AccentBadge(#[prop(optional)] icon: Option<IconKind>, children: Children) -> impl IntoView {
    view! {
        <span class="inline-flex h-5.5 items-center gap-1 rounded-full bg-accent-soft px-2.5 type-caption font-medium text-accent-ink">
            {icon.map(|k| view! { <Icon kind=k size=11 /> })}
            {children()}
        </span>
    }
}

#[component]
pub fn Spinner(
    #[prop(default = 16)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class=format!("inline-block shrink-0 animate-spin-fast rounded-full border-2 border-current border-t-transparent {class}")
            style=format!("width:{size}px;height:{size}px;")
        />
    }
}

#[component]
pub fn ProgressBar(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("h-1.5 w-full overflow-hidden rounded-full bg-hover {class}")>
            <div
                class="h-full rounded-full bg-accent-ink transition-[width] duration-150"
                style=move || format!("width:{}%", (value.get().clamp(0.0, 1.0) * 100.0).round())
            />
        </div>
    }
}

#[component]
pub fn Switch(
    #[prop(into)] checked: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            aria-checked=move || if checked.get() { "true" } else { "false" }
            aria-label=label
            on:click=move |_| on_change.run(!checked.get())
            class=move || format!(
                "relative inline-flex h-6 w-11 shrink-0 items-center rounded-full p-0.5 transition-colors {}",
                if checked.get() { "bg-primary" } else { "bg-line-strong" }
            )
        >
            <span
                class=move || format!(
                    "size-5 rounded-full shadow-card transition-transform duration-150 {}",
                    if checked.get() { "translate-x-5 bg-accent" } else { "translate-x-0 bg-surface" }
                )
            />
        </button>
    }
}

#[component]
pub fn Button(
    #[prop(default = ButtonVariant::Secondary)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Md)] size: ButtonSize,
    #[prop(optional)] icon: Option<IconKind>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] loading: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let v_cls = match variant {
        ButtonVariant::Primary => "bg-primary text-on-primary hover:bg-primary-hover",
        ButtonVariant::Secondary => "border border-line bg-surface text-ink hover:bg-hover",
        ButtonVariant::Accent => "bg-accent text-on-accent hover:bg-accent-strong font-medium",
        ButtonVariant::Ghost => "text-ink-secondary hover:bg-hover hover:text-ink",
        ButtonVariant::Danger => "bg-danger text-white hover:opacity-90",
    };
    let s_cls = match size {
        ButtonSize::Sm => "h-8 px-3 type-small rounded-control gap-1.5",
        ButtonSize::Md => "h-9 px-3.5 type-label rounded-control gap-2",
        ButtonSize::Lg => "h-10 px-4 type-label rounded-control gap-2",
    };
    view! {
        <button
            type="button"
            disabled=move || disabled.get() || loading.get()
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
            class=format!("inline-flex shrink-0 items-center justify-center font-medium transition-colors disabled:opacity-50 {v_cls} {s_cls} {class}")
        >
            <Show when=move || loading.get() fallback=move || icon.map(|k| view! { <Icon kind=k size=15 /> })>
                <Spinner size=14 />
            </Show>
            {children()}
        </button>
    }
}

#[component]
pub fn IconButton(
    icon: IconKind,
    #[prop(into)] label: String,
    #[prop(default = Tone::Neutral)] tone: Tone,
    #[prop(default = "md")] size: &'static str,
    #[prop(optional, into)] class: String,
    on_click: Callback<()>,
) -> impl IntoView {
    let sz = if size == "sm" { "size-7" } else { "size-8" };
    let t_cls = match tone {
        Tone::Danger => "text-ink-muted hover:bg-danger-soft hover:text-danger",
        _ => "text-ink-muted hover:bg-hover hover:text-ink",
    };
    view! {
        <button
            type="button"
            title=label.clone()
            aria-label=label
            on:click=move |_| on_click.run(())
            class=format!("inline-flex shrink-0 items-center justify-center rounded-control transition-colors {sz} {t_cls} {class}")
        >
            <Icon kind=icon size=15 />
        </button>
    }
}

#[component]
pub fn Hotkey(#[prop(into)] value: Signal<String>) -> impl IntoView {
    let store = use_store();
    let is_mac = move || store.status.get().is_some_and(|s| s.os == "macos");
    view! {
        <span class="inline-flex items-center gap-1">
            {move || {
                hotkey_parts(&value.get(), is_mac())
                    .into_iter()
                    .map(|part| {
                        view! {
                            <kbd class="inline-flex h-6 min-w-6 items-center justify-center rounded-inner border border-line bg-surface-sunken px-1.5 type-caption font-medium text-ink shadow-card">
                                {part}
                            </kbd>
                        }
                    })
                    .collect_view()
            }}
        </span>
    }
}

#[component]
pub fn SettingRow(
    icon: IconKind,
    #[prop(default = Tone::Neutral)] tone: Tone,
    #[prop(into)] label: String,
    #[prop(into)] description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex items-center gap-4 px-5 py-4">
            <IconTile icon=icon tone=tone size="sm" />
            <div class="min-w-0 flex-1">
                <div class="type-label text-ink">{label}</div>
                <div class="mt-0.5 type-small text-ink-secondary">{description}</div>
            </div>
            {children.map(|c| view! { <div class="shrink-0">{c()}</div> })}
        </div>
    }
}

#[component]
pub fn Callout(
    icon: IconKind,
    #[prop(default = Tone::Neutral)] tone: Tone,
    #[prop(optional, into)] title: Option<String>,
    #[prop(optional)] action: Option<Children>,
    children: Children,
) -> impl IntoView {
    view! {
        <Card padding="none" class="flex items-center gap-4 px-5 py-4">
            <IconTile icon=icon tone=tone />
            <div class="min-w-0 flex-1">
                {title.map(|t| view! { <div class="type-label text-ink">{t}</div> })}
                <p class="mt-0.5 type-small text-ink-secondary">{children()}</p>
            </div>
            {action.map(|a| view! { <div class="shrink-0">{a()}</div> })}
        </Card>
    }
}

#[component]
pub fn EmptyState(
    icon: IconKind,
    #[prop(into)] title: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] action: Option<Children>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("flex flex-col items-center py-12 text-center {class}")>
            <IconTile icon=icon tone=Tone::Neutral />
            <h3 class="mt-4 type-section text-ink">{title}</h3>
            <p class="mt-1.5 max-w-[360px] type-small text-ink-secondary">{children()}</p>
            {action.map(|a| view! { <div class="mt-5">{a()}</div> })}
        </div>
    }
}

#[component]
pub fn ConfirmDialog(
    #[prop(into)] open: Signal<bool>,
    on_close: Callback<()>,
    on_confirm: Callback<()>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] description: Signal<String>,
    #[prop(into)] confirm_label: String,
) -> impl IntoView {
    let confirm_lbl = StoredValue::new(confirm_label);
    view! {
        <Show when=move || open.get()>
            <div
                class="fixed inset-0 z-50 grid place-items-center bg-black/45 p-6 animate-fade-in"
                on:click=move |_| on_close.run(())
            >
                <div
                    class="w-full max-w-[420px] rounded-panel border border-line bg-surface p-6 shadow-elevated animate-pop-in"
                    on:click=move |e| e.stop_propagation()
                >
                    <h2 class="type-section text-ink">{move || title.get()}</h2>
                    <p class="mt-2 type-body text-ink-secondary">{move || description.get()}</p>
                    <div class="mt-6 flex justify-end gap-2">
                        <Button on_click=on_close>"Cancel"</Button>
                        <Button
                            variant=ButtonVariant::Danger
                            on_click=Callback::new(move |_| {
                                on_confirm.run(());
                                on_close.run(());
                            })
                        >
                            {confirm_lbl.get_value()}
                        </Button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn ToastHost() -> impl IntoView {
    let store = use_store();
    view! {
        <Show when=move || store.toast.get().is_some()>
            <div class="pointer-events-none fixed right-6 bottom-6 z-50 animate-pop-in">
                {move || {
                    store.toast.get().map(|(msg, is_error)| {
                        let cls = if is_error {
                            "border-danger/30 bg-surface text-danger"
                        } else {
                            "border-line bg-surface text-ink"
                        };
                        view! {
                            <div class=format!("rounded-control border px-4 py-2.5 type-small font-medium shadow-elevated {cls}")>
                                {msg}
                            </div>
                        }
                    })
                }}
            </div>
        </Show>
    }
}
