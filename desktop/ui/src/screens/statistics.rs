use leptos::prelude::*;

use crate::format::{format_duration, format_number, start_of_day_ms};
use crate::icons::IconKind;
use crate::store::use_store;
use crate::tauri::now_ms;
use crate::types::{DictationState, StatsEntry};
use crate::ui::{Card, EmptyState, IconTile, Page, PageHeader, Tone};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Period {
    Week,
    Month,
    Year,
}

#[derive(Clone)]
struct Bucket {
    label: String,
    title: String,
    value: usize,
    count: usize,
    start: f64,
}

fn bucketize(stats: &[StatsEntry], period: Period, now: f64) -> Vec<Bucket> {
    let today_ms = start_of_day_ms(now);
    let today = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(today_ms));
    let short_days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let short_months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let long_months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let long_days = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];

    let mut buckets = Vec::new();
    if period == Period::Year {
        for i in (0..12).rev() {
            let y = today.get_full_year() as i32;
            let m = today.get_month() as i32 - i;
            let start = js_sys::Date::new_with_year_month_day(y as u32, m, 1).get_time();
            let end = js_sys::Date::new_with_year_month_day(y as u32, m + 1, 1).get_time();
            let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(start));
            let mi = d.get_month() as usize % 12;
            let in_range: Vec<_> = stats
                .iter()
                .filter(|s| s.created_at >= start && s.created_at < end)
                .collect();
            buckets.push(Bucket {
                label: short_months[mi].to_string(),
                title: format!("{} {}", long_months[mi], d.get_full_year()),
                value: in_range.iter().map(|s| s.word_count).sum(),
                count: in_range.len(),
                start,
            });
        }
        return buckets;
    }

    let days_count = if period == Period::Week { 7 } else { 30 };
    for i in (0..days_count).rev() {
        let start = today_ms - (i as f64) * 86_400_000.0;
        let end = start + 86_400_000.0;
        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(start));
        let wd = d.get_day() as usize % 7;
        let mo = d.get_month() as usize % 12;
        let label = if period == Period::Week {
            short_days[wd].to_string()
        } else {
            format!("{} {}", short_months[mo], d.get_date())
        };
        let in_range: Vec<_> = stats
            .iter()
            .filter(|s| s.created_at >= start && s.created_at < end)
            .collect();
        buckets.push(Bucket {
            label,
            title: format!("{}, {} {}", long_days[wd], long_months[mo], d.get_date()),
            value: in_range.iter().map(|s| s.word_count).sum(),
            count: in_range.len(),
            start,
        });
    }
    buckets
}

fn nice_ticks(max_val: usize) -> Vec<usize> {
    if max_val == 0 {
        return vec![0, 1, 2, 3, 4];
    }
    let raw = (max_val as f64) / 4.0;
    let mag = 10.0_f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|m| m * mag)
        .find(|s| *s >= raw)
        .unwrap_or(raw);
    (0..=4)
        .map(|i| ((i as f64) * step).round() as usize)
        .collect()
}

#[component]
pub fn StatisticsScreen() -> impl IntoView {
    let store = use_store();
    let period = RwSignal::new(Period::Week);
    let now = RwSignal::new(now_ms());
    let hovered = RwSignal::new(None::<usize>);

    Effect::new(move |_| {
        let handle =
            send_wrapper::SendWrapper::new(gloo_timers::callback::Interval::new(1000, move || {
                if matches!(
                    store.dictation_state.get_untracked(),
                    DictationState::Recording { .. }
                ) {
                    now.set(now_ms());
                }
            }));
        on_cleanup(move || drop(handle));
    });

    let summary = move || {
        let p = period.get();
        let n = now.get();
        let stats = store.stats.get();
        let buckets = bucketize(&stats, p, n);
        let range_start = buckets.first().map(|b| b.start).unwrap_or(n);
        let in_range: Vec<_> = stats
            .iter()
            .filter(|s| s.created_at >= range_start)
            .collect();
        let total_words: usize = buckets.iter().map(|b| b.value).sum();
        let count = in_range.len();
        let best = buckets.iter().max_by_key(|b| b.value).cloned();
        let per_bucket = total_words / buckets.len().max(1);
        let mut seconds: f64 = in_range.iter().map(|s| s.duration_secs).sum();
        if let DictationState::Recording { started_at_ms } = store.dictation_state.get()
            && started_at_ms >= range_start
        {
            seconds += (n - started_at_ms) / 1000.0;
        }
        (p, buckets, total_words, count, best, per_bucket, seconds)
    };

    view! {
        <Page>
            <PageHeader
                title="Statistics"
                description=Signal::derive(move || {
                    let (p, _, total_words, _, _, _, _) = summary();
                    let noun = match p {
                        Period::Week => "this week",
                        Period::Month => "in the last 30 days",
                        Period::Year => "in the last 12 months",
                    };
                    format!("{} words {noun}", format_number(total_words))
                })
                actions=Box::new(move || view! {
                    <div class="inline-flex w-[240px] rounded-control border border-line bg-surface-sunken p-0.5">
                        {[(Period::Week, "Week"), (Period::Month, "Month"), (Period::Year, "Year")]
                            .into_iter()
                            .map(|(val, lbl)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            hovered.set(None);
                                            period.set(val);
                                        }
                                        class=move || format!(
                                            "flex-1 rounded-inner py-1.5 type-small font-medium transition-colors {}",
                                            if period.get() == val {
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
                }.into_any())
            />

            {move || {
                let (p, buckets, total_words, count, best, per_bucket, seconds) = summary();
                let period_word = if p == Period::Year { "month" } else { "day" };
                let noun = match p {
                    Period::Week => "this week",
                    Period::Month => "in the last 30 days",
                    Period::Year => "in the last 12 months",
                };
                let max_val = buckets.iter().map(|b| b.value).max().unwrap_or(0);
                let ticks = nice_ticks(max_val);
                let top = (*ticks.last().unwrap_or(&4)).max(1) as f64;
                let label_every = if p == Period::Month { 7 } else { 1 };
                let len = buckets.len();

                view! {
                    <div>
                        <div class="grid grid-cols-4 gap-4">
                            <StatCard icon=IconKind::History tone=Tone::Brand label="Total words" value=format_number(total_words) />
                            <StatCard icon=IconKind::CalendarDays tone=Tone::Neutral label=format!("Average per {period_word}") value=format_number(per_bucket) />
                            <StatCard icon=IconKind::TrendingUp tone=Tone::Neutral label=format!("Best {period_word}") value=format_number(best.as_ref().map(|b| b.value).unwrap_or(0)) />
                            <StatCard icon=IconKind::Hash tone=Tone::Neutral label="Transcriptions" value=format_number(count) />
                        </div>

                        <Card padding="lg" class="mt-5">
                            <div class="mb-6 flex items-start">
                                <div class="flex-1">
                                    <h2 class="type-section">"Words dictated"</h2>
                                    <p class="mt-0.5 type-small text-ink-secondary">{format!("Per {period_word}, {noun}")}</p>
                                </div>
                                <div class="text-right">
                                    <div class="type-label tabular-nums">
                                        {format!("{} {}", format_number(count), if count == 1 { "transcription" } else { "transcriptions" })}
                                    </div>
                                    <div class="type-caption text-ink-muted tabular-nums">{format!("{} recorded", format_duration(seconds))}</div>
                                </div>
                            </div>

                            {if total_words == 0 {
                                view! {
                                    <EmptyState icon=IconKind::Statistics title="No activity yet" class="h-[288px] justify-center py-0">
                                        "Your dictation stats will appear here."
                                    </EmptyState>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="flex gap-3">
                                        <div class="relative mt-2 w-10 shrink-0" style="height:260px">
                                            {ticks.iter().copied().map(|tick| {
                                                let pct = (tick as f64) / top * 100.0;
                                                view! {
                                                    <span class="absolute right-0 -translate-y-1/2 type-caption text-ink-muted tabular-nums" style=format!("bottom:{pct}%")>
                                                        {format_number(tick)}
                                                    </span>
                                                }
                                            }).collect_view()}
                                        </div>
                                        <div class="min-w-0 flex-1">
                                            <div class="relative mt-2" style="height:260px" on:mouseleave=move |_| hovered.set(None)>
                                                {ticks.iter().copied().map(|tick| {
                                                    let pct = (tick as f64) / top * 100.0;
                                                    let cls = if tick == 0 { "bg-line" } else { "bg-chart-grid" };
                                                    view! { <div class=format!("absolute inset-x-0 h-px {cls}") style=format!("bottom:{pct}%") /> }
                                                }).collect_view()}

                                                <div class="absolute inset-0 flex items-end">
                                                    {buckets.iter().enumerate().map(|(i, b)| {
                                                        let pct = if b.value > 0 { ((b.value as f64) / top * 100.0).max(1.0) } else { 0.0 };
                                                        view! {
                                                            <div
                                                                on:mouseenter=move |_| hovered.set(Some(i))
                                                                class="flex h-full flex-1 items-end justify-center px-px"
                                                            >
                                                                <div
                                                                    class=move || format!(
                                                                        "w-full max-w-6 rounded-t-inner bg-chart transition-[height,opacity] duration-500 ease-out-soft {}",
                                                                        if hovered.get().is_some_and(|h| h != i) { "opacity-60" } else { "" }
                                                                    )
                                                                    style=format!("height:{pct}%")
                                                                />
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>

                                                {
                                                    let buckets_hover = buckets.clone();
                                                    move || hovered.get().and_then(|idx| buckets_hover.get(idx).map(|b| (idx, b.clone()))).map(|(idx, b)| {
                                                    let left_pct = ((idx as f64 + 0.5) / (len.max(1) as f64) * 100.0).clamp(10.0, 90.0);
                                                    let bot_pct = ((b.value as f64) / top * 100.0).clamp(0.0, 92.0);
                                                    view! {
                                                        <div
                                                            class="pointer-events-none absolute z-10 -translate-x-1/2 rounded-control border border-line bg-surface px-3 py-2 whitespace-nowrap shadow-elevated"
                                                            style=format!("left:{left_pct}%; bottom:calc({bot_pct}% + 10px)")
                                                        >
                                                            <div class="type-caption text-ink-muted">{b.title}</div>
                                                            <div class="type-label text-ink tabular-nums">{format!("{} words", format_number(b.value))}</div>
                                                            <div class="type-caption text-ink-secondary">
                                                                {format!("{} {}", b.count, if b.count == 1 { "transcription" } else { "transcriptions" })}
                                                            </div>
                                                        </div>
                                                    }
                                                })}
                                            </div>
                                            <div class="mt-2 flex">
                                                {buckets.iter().enumerate().map(|(i, b)| {
                                                    let show = (len - 1 - i).is_multiple_of(label_every);
                                                    view! {
                                                        <span class="flex-1 text-center type-caption whitespace-nowrap text-ink-muted">
                                                            {if show { b.label.clone() } else { String::new() }}
                                                        </span>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    </div>
                                }.into_any()
                            }}
                        </Card>

                        <div class="mt-5 grid grid-cols-3 gap-4">
                            <DetailCard
                                icon=IconKind::Hash
                                label="Average words per note"
                                value=format_number(if count > 0 { ((total_words as f64) / (count as f64)).round() as usize } else { 0 })
                            />
                            <DetailCard
                                icon=IconKind::Star
                                label=format!("Most active {period_word}")
                                value=best.filter(|b| b.value > 0).map(|b| b.title).unwrap_or_else(|| "Not yet".into())
                            />
                            <DetailCard
                                icon=IconKind::Clock
                                label="Time recorded"
                                value=format_duration(seconds)
                            />
                        </div>
                    </div>
                }
            }}
        </Page>
    }
}

#[component]
fn StatCard(
    icon: IconKind,
    tone: Tone,
    #[prop(into)] label: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    view! {
        <Card padding="md">
            <IconTile icon=icon tone=tone />
            <div class="mt-4 type-metric">{value}</div>
            <div class="type-small text-ink-secondary">{label}</div>
        </Card>
    }
}

#[component]
fn DetailCard(
    icon: IconKind,
    #[prop(into)] label: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    view! {
        <Card padding="none" class="flex items-center gap-3 px-4 py-3.5">
            <IconTile icon=icon tone=Tone::Neutral />
            <div class="min-w-0">
                <div class="type-caption text-ink-muted">{label}</div>
                <div class="truncate type-label tabular-nums">{value}</div>
            </div>
        </Card>
    }
}
