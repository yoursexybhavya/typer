use leptos::prelude::*;

use super::chart::monotone_cubic_svg_path;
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

#[derive(Clone, PartialEq)]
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

const CHART_W: f64 = 760.0;
const CHART_H: f64 = 280.0;
const PAD_L: f64 = 46.0;
const PAD_R: f64 = 18.0;
const PAD_T: f64 = 18.0;
const PAD_B: f64 = 38.0;
const INNER_W: f64 = CHART_W - PAD_L - PAD_R;
const INNER_H: f64 = CHART_H - PAD_T - PAD_B;

#[derive(Clone, Copy, PartialEq)]
struct TimeCamera {
    k: f64,
    tx: f64,
}

impl Default for TimeCamera {
    fn default() -> Self {
        Self { k: 1.0, tx: 0.0 }
    }
}

#[derive(Clone, Copy)]
struct DragState {
    pointer_id: i32,
    start_x: f64,
    last_x: f64,
    moved: bool,
}

#[derive(Clone)]
struct ActivityNode {
    index: usize,
    sx: f64,
    sy: f64,
    value: usize,
}

fn clamp_camera(cam: TimeCamera) -> TimeCamera {
    let k = cam.k.clamp(1.0, 8.0);
    if k <= 1.001 {
        return TimeCamera::default();
    }
    TimeCamera {
        k,
        tx: cam.tx.clamp(INNER_W * (1.0 - k), 0.0),
    }
}

fn zoom_at(cam: TimeCamera, svg_x: f64, factor: f64) -> TimeCamera {
    let local_x = (svg_x - PAD_L).clamp(0.0, INNER_W);
    let world_x = (local_x - cam.tx) / cam.k;
    let k = (cam.k * factor).clamp(1.0, 8.0);
    clamp_camera(TimeCamera {
        k,
        tx: local_x - world_x * k,
    })
}

fn chart_top(buckets: &[Bucket]) -> f64 {
    let max_value = buckets.iter().map(|bucket| bucket.value).max().unwrap_or(0);
    (*nice_ticks(max_value).last().unwrap_or(&4)).max(1) as f64
}

fn activity_nodes(buckets: &[Bucket], cam: TimeCamera, top: f64) -> Vec<ActivityNode> {
    let len = buckets.len().max(1);
    buckets
        .iter()
        .enumerate()
        .map(|(index, bucket)| {
            let world_x = PAD_L + (index as f64 + 0.5) / len as f64 * INNER_W;
            let sx = PAD_L + (world_x - PAD_L) * cam.k + cam.tx;
            let ratio = (bucket.value as f64 / top).clamp(0.0, 1.0);
            let sy = PAD_T + (1.0 - ratio) * INNER_H;
            ActivityNode {
                index,
                sx,
                sy,
                value: bucket.value,
            }
        })
        .collect()
}

fn activity_path(nodes: &[ActivityNode]) -> String {
    let points: Vec<(f64, f64)> = nodes.iter().map(|node| (node.sx, node.sy)).collect();
    monotone_cubic_svg_path(&points)
}

fn activity_coordinates(
    element: &web_sys::HtmlDivElement,
    client_x: f64,
    client_y: f64,
) -> (f64, f64) {
    let rect = element.get_bounding_client_rect();
    (
        ((client_x - rect.left()) / rect.width().max(1.0)) * CHART_W,
        ((client_y - rect.top()) / rect.height().max(1.0)) * CHART_H,
    )
}

#[component]
fn ActivityChart(period: Signal<Period>, now: Signal<f64>) -> impl IntoView {
    let store = use_store();
    let hovered = RwSignal::new(None::<usize>);
    let camera = RwSignal::new(TimeCamera::default());
    let drag = RwSignal::new(None::<DragState>);
    let chart_ref = NodeRef::<leptos::html::Div>::new();
    let buckets_memo = Memo::new(move |_| bucketize(&store.stats.get(), period.get(), now.get()));

    Effect::new(move |_| {
        let _ = period.get();
        camera.set(TimeCamera::default());
        hovered.set(None);
    });

    view! {
        <div class="activity-chart">
            <div class="activity-chart-instructions">
                <span>Words per {if period.get() == Period::Year { "month" } else { "day" }}</span>
                <span>{"Pinch / scroll to zoom · drag to pan · double-click reset"}</span>
            </div>
            {move || {
                let buckets = buckets_memo.get();
        let on_wheel = move |event: web_sys::WheelEvent| {
            event.prevent_default();
            let Some(element) = chart_ref.get() else {
                return;
            };
            let (x, _) = activity_coordinates(
                &element,
                event.client_x() as f64,
                event.client_y() as f64,
            );
            let current = camera.get_untracked();
            if current.k > 1.01
                && event.delta_x().abs() > 0.4
                && event.delta_x().abs() >= event.delta_y().abs() * 0.7
            {
                camera.set(clamp_camera(TimeCamera {
                    k: current.k,
                    tx: current.tx - event.delta_x(),
                }));
            } else {
                let factor = if event.ctrl_key() {
                    (-event.delta_y() * 0.018).exp()
                } else {
                    (-event.delta_y() * 0.0024).exp()
                };
                camera.set(zoom_at(current, x, factor));
            }
        };

        let on_pointer_down = move |event: web_sys::PointerEvent| {
            let Some(element) = chart_ref.get() else {
                return;
            };
            let (x, _) = activity_coordinates(
                &element,
                event.client_x() as f64,
                event.client_y() as f64,
            );
            drag.set(Some(DragState {
                pointer_id: event.pointer_id(),
                start_x: x,
                last_x: x,
                moved: false,
            }));
        };

        let on_pointer_move = move |event: web_sys::PointerEvent| {
            let Some(element) = chart_ref.get() else {
                return;
            };
            let (x, y) = activity_coordinates(
                &element,
                event.client_x() as f64,
                event.client_y() as f64,
            );
            if let Some(mut state) = drag.get_untracked()
                && state.pointer_id == event.pointer_id()
            {
                let dx = x - state.last_x;
                if (x - state.start_x).abs() > 4.0 {
                    state.moved = true;
                }
                state.last_x = x;
                drag.set(Some(state));
                let current = camera.get_untracked();
                if current.k > 1.01 && drag.get_untracked().is_some_and(|d| d.moved) {
                    camera.set(clamp_camera(TimeCamera {
                        k: current.k,
                        tx: current.tx + dx,
                    }));
                    hovered.set(None);
                    return;
                }
            }

            let buckets = buckets_memo.get();
            let nodes = activity_nodes(&buckets, camera.get_untracked(), chart_top(&buckets));
            let nearest = nodes
                .iter()
                .filter(|node| {
                    node.sx >= PAD_L
                        && node.sx <= CHART_W - PAD_R
                        && node.sy >= PAD_T
                        && node.sy <= CHART_H - PAD_B
                })
                .min_by(|a, b| {
                    let da = (a.sx - x).hypot(a.sy - y);
                    let db = (b.sx - x).hypot(b.sy - y);
                    da.total_cmp(&db)
                })
                .filter(|node| (node.sx - x).hypot(node.sy - y) <= 26.0);
            hovered.set(nearest.map(|node| node.index));
        };

        let on_pointer_up = move |_event: web_sys::PointerEvent| drag.set(None);
        let on_dblclick = move |_event: web_sys::MouseEvent| camera.set(TimeCamera::default());


                if buckets.iter().all(|bucket| bucket.value == 0) {
                    return view! {
                        <EmptyState icon=IconKind::Statistics title="No activity yet" class="h-[280px] justify-center py-0">
                            "Your dictation rhythm will appear here."
                        </EmptyState>
                    }.into_any();
                }
                let top = chart_top(&buckets);
                let ticks = nice_ticks(buckets.iter().map(|bucket| bucket.value).max().unwrap_or(0));
                let nodes = activity_nodes(&buckets, camera.get(), top);
                let line = activity_path(&nodes);
                let area = if nodes.len() >= 2 {
                    let first = &nodes[0];
                    let last = &nodes[nodes.len() - 1];
                    format!(
                        "{line} L {:.1} {:.1} L {:.1} {:.1} Z",
                        last.sx,
                        CHART_H - PAD_B,
                        first.sx,
                        CHART_H - PAD_B
                    )
                } else {
                    String::new()
                };
                let hovered_node = hovered.get().and_then(|index| {
                    nodes.iter().find(|node| node.index == index).cloned()
                });
                let label_every = if period.get() == Period::Month { 7 } else { 1 };
                let len = buckets.len();
                view! {
                    <div
                        node_ref=chart_ref
                        on:wheel=on_wheel
                        on:pointerdown=on_pointer_down
                        on:pointermove=on_pointer_move
                        on:pointerup=on_pointer_up
                        on:pointercancel=move |_| drag.set(None)
                        on:pointerleave=move |_| {
                            drag.set(None);
                            hovered.set(None);
                        }
                        on:dblclick=on_dblclick
                        class="activity-chart-stage relative touch-none select-none overflow-visible rounded-control border border-line bg-surface-sunken"
                    >
                        <svg viewBox=format!("0 0 {CHART_W} {CHART_H}") class="pointer-events-none block h-auto w-full" role="img" aria-label="Words dictated over time">
                            <defs>
                                <clipPath id="activity-plot-clip">
                                    <rect x=PAD_L y=PAD_T width=INNER_W height=INNER_H />
                                </clipPath>
                                <linearGradient id="activity-area-fill" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stop-color="var(--accent)" stop-opacity="0.24" />
                                    <stop offset="100%" stop-color="var(--accent)" stop-opacity="0.01" />
                                </linearGradient>
                            </defs>
                            {ticks.iter().copied().map(|tick| {
                                let y = PAD_T + (1.0 - (tick as f64 / top).min(1.0)) * INNER_H;
                                view! {
                                    <g>
                                        <line x1=PAD_L y1=y x2=CHART_W - PAD_R y2=y stroke="var(--chart-grid)" stroke-width="1" />
                                        <text x=PAD_L - 9.0 y=y + 3.5 text-anchor="end" font-size="10" fill="var(--ink-muted)">{format_number(tick)}</text>
                                    </g>
                                }
                            }).collect_view()}
                            <g clip-path="url(#activity-plot-clip)">
                                <path d=area fill="url(#activity-area-fill)" />
                                <path d=line fill="none" stroke="var(--accent)" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" />
                                {nodes.iter().map(|node| {
                                    let active = hovered_node.as_ref().is_some_and(|hover| hover.index == node.index);
                                    view! {
                                        <circle cx=node.sx cy=node.sy r=if active { 5.5 } else { 3.2 } fill="var(--surface)" stroke="var(--accent)" stroke-width="1.8" />
                                    }
                                }).collect_view()}
                                {hovered_node.as_ref().map(|node| view! {
                                    <g>
                                        <line x1=node.sx y1=PAD_T x2=node.sx y2=CHART_H - PAD_B stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 4" stroke-opacity="0.65" />
                                        <line x1=PAD_L y1=node.sy x2=CHART_W - PAD_R y2=node.sy stroke="var(--accent)" stroke-width="1" stroke-dasharray="3 4" stroke-opacity="0.35" />
                                    </g>
                                })}
                            </g>
                            {nodes.iter().map(|node| {
                                let show = (len - 1 - node.index).is_multiple_of(label_every);
                                let visible = node.sx >= PAD_L && node.sx <= CHART_W - PAD_R;
                                (show && visible).then(|| view! {
                                    <text x=node.sx y=CHART_H - 12.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">{buckets[node.index].label.clone()}</text>
                                })
                            }).collect_view()}
                        </svg>
                        {hovered_node.map(|node| {
                            let bucket = &buckets[node.index];
                            let left = (node.sx / CHART_W * 100.0).clamp(8.0, 92.0);
                            let top = (node.sy / CHART_H * 100.0).clamp(8.0, 92.0);
                            view! {
                                <div
                                    class="activity-tooltip pointer-events-none absolute z-20 w-[210px] rounded-control border border-line bg-surface p-3 shadow-elevated"
                                    style=format!("left:{left}%;top:{top}%;transform:translate(-50%, calc(-100% - 14px));")
                                >
                                    <div class="type-caption text-ink-muted">{bucket.title.clone()}</div>
                                    <div class="mt-1 type-label text-ink tabular-nums">{format!("{} words", format_number(node.value))}</div>
                                    <div class="type-caption text-ink-secondary">{format!("{} {}", bucket.count, if bucket.count == 1 { "transcription" } else { "transcriptions" })}</div>
                                </div>
                            }
                        })}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

#[component]
pub fn StatisticsScreen() -> impl IntoView {
    let store = use_store();
    let period = RwSignal::new(Period::Week);
    let now = RwSignal::new(now_ms());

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
                            .map(|(value, label)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| period.set(value)
                                        class=move || format!(
                                            "flex-1 rounded-inner py-1.5 type-small font-medium transition-colors {}",
                                            if period.get() == value { "bg-surface text-ink shadow-card" } else { "text-ink-muted hover:text-ink" }
                                        )
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_any())
            />

            {move || {
                let (p, _, total_words, count, best, per_bucket, seconds) = summary();
                let period_word = if p == Period::Year { "month" } else { "day" };
                view! {
                    <div>
                        <div class="stats-grid grid grid-cols-4 gap-4">
                            <StatCard icon=IconKind::History tone=Tone::Brand label="Total words" value=format_number(total_words) />
                            <StatCard icon=IconKind::CalendarDays tone=Tone::Neutral label=format!("Average per {period_word}") value=format_number(per_bucket) />
                            <StatCard icon=IconKind::TrendingUp tone=Tone::Neutral label=format!("Best {period_word}") value=format_number(best.as_ref().map(|b| b.value).unwrap_or(0)) />
                            <StatCard icon=IconKind::Hash tone=Tone::Neutral label="Transcriptions" value=format_number(count) />
                        </div>

                        <Card padding="lg" class="mt-5 activity-card">
                            <div class="mb-5 flex items-start">
                                <div class="flex-1">
                                    <p class="type-overline text-ink-muted">"ACTIVITY RHYTHM"</p>
                                    <h2 class="type-section">"Words dictated"</h2>
                                    <p class="mt-0.5 type-small text-ink-secondary">"A calm, scalable view of your dictation practice."</p>
                                </div>
                                <div class="text-right">
                                    <div class="type-label tabular-nums">{format!("{} {}", format_number(count), if count == 1 { "transcription" } else { "transcriptions" })}</div>
                                    <div class="type-caption text-ink-muted tabular-nums">{format!("{} recorded", format_duration(seconds))}</div>
                                </div>
                            </div>
                            <ActivityChart period=Signal::derive(move || period.get()) now=Signal::derive(move || now.get()) />
                        </Card>

                        <div class="mt-5 grid grid-cols-3 gap-4">
                            <DetailCard icon=IconKind::Hash label="Average words per note" value=format_number(if count > 0 { ((total_words as f64) / (count as f64)).round() as usize } else { 0 }) />
                            <DetailCard icon=IconKind::Star label=format!("Most active {period_word}") value=best.filter(|b| b.value > 0).map(|b| b.title).unwrap_or_else(|| "Not yet".into()) />
                            <DetailCard icon=IconKind::Clock label="Time recorded" value=format_duration(seconds) />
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
