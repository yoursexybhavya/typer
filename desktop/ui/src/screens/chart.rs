use leptos::prelude::*;
use std::collections::BTreeMap;

use crate::format::{
    HardwareFit, assess_hardware_fit, format_languages, format_model_size, provider_name,
};
use crate::icons::{BrandKind, BrandLogo, brand_meta};
use crate::store::use_store;
use crate::types::{ModelStatus, TtsModelStatus};
use crate::ui::{Badge, Card};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareModality {
    SpeechToText,
    TextToSpeech,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareView {
    LineCurve,
    Rankings,
    Pareto,
    Bars,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareGrouping {
    Models,
    Labs,
}

#[derive(Clone, Copy, PartialEq)]
struct Camera {
    k: f64,
    tx: f64,
    ty: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            k: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }
}

#[derive(Clone, Copy)]
struct DragState {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    last_x: f64,
    last_y: f64,
    moved: bool,
}

#[derive(Clone, PartialEq)]
pub struct BenchmarkEntry {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub brand: BrandKind,
    pub score: u32,
    pub ci_half: u32,
    pub speed_score: f64,
    pub quality_score: f64,
    pub min_ram_gb: u32,
    pub size_mb: u32,
    pub requires_gpu: bool,
    pub metric_label: String,
    pub detail: String,
    pub cluster_tag: Option<&'static str>,
    pub pareto: bool,
    pub show_label: bool,
    /// Unzoomed world coordinates inside `[PAD_L..PLOT_W-PAD_R] x [PAD_T..PLOT_H-PAD_B]`.
    pub x: f64,
    pub y: f64,
    pub label_dy: f64,
}

#[derive(Clone)]
struct ProjectedNode {
    entry: BenchmarkEntry,
    sx: f64,
    sy: f64,
}

#[derive(Clone)]
struct PlacedLabel {
    text: String,
    dot_x: f64,
    dot_y: f64,
    box_x: f64,
    box_y: f64,
    box_w: f64,
    box_h: f64,
    color: &'static str,
}

const PLOT_W: f64 = 740.0;
const PLOT_H: f64 = 340.0;
const PAD_L: f64 = 52.0;
const PAD_R: f64 = 24.0;
const PAD_T: f64 = 24.0;
const PAD_B: f64 = 42.0;
const INNER_W: f64 = PLOT_W - PAD_L - PAD_R;
const INNER_H: f64 = PLOT_H - PAD_T - PAD_B;
const MIN_SPD: f64 = 4.6;
const MAX_SPD: f64 = 10.35;
const MIN_ACC: f64 = 5.3;
const MAX_ACC: f64 = 10.05;
const GOLDEN_ANGLE: f64 = 2.399963229728653;

fn clamp_camera(cam: Camera) -> Camera {
    let k = cam.k.clamp(1.0, 8.0);
    if k <= 1.001 {
        return Camera::default();
    }
    let min_tx = INNER_W * (1.0 - k);
    let min_ty = INNER_H * (1.0 - k);
    Camera {
        k,
        tx: cam.tx.clamp(min_tx, 0.0),
        ty: cam.ty.clamp(min_ty, 0.0),
    }
}

fn zoom_at(cam: Camera, svg_x: f64, svg_y: f64, factor: f64) -> Camera {
    let lx = (svg_x - PAD_L).clamp(0.0, INNER_W);
    let ly = (svg_y - PAD_T).clamp(0.0, INNER_H);
    let wx = (lx - cam.tx) / cam.k;
    let wy = (ly - cam.ty) / cam.k;
    let new_k = (cam.k * factor).clamp(1.0, 8.0);
    clamp_camera(Camera {
        k: new_k,
        tx: lx - wx * new_k,
        ty: ly - wy * new_k,
    })
}

fn to_svg_coords(el: &web_sys::HtmlDivElement, client_x: f64, client_y: f64) -> (f64, f64) {
    let rect = el.get_bounding_client_rect();
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    (
        ((client_x - rect.left()) / w) * PLOT_W,
        ((client_y - rect.top()) / h) * PLOT_H,
    )
}

fn world_x(speed: f64) -> f64 {
    let norm = ((speed - MIN_SPD) / (MAX_SPD - MIN_SPD)).clamp(0.0, 1.0);
    PAD_L + norm * INNER_W
}

fn world_y(quality: f64) -> f64 {
    let norm = ((quality - MIN_ACC) / (MAX_ACC - MIN_ACC)).clamp(0.0, 1.0);
    PAD_T + (1.0 - norm) * INNER_H
}

fn project_x(wx: f64, cam: Camera) -> f64 {
    PAD_L + (wx - PAD_L) * cam.k + cam.tx
}

fn project_y(wy: f64, cam: Camera) -> f64 {
    PAD_T + (wy - PAD_T) * cam.k + cam.ty
}

fn brand_hex(brand: BrandKind) -> &'static str {
    match brand {
        BrandKind::Nvidia => "#76B900",
        BrandKind::OpenAi => "#10B981",
        BrandKind::TinyAsr => "#2AABEE",
        BrandKind::Piper => "#F59E0B",
        BrandKind::Kokoro => "#EC4899",
        BrandKind::AppleSystem => "#38BDF8",
    }
}

fn tinyasr_region_tag(id: &str) -> &'static str {
    if id.contains("hi-") || id.contains("bn") || id.contains("ta") || id.contains("te") {
        "Indic & South Asia"
    } else if id.contains("zh")
        || id.contains("ja")
        || id.contains("ko")
        || id.contains("yue")
        || id.contains("vi")
        || id.contains("th")
        || id.contains("id")
        || id.contains("ms")
    {
        "East & SE Asia"
    } else if id.contains("ru")
        || id.contains("uk")
        || id.contains("pl")
        || id.contains("cs")
        || id.contains("bg")
        || id.contains("sr")
        || id.contains("hr")
    {
        "Slavic & Eastern EU"
    } else if id.contains("ar")
        || id.contains("fa")
        || id.contains("tr")
        || id.contains("he")
        || id.contains("sw")
        || id.contains("am")
    {
        "Middle East & Africa"
    } else {
        "European & Americas"
    }
}

fn benchmark_score(speed: f64, quality: f64) -> u32 {
    (700.0 + (quality * 0.60 + speed * 0.40) * 80.0).round() as u32
}

pub fn build_stt_benchmark_entries(
    models: &[ModelStatus],
    grouping: CompareGrouping,
) -> Vec<BenchmarkEntry> {
    let mut raw: Vec<BenchmarkEntry> = models
        .iter()
        .map(|m| {
            let clean = m
                .name
                .replace("Whisper ", "")
                .replace("TinyASR ", "")
                .replace(" (English)", " EN");
            let sz = format_model_size(if m.downloaded {
                m.size_mb
            } else {
                m.download_mb
            });
            let tag = (m.engine == EngineKind::TinyAsr).then(|| tinyasr_region_tag(&m.id));
            BenchmarkEntry {
                id: m.id.clone(),
                name: m.name.clone(),
                short_name: clean,
                brand: BrandKind::from(m.engine),
                score: benchmark_score(m.speed, m.accuracy),
                ci_half: if m.downloaded { 7 } else { 11 },
                speed_score: m.speed,
                quality_score: m.accuracy,
                min_ram_gb: m.min_ram_gb,
                size_mb: m.size_mb,
                requires_gpu: false,
                metric_label: sz,
                detail: format!(
                    "{} · {} GB RAM · {}",
                    provider_name(m.engine),
                    m.min_ram_gb,
                    format_languages(m.english_only, &m.languages)
                ),
                cluster_tag: tag,
                pareto: false,
                show_label: false,
                x: 0.0,
                y: 0.0,
                label_dy: -18.0,
            }
        })
        .collect();

    if grouping == CompareGrouping::Labs {
        raw = group_by_lab(raw);
    }
    finalize_plot_layout(raw)
}

pub fn build_tts_benchmark_entries(
    models: &[TtsModelStatus],
    grouping: CompareGrouping,
) -> Vec<BenchmarkEntry> {
    let mut raw: Vec<BenchmarkEntry> = models
        .iter()
        .map(|m| {
            let sz = if m.size_mb == 0 {
                "Built-in".to_string()
            } else {
                format_model_size(m.size_mb)
            };
            BenchmarkEntry {
                id: m.id.clone(),
                name: m.name.clone(),
                short_name: m
                    .name
                    .replace("Piper ", "")
                    .replace("Kokoro 82M v1.0 ", "Kokoro ")
                    .replace("English US — ", "")
                    .replace("English UK — ", "UK "),
                brand: BrandKind::from(m.engine),
                score: benchmark_score(m.speed, m.quality),
                ci_half: if m.downloaded { 7 } else { 12 },
                speed_score: m.speed,
                quality_score: m.quality,
                min_ram_gb: m.min_ram_gb,
                size_mb: m.size_mb,
                requires_gpu: m.requires_gpu,
                metric_label: sz,
                detail: format!("{} · {} GB RAM", m.language, m.min_ram_gb),
                cluster_tag: None,
                pareto: false,
                show_label: false,
                x: 0.0,
                y: 0.0,
                label_dy: -18.0,
            }
        })
        .collect();

    if grouping == CompareGrouping::Labs {
        raw = group_by_lab(raw);
    }
    finalize_plot_layout(raw)
}

use crate::types::EngineKind;

fn group_by_lab(entries: Vec<BenchmarkEntry>) -> Vec<BenchmarkEntry> {
    let mut best_by_lab: BTreeMap<&'static str, BenchmarkEntry> = BTreeMap::new();
    for entry in entries {
        let lab = brand_meta(entry.brand).0;
        if best_by_lab.get(lab).is_none_or(|p| entry.score > p.score) {
            let mut e = entry;
            e.short_name = lab.to_string();
            best_by_lab.insert(lab, e);
        }
    }
    best_by_lab.into_values().collect()
}

/// Deterministic golden-angle phyllotaxis spiral + pairwise separation so overlapping packs
/// (like the 38 TinyASR packs) arrange cleanly around their centroid instead of stacking invisibly.
fn finalize_plot_layout(mut entries: Vec<BenchmarkEntry>) -> Vec<BenchmarkEntry> {
    let snapshot = entries.clone();
    for entry in &mut entries {
        entry.pareto = !snapshot.iter().any(|other| {
            other.id != entry.id
                && other.speed_score >= entry.speed_score
                && other.quality_score >= entry.quality_score
                && (other.speed_score > entry.speed_score
                    || other.quality_score > entry.quality_score)
        });
    }

    entries.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));

    // Bin colliding coordinates and spread via golden-angle phyllotaxis spiral.
    let mut bins: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (idx, e) in entries.iter().enumerate() {
        let key = (
            (e.speed_score * 10.0).round() as u32,
            (e.quality_score * 10.0).round() as u32,
        );
        bins.entry(key).or_default().push(idx);
    }
    for indices in bins.values() {
        let count = indices.len();
        for (rank, &idx) in indices.iter().enumerate() {
            let e = &mut entries[idx];
            let bx = world_x(e.speed_score);
            let by = world_y(e.quality_score);
            let (jx, jy) = if count <= 1 {
                (0.0, 0.0)
            } else {
                let theta = (rank as f64) * GOLDEN_ANGLE;
                let r = 6.2 * ((rank as f64) + 0.4).sqrt();
                (r * theta.cos(), r * theta.sin())
            };
            e.x = (bx + jx).clamp(PAD_L + 10.0, PLOT_W - PAD_R - 10.0);
            e.y = (by + jy).clamp(PAD_T + 10.0, PLOT_H - PAD_B - 10.0);
        }
    }

    // Light 18-pass pairwise repulsion on close world nodes so markers stay cleanly legible.
    let n = entries.len();
    for _ in 0..18 {
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = entries[j].x - entries[i].x;
                let dy = entries[j].y - entries[i].y;
                let dist_sq = dx * dx + dy * dy;
                let min_d = 9.0;
                if dist_sq < min_d * min_d {
                    let dist = dist_sq.sqrt().max(0.01);
                    let push = (min_d - dist) * 0.35;
                    let ux = dx / dist;
                    let uy = dy / dist;
                    entries[i].x =
                        (entries[i].x - ux * push).clamp(PAD_L + 10.0, PLOT_W - PAD_R - 10.0);
                    entries[i].y =
                        (entries[i].y - uy * push).clamp(PAD_T + 10.0, PLOT_H - PAD_B - 10.0);
                    entries[j].x =
                        (entries[j].x + ux * push).clamp(PAD_L + 10.0, PLOT_W - PAD_R - 10.0);
                    entries[j].y =
                        (entries[j].y + uy * push).clamp(PAD_T + 10.0, PLOT_H - PAD_B - 10.0);
                }
            }
        }
    }

    // Mark default frontier label eligibility (one lead per unique engine + binned coordinate).
    let mut labeled_buckets: BTreeMap<(&'static str, u32, u32), bool> = BTreeMap::new();
    for entry in &mut entries {
        if !entry.pareto {
            continue;
        }
        let bkey = (
            brand_meta(entry.brand).0,
            (entry.speed_score * 10.0).round() as u32,
            (entry.quality_score * 10.0).round() as u32,
        );
        if labeled_buckets.insert(bkey, true).is_none() {
            entry.show_label = true;
        }
    }

    entries
}

/// Greedy screen-space AABB collision resolver for clean, non-overlapping label pills at any zoom level.
fn resolve_screen_labels(
    nodes: &[ProjectedNode],
    selected_id: &str,
    zoom_k: f64,
) -> Vec<PlacedLabel> {
    let mut candidates: Vec<&ProjectedNode> = nodes
        .iter()
        .filter(|n| {
            let inside = n.sx >= PAD_L + 4.0
                && n.sx <= PLOT_W - PAD_R - 4.0
                && n.sy >= PAD_T + 4.0
                && n.sy <= PLOT_H - PAD_B - 4.0;
            if !inside {
                return false;
            }
            n.entry.id == selected_id
                || n.entry.show_label
                || (zoom_k >= 1.8 && n.entry.brand != BrandKind::TinyAsr)
                || zoom_k >= 2.6
        })
        .collect();

    // Prioritize selected model, then Pareto frontier models, then higher scores.
    candidates.sort_by(|a, b| {
        let a_sel = a.entry.id == selected_id;
        let b_sel = b.entry.id == selected_id;
        b_sel
            .cmp(&a_sel)
            .then(b.entry.pareto.cmp(&a.entry.pareto))
            .then(b.entry.score.cmp(&a.entry.score))
    });

    let mut placed: Vec<PlacedLabel> = Vec::new();
    let box_h = 17.0;
    let offsets = [
        (-0.5, -24.0),
        (-0.5, 13.0),
        (-1.02, -8.5),
        (0.02, -8.5),
        (-1.0, -23.0),
        (0.0, -23.0),
        (-1.0, 12.0),
        (0.0, 12.0),
    ];

    for node in candidates {
        let text = if node.entry.brand == BrandKind::TinyAsr && zoom_k < 2.2 {
            if placed.iter().any(|p| p.text == "TinyASR packs") {
                continue;
            }
            "TinyASR packs".to_string()
        } else {
            node.entry.short_name.clone()
        };
        let box_w = (text.chars().count() as f64 * 5.7 + 14.0).clamp(48.0, 148.0);

        'slots: for &(ax, dy) in &offsets {
            let bx = (node.sx + ax * box_w).clamp(PAD_L + 4.0, PLOT_W - PAD_R - box_w - 4.0);
            let by = (node.sy + dy).clamp(PAD_T + 3.0, PLOT_H - PAD_B - box_h - 3.0);

            let overlaps_box = placed.iter().any(|p| {
                bx < p.box_x + p.box_w + 5.0
                    && bx + box_w + 5.0 > p.box_x
                    && by < p.box_y + p.box_h + 4.0
                    && by + box_h + 4.0 > p.box_y
            });
            if overlaps_box {
                continue 'slots;
            }
            // Also avoid covering any high-priority marker center.
            let covers_dot = nodes.iter().any(|other| {
                other.entry.id != node.entry.id
                    && (other.entry.pareto || zoom_k >= 1.8)
                    && other.sx >= bx - 7.0
                    && other.sx <= bx + box_w + 7.0
                    && other.sy >= by - 7.0
                    && other.sy <= by + box_h + 7.0
            });
            if covers_dot {
                continue 'slots;
            }

            placed.push(PlacedLabel {
                text,
                dot_x: node.sx,
                dot_y: node.sy,
                box_x: bx,
                box_y: by,
                box_w,
                box_h,
                color: brand_hex(node.entry.brand),
            });
            break;
        }
    }
    placed
}

/// Smooth Catmull-Rom spline in SVG path syntax (`M ... C ...`).
fn catmull_rom_svg_path(pts: &[(f64, f64)]) -> String {
    if pts.is_empty() {
        return String::new();
    }
    if pts.len() == 1 {
        return format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    }
    let mut d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    if pts.len() == 2 {
        let mid_x = (pts[0].0 + pts[1].0) * 0.5;
        d.push_str(&format!(
            " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            mid_x, pts[0].1, mid_x, pts[1].1, pts[1].0, pts[1].1
        ));
        return d;
    }
    let tension = 0.45;
    for i in 0..(pts.len() - 1) {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < pts.len() {
            pts[i + 2]
        } else {
            pts[pts.len() - 1]
        };
        let cp1x = p1.0 + (p2.0 - p0.0) * tension / 3.0;
        let cp1y = p1.1 + (p2.1 - p0.1) * tension / 3.0;
        let cp2x = p2.0 - (p3.0 - p1.0) * tension / 3.0;
        let cp2y = p2.1 - (p3.1 - p1.1) * tension / 3.0;
        d.push_str(&format!(
            " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            cp1x, cp1y, cp2x, cp2y, p2.0, p2.1
        ));
    }
    d
}

struct SmoothSeries {
    color: &'static str,
    line_d: String,
    area_d: String,
}

/// Samples clean upper-envelope points per `0.45`-wide speed bin so `Line Graph` stays smooth without sawtooth zigzags.
fn build_smooth_series(entries: &[BenchmarkEntry], cam: Camera) -> Vec<SmoothSeries> {
    let mut by_brand: BTreeMap<&'static str, (&'static str, Vec<&BenchmarkEntry>)> =
        BTreeMap::new();
    for e in entries {
        let lab = brand_meta(e.brand).0;
        by_brand
            .entry(lab)
            .or_insert_with(|| (brand_hex(e.brand), Vec::new()))
            .1
            .push(e);
    }

    let mut out = Vec::new();
    for (_lab, (color, list)) in by_brand {
        // Bucket by 0.45 speed steps so minor variant overlaps become one clean envelope curve.
        let mut bins: BTreeMap<i32, &BenchmarkEntry> = BTreeMap::new();
        for e in list {
            let bucket = (e.speed_score / 0.45).round() as i32;
            if bins
                .get(&bucket)
                .is_none_or(|p| e.quality_score > p.quality_score)
            {
                bins.insert(bucket, e);
            }
        }
        let mut reps: Vec<&BenchmarkEntry> = bins.into_values().collect();
        reps.sort_by(|a, b| a.speed_score.total_cmp(&b.speed_score));

        let raw_pts: Vec<(f64, f64)> = reps
            .iter()
            .map(|e| {
                (
                    project_x(world_x(e.speed_score), cam),
                    project_y(world_y(e.quality_score), cam),
                )
            })
            .collect();
        let line_d = catmull_rom_svg_path(&raw_pts);
        let area_d = if raw_pts.len() >= 2 {
            let first = raw_pts[0];
            let last = raw_pts[raw_pts.len() - 1];
            let floor_y = PLOT_H - PAD_B;
            format!(
                "{line_d} L {:.1} {:.1} L {:.1} {:.1} Z",
                last.0, floor_y, first.0, floor_y
            )
        } else {
            String::new()
        };
        out.push(SmoothSeries {
            color,
            line_d,
            area_d,
        });
    }
    out
}

fn axis_ticks(min_v: f64, max_v: f64) -> Vec<f64> {
    let span = (max_v - min_v).abs().max(0.2);
    let step = if span > 3.2 {
        1.0
    } else if span > 1.5 {
        0.5
    } else {
        0.2
    };
    let start = (min_v / step).ceil() as i32;
    let end = (max_v / step).floor() as i32;
    (start..=end).map(|i| (i as f64) * step).collect()
}

#[component]
pub fn ComparisonCard(
    modality: CompareModality,
    models: Signal<Vec<ModelStatus>>,
    tts_models: Signal<Vec<TtsModelStatus>>,
    selected_id: Signal<String>,
    on_select: Callback<String>,
) -> impl IntoView {
    let store = use_store();
    let view_mode = RwSignal::new(CompareView::Pareto);
    let grouping = RwSignal::new(CompareGrouping::Models);
    let hovered_id = RwSignal::new(None::<String>);
    let camera = RwSignal::new(Camera::default());
    let drag_state = RwSignal::new(None::<DragState>);
    let plot_ref = NodeRef::<leptos::html::Div>::new();

    let clip_id = if modality == CompareModality::SpeechToText {
        "typer-plot-clip-stt"
    } else {
        "typer-plot-clip-tts"
    };
    let glow_id = if modality == CompareModality::SpeechToText {
        "typer-optimal-glow-stt"
    } else {
        "typer-optimal-glow-tts"
    };

    let title = if modality == CompareModality::SpeechToText {
        "Speech-to-Text Benchmark & Scaling"
    } else {
        "Text-to-Speech Benchmark & Hardware Fit"
    };
    let pillar_tag = if modality == CompareModality::SpeechToText {
        "ARENA STYLE BENCHMARK · 63 LOCAL MODELS · PINCH / SCROLL TO ZOOM"
    } else {
        "VOICE SYNTHESIS · PIPER VITS · KOKORO ONNX · PINCH / SCROLL TO ZOOM"
    };

    let entries_memo = Memo::new(move |_| {
        let grp = grouping.get();
        match modality {
            CompareModality::SpeechToText => build_stt_benchmark_entries(&models.get(), grp),
            CompareModality::TextToSpeech => build_tts_benchmark_entries(&tts_models.get(), grp),
        }
    });

    // Reset zoom cleanly when switching modality tabs or grouping.
    Effect::new(move |_| {
        let _ = grouping.get();
        let _ = view_mode.get();
        camera.set(Camera::default());
        hovered_id.set(None);
    });

    view! {
        <Card padding="lg" class="mb-8">
            <div class="mb-4 flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p class="type-overline text-ink-muted">{pillar_tag}</p>
                    <div class="mt-1 flex flex-wrap items-center gap-2">
                        <h2 class="type-section">{title}</h2>
                        <Badge>{move || format!("{} models", entries_memo.get().len())}</Badge>
                    </div>
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <div class="inline-flex flex-wrap rounded-control border border-line bg-surface-sunken p-0.5">
                        {[
                            (CompareView::Pareto, "Pareto Scatter"),
                            (CompareView::LineCurve, "Line Graph"),
                            (CompareView::Rankings, "Leaderboard"),
                            (CompareView::Bars, "RAM & Fit"),
                        ]
                        .into_iter()
                        .map(|(v, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| view_mode.set(v)
                                    class=move || format!(
                                        "rounded-inner px-2.5 py-1.5 type-small font-medium transition-colors {}",
                                        if view_mode.get() == v { "bg-surface text-ink shadow-card" } else { "text-ink-muted hover:text-ink" }
                                    )
                                >
                                    {lbl}
                                </button>
                            }
                        })
                        .collect_view()}
                    </div>

                    <div class="inline-flex rounded-control border border-line bg-surface-sunken p-0.5">
                        {[(CompareGrouping::Models, "Models"), (CompareGrouping::Labs, "Engines")].into_iter().map(|(g, lbl)| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| grouping.set(g)
                                    class=move || format!(
                                        "rounded-inner px-2.5 py-1.5 type-small font-medium transition-colors {}",
                                        if grouping.get() == g { "bg-surface text-ink shadow-card" } else { "text-ink-muted hover:text-ink" }
                                    )
                                >
                                    {lbl}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>

            {move || {
                let entries = entries_memo.get();
                if entries.is_empty() {
                    return view! {
                        <div class="flex h-[220px] items-center justify-center rounded-control border border-dashed border-line type-small text-ink-muted">
                            "No models match the active filter."
                        </div>
                    }.into_any();
                }

                let frontier_leader = entries.first().cloned();
                let balanced_pick = entries
                    .iter()
                    .find(|e| e.brand == BrandKind::OpenAi || e.brand == BrandKind::Kokoro)
                    .or_else(|| entries.get(1))
                    .cloned();
                let efficient = entries
                    .iter()
                    .max_by(|a, b| a.speed_score.total_cmp(&b.speed_score))
                    .cloned();
                let callouts = [
                    ("TOP SCORE", frontier_leader),
                    ("BALANCED", balanced_pick),
                    ("FASTEST", efficient),
                ];

                let active_view = view_mode.get();
                let cam = camera.get();
                let sel_id = selected_id.get();
                let dev = store.device_report.get().map(|r| r.device);
                let device_ram = dev.as_ref().map(|d| d.ram_gb).unwrap_or(16).max(1);

                let projected: Vec<ProjectedNode> = entries
                    .iter()
                    .cloned()
                    .map(|e| ProjectedNode {
                        sx: project_x(e.x, cam),
                        sy: project_y(e.y, cam),
                        entry: e,
                    })
                    .collect();

                // Visible domain bounds for reactive ticks.
                let spd_lo = MIN_SPD + (-cam.tx / (INNER_W * cam.k)) * (MAX_SPD - MIN_SPD);
                let spd_hi =
                    MIN_SPD + ((INNER_W - cam.tx) / (INNER_W * cam.k)) * (MAX_SPD - MIN_SPD);
                let acc_hi = MAX_ACC - (-cam.ty / (INNER_H * cam.k)) * (MAX_ACC - MIN_ACC);
                let acc_lo =
                    MAX_ACC - ((INNER_H - cam.ty) / (INNER_H * cam.k)) * (MAX_ACC - MIN_ACC);
                let x_ticks = axis_ticks(spd_lo, spd_hi);
                let y_ticks = axis_ticks(acc_lo, acc_hi);

                let tick_to_x = |spd: f64| project_x(world_x(spd), cam);
                let tick_to_y = |acc: f64| project_y(world_y(acc), cam);

                // Stepped Pareto frontier polyline projected through active camera.
                let mut frontier_nodes: Vec<ProjectedNode> =
                    projected.iter().filter(|n| n.entry.pareto).cloned().collect();
                frontier_nodes.sort_by(|a, b| a.sx.total_cmp(&b.sx));
                let step_path = if frontier_nodes.is_empty() {
                    String::new()
                } else {
                    let mut d = format!("M {:.1} {:.1}", frontier_nodes[0].sx, frontier_nodes[0].sy);
                    for win in frontier_nodes.windows(2) {
                        d.push_str(&format!(
                            " L {:.1} {:.1} L {:.1} {:.1}",
                            win[0].sx, win[1].sy, win[1].sx, win[1].sy
                        ));
                    }
                    d
                };

                // Cluster hulls around grouped TinyASR nodes when k < 2.2.
                let tiny_nodes: Vec<&ProjectedNode> = projected
                    .iter()
                    .filter(|n| n.entry.brand == BrandKind::TinyAsr)
                    .collect();
                let tiny_hull = if tiny_nodes.len() > 3 && cam.k < 2.4 {
                    let count = tiny_nodes.len() as f64;
                    let cx = tiny_nodes.iter().map(|n| n.sx).sum::<f64>() / count;
                    let cy = tiny_nodes.iter().map(|n| n.sy).sum::<f64>() / count;
                    let rad = tiny_nodes
                        .iter()
                        .map(|n| ((n.sx - cx).powi(2) + (n.sy - cy).powi(2)).sqrt())
                        .fold(16.0_f64, f64::max)
                        + 12.0;
                    Some((cx, cy, rad))
                } else {
                    None
                };

                let placed_labels = resolve_screen_labels(&projected, &sel_id, cam.k);
                let hovered_node = hovered_id
                    .get()
                    .and_then(|hid| projected.iter().find(|n| n.entry.id == hid).cloned());

                // Build legend items uniquely from active entries.
                let mut seen_brands: Vec<BrandKind> = Vec::new();
                for e in &entries {
                    if !seen_brands.contains(&e.brand) {
                        seen_brands.push(e.brand);
                    }
                }

                // Gesture handlers for both Scatter & Line Graph plots (ZERO +/- buttons).
                let proj_for_move = projected.clone();
                let on_wheel = move |ev: web_sys::WheelEvent| {
                    ev.prevent_default();
                    let Some(el) = plot_ref.get() else { return };
                    let (svg_x, svg_y) = to_svg_coords(&el, ev.client_x() as f64, ev.client_y() as f64);
                    let cur = camera.get_untracked();
                    if ev.ctrl_key() {
                        let factor = (-ev.delta_y() * 0.018).exp();
                        camera.set(zoom_at(cur, svg_x, svg_y, factor));
                    } else if cur.k > 1.02
                        && ev.delta_x().abs() > 0.4
                        && ev.delta_x().abs() >= ev.delta_y().abs() * 0.7
                    {
                        camera.set(clamp_camera(Camera {
                            k: cur.k,
                            tx: cur.tx - ev.delta_x() * 0.85,
                            ty: cur.ty - ev.delta_y() * 0.85,
                        }));
                    } else {
                        let factor = (-ev.delta_y() * 0.0024).exp();
                        camera.set(zoom_at(cur, svg_x, svg_y, factor));
                    }
                };

                let on_pointer_down = move |ev: web_sys::PointerEvent| {
                    let Some(el) = plot_ref.get() else { return };
                    let (sx, sy) = to_svg_coords(&el, ev.client_x() as f64, ev.client_y() as f64);
                    drag_state.set(Some(DragState {
                        pointer_id: ev.pointer_id(),
                        start_x: sx,
                        start_y: sy,
                        last_x: sx,
                        last_y: sy,
                        moved: false,
                    }));
                };

                let on_pointer_move = move |ev: web_sys::PointerEvent| {
                    let Some(el) = plot_ref.get() else { return };
                    let (sx, sy) = to_svg_coords(&el, ev.client_x() as f64, ev.client_y() as f64);
                    if let Some(mut ds) = drag_state.get_untracked()
                        && ds.pointer_id == ev.pointer_id()
                    {
                        let dx = sx - ds.last_x;
                        let dy = sy - ds.last_y;
                        let travel = (sx - ds.start_x).hypot(sy - ds.start_y);
                        if travel > 4.0 {
                            ds.moved = true;
                        }
                        ds.last_x = sx;
                        ds.last_y = sy;
                        drag_state.set(Some(ds));
                        let cur = camera.get_untracked();
                        if cur.k > 1.01 && ds.moved {
                            camera.set(clamp_camera(Camera {
                                k: cur.k,
                                tx: cur.tx + dx,
                                ty: cur.ty + dy,
                            }));
                            return;
                        }
                    }

                    // 28px screen-space nearest-node crosshair snap.
                    if (PAD_L - 8.0..=PLOT_W - PAD_R + 8.0).contains(&sx)
                        && (PAD_T - 8.0..=PLOT_H - PAD_B + 8.0).contains(&sy)
                    {
                        let nearest = proj_for_move
                            .iter()
                            .filter(|n| {
                                n.sx >= PAD_L && n.sx <= PLOT_W - PAD_R && n.sy >= PAD_T && n.sy <= PLOT_H - PAD_B
                            })
                            .min_by(|a, b| {
                                let da = (a.sx - sx).hypot(a.sy - sy);
                                let db = (b.sx - sx).hypot(b.sy - sy);
                                da.total_cmp(&db)
                            })
                            .filter(|n| (n.sx - sx).hypot(n.sy - sy) <= 28.0);
                        hovered_id.set(nearest.map(|n| n.entry.id.clone()));
                    } else {
                        hovered_id.set(None);
                    }
                };

                let on_pointer_up = move |_ev: web_sys::PointerEvent| {
                    let was_click = drag_state.get_untracked().is_some_and(|d| !d.moved);
                    drag_state.set(None);
                    if was_click && let Some(hid) = hovered_id.get_untracked() {
                        on_select.run(hid);
                    }
                };

                let on_dblclick = move |_ev: web_sys::MouseEvent| {
                    camera.set(Camera::default());
                };

                let score_min = entries.iter().map(|e| e.score).min().unwrap_or(900).saturating_sub(60);
                let score_max = entries.iter().map(|e| e.score).max().unwrap_or(1500) + 30;
                let score_span = (score_max - score_min).max(1) as f64;
                let accent_stroke = if modality == CompareModality::SpeechToText {
                    "#4ADE80"
                } else {
                    "#38BDF8"
                };

                view! {
                    <div>
                        <div class="mb-5 grid grid-cols-1 gap-3 border-y border-line-subtle py-4 md:grid-cols-3">
                            {callouts.into_iter().map(|(kicker, item)| {
                                match item {
                                    Some(it) => view! {
                                        <button
                                            type="button"
                                            on:click=move |_| on_select.run(it.id.clone())
                                            class="flex flex-col items-start rounded-control px-2.5 py-1.5 text-left transition-colors hover:bg-hover/60"
                                        >
                                            <span class="type-overline text-ink-muted">{kicker}</span>
                                            <div class="mt-1.5 flex items-center gap-2">
                                                <BrandLogo brand=it.brand size=16 />
                                                <span class="truncate type-label">{it.name}</span>
                                            </div>
                                            <p class="mt-1 type-caption text-ink-secondary">
                                                {format!("Score {} · {} · {}", it.score, it.metric_label, it.detail)}
                                            </p>
                                        </button>
                                    }.into_any(),
                                    None => ().into_any(),
                                }
                            }).collect_view()}
                        </div>

                        {match active_view {
                            CompareView::Pareto | CompareView::LineCurve => {
                                let is_line = active_view == CompareView::LineCurve;
                                let smooth_series = if is_line {
                                    build_smooth_series(&entries, cam)
                                } else {
                                    Vec::new()
                                };
                                let sweet_x = tick_to_x(7.8).max(PAD_L);
                                let sweet_y = tick_to_y(9.95).max(PAD_T);
                                let sweet_w = (tick_to_x(10.25) - sweet_x).max(0.0).min(PLOT_W - PAD_R - sweet_x);
                                let sweet_h = (tick_to_y(8.0) - sweet_y).max(0.0).min(PLOT_H - PAD_B - sweet_y);

                                let mut pareto_ranked: Vec<BenchmarkEntry> =
                                    entries.iter().filter(|e| e.pareto).cloned().collect();
                                pareto_ranked.sort_by_key(|e| std::cmp::Reverse(e.score));
                                pareto_ranked.truncate(9);

                                view! {
                                    <div class=if is_line { "" } else { "grid grid-cols-1 gap-5 xl:grid-cols-[minmax(0,1.45fr)_272px]" }>
                                        <div>
                                            <div class="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                                                <div class="flex flex-wrap items-center gap-3.5">
                                                    {seen_brands.into_iter().map(|b| {
                                                        let label = brand_meta(b).0;
                                                        let hex = brand_hex(b);
                                                        view! {
                                                            <span class="inline-flex items-center gap-1.5 type-caption text-ink-secondary">
                                                                <span class="h-2.5 w-2.5 rounded-full" style=format!("background:{hex}") />
                                                                {label}
                                                            </span>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                                <button
                                                    type="button"
                                                    on:click=move |_| camera.set(Camera::default())
                                                    class=move || format!(
                                                        "rounded-full border border-line bg-surface-sunken px-2.5 py-0.5 font-mono text-[11px] tabular-nums transition-opacity {}",
                                                        if cam.k > 1.02 { "cursor-pointer text-ink opacity-100 hover:border-line-strong" } else { "pointer-events-none text-ink-muted opacity-75" }
                                                    )
                                                >
                                                    {format!("{:.1}× view", cam.k)}
                                                </button>
                                            </div>

                                            <div
                                                node_ref=plot_ref
                                                on:wheel=on_wheel
                                                on:pointerdown=on_pointer_down
                                                on:pointermove=on_pointer_move
                                                on:pointerup=on_pointer_up
                                                on:pointercancel=move |_| drag_state.set(None)
                                                on:pointerleave=move |_| {
                                                    drag_state.set(None);
                                                    hovered_id.set(None);
                                                }
                                                on:dblclick=on_dblclick
                                                class=move || format!(
                                                    "relative touch-none select-none overflow-hidden rounded-control border border-line bg-surface-sunken {}",
                                                    if cam.k > 1.02 { "cursor-grab active:cursor-grabbing" } else { "cursor-crosshair" }
                                                )
                                            >
                                                <svg viewBox=format!("0 0 {PLOT_W} {PLOT_H}") class="pointer-events-none block h-auto w-full">
                                                    <defs>
                                                        <clipPath id=clip_id>
                                                            <rect x=PAD_L y=PAD_T width=INNER_W height=INNER_H />
                                                        </clipPath>
                                                        <radialGradient id=glow_id cx="85%" cy="18%" r="55%">
                                                            <stop offset="0%" stop-color=accent_stroke stop-opacity="0.16" />
                                                            <stop offset="100%" stop-color=accent_stroke stop-opacity="0" />
                                                        </radialGradient>
                                                    </defs>

                                                    // Reactive Y gridlines & pinned axis numbers
                                                    {y_ticks.iter().map(|&acc| {
                                                        let y = tick_to_y(acc);
                                                        view! {
                                                            <g>
                                                                <line x1=PAD_L y1=y x2=PLOT_W - PAD_R y2=y stroke="var(--line-subtle)" stroke-width="1" />
                                                                <text x=PAD_L - 8.0 y=y + 3.5 text-anchor="end" font-size="10" fill="var(--ink-muted)">
                                                                    {if (acc - acc.round()).abs() < 0.05 { format!("{:.0}", acc) } else { format!("{:.1}", acc) }}
                                                                </text>
                                                            </g>
                                                        }
                                                    }).collect_view()}

                                                    // Reactive X gridlines & pinned axis numbers
                                                    {x_ticks.iter().map(|&spd| {
                                                        let x = tick_to_x(spd);
                                                        view! {
                                                            <g>
                                                                <line x1=x y1=PAD_T x2=x y2=PLOT_H - PAD_B stroke="var(--line-subtle)" stroke-width="1" />
                                                                <text x=x y=PLOT_H - PAD_B + 16.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">
                                                                    {if (spd - spd.round()).abs() < 0.05 { format!("{:.0}", spd) } else { format!("{:.1}", spd) }}
                                                                </text>
                                                            </g>
                                                        }
                                                    }).collect_view()}

                                                    <text x=PAD_L + INNER_W / 2.0 y=PLOT_H - 6.0 text-anchor="middle" font-size="10" fill="var(--ink-muted)">
                                                        "Speed / Throughput Score (→ faster)"
                                                    </text>
                                                    <text
                                                        x="14"
                                                        y=PAD_T + INNER_H / 2.0
                                                        text-anchor="middle"
                                                        font-size="10"
                                                        fill="var(--ink-muted)"
                                                        transform=format!("rotate(-90 14 {})", PAD_T + INNER_H / 2.0)
                                                    >
                                                        "Quality / Accuracy"
                                                    </text>

                                                    // Clipped world plot layer
                                                    <g clip-path=format!("url(#{clip_id})")>
                                                        {(sweet_w > 18.0 && sweet_h > 18.0).then(|| view! {
                                                            <g>
                                                                <rect
                                                                    x=sweet_x
                                                                    y=sweet_y
                                                                    width=sweet_w
                                                                    height=sweet_h
                                                                    rx="8"
                                                                    fill=format!("url(#{glow_id})")
                                                                    stroke=accent_stroke
                                                                    stroke-opacity="0.24"
                                                                    stroke-dasharray="4 4"
                                                                />
                                                                {(sweet_w > 115.0).then(|| view! {
                                                                    <text x=sweet_x + sweet_w - 8.0 y=sweet_y + 14.0 text-anchor="end" font-size="9.5" font-weight="600" fill=accent_stroke>
                                                                        "OPTIMAL ZONE"
                                                                    </text>
                                                                })}
                                                            </g>
                                                        })}

                                                        // Translucent cluster hull for grouped TinyASR packs
                                                        {tiny_hull.map(|(cx, cy, r)| view! {
                                                            <g>
                                                                <circle
                                                                    cx=cx
                                                                    cy=cy
                                                                    r=r
                                                                    fill="#2AABEE"
                                                                    fill-opacity="0.06"
                                                                    stroke="#2AABEE"
                                                                    stroke-opacity="0.28"
                                                                    stroke-dasharray="3 3"
                                                                />
                                                            </g>
                                                        })}

                                                        // Smooth family trajectory splines in Line Graph mode
                                                        {if is_line {
                                                            smooth_series.into_iter().map(|s| view! {
                                                                <g>
                                                                    {(!s.area_d.is_empty()).then(|| view! {
                                                                        <path d=s.area_d fill=s.color fill-opacity="0.07" />
                                                                    })}
                                                                    {(!s.line_d.is_empty()).then(|| view! {
                                                                        <path d=s.line_d fill="none" stroke=s.color stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" />
                                                                    })}
                                                                </g>
                                                            }).collect_view().into_any()
                                                        } else {
                                                            (!step_path.is_empty()).then(|| view! {
                                                                <path d=step_path fill="none" stroke=accent_stroke stroke-width="1.8" stroke-opacity="0.82" stroke-dasharray="5 3" />
                                                            }).into_any()
                                                        }}

                                                        // Screen-constant nodes (never distort on zoom)
                                                        {projected.iter().map(|n| {
                                                            let clr = brand_hex(n.entry.brand);
                                                            let is_sel = n.entry.id == sel_id;
                                                            let is_hov = hovered_node.as_ref().is_some_and(|h| h.entry.id == n.entry.id);
                                                            let r = if is_hov {
                                                                7.2
                                                            } else if is_sel || n.entry.pareto {
                                                                5.8
                                                            } else if n.entry.brand == BrandKind::TinyAsr && cam.k < 2.2 {
                                                                3.3
                                                            } else {
                                                                4.4
                                                            };
                                                            let opacity = if is_hov || is_sel || n.entry.pareto {
                                                                "0.96"
                                                            } else if n.entry.brand == BrandKind::TinyAsr && cam.k < 2.2 {
                                                                "0.68"
                                                            } else {
                                                                "0.78"
                                                            };
                                                            view! {
                                                                <g>
                                                                    {is_sel.then(|| view! {
                                                                        <circle cx=n.sx cy=n.sy r=r + 4.0 fill="none" stroke=clr stroke-width="1.5" stroke-opacity="0.7" />
                                                                    })}
                                                                    {if n.entry.pareto {
                                                                        view! {
                                                                            <rect
                                                                                x=n.sx - r
                                                                                y=n.sy - r
                                                                                width=r * 2.0
                                                                                height=r * 2.0
                                                                                rx="2.6"
                                                                                fill=clr
                                                                                fill-opacity=opacity
                                                                                stroke="var(--surface)"
                                                                                stroke-width="1.4"
                                                                            />
                                                                        }.into_any()
                                                                    } else {
                                                                        view! {
                                                                            <circle
                                                                                cx=n.sx
                                                                                cy=n.sy
                                                                                r=r
                                                                                fill=clr
                                                                                fill-opacity=opacity
                                                                                stroke="var(--surface)"
                                                                                stroke-width="1.2"
                                                                            />
                                                                        }.into_any()
                                                                    }}
                                                                </g>
                                                            }
                                                        }).collect_view()}

                                                        // Collision-free screen-space pills
                                                        {placed_labels.into_iter().map(|lbl| {
                                                            let cx = lbl.box_x + lbl.box_w * 0.5;
                                                            let cy = lbl.box_y + lbl.box_h * 0.5;
                                                            view! {
                                                                <g>
                                                                    <line x1=lbl.dot_x y1=lbl.dot_y x2=cx y2=cy stroke=lbl.color stroke-width="1" stroke-opacity="0.45" />
                                                                    <rect
                                                                        x=lbl.box_x
                                                                        y=lbl.box_y
                                                                        width=lbl.box_w
                                                                        height=lbl.box_h
                                                                        rx="4"
                                                                        fill="var(--surface)"
                                                                        fill-opacity="0.92"
                                                                        stroke="var(--line)"
                                                                        stroke-width="1"
                                                                    />
                                                                    <text
                                                                        x=cx
                                                                        y=lbl.box_y + 11.8
                                                                        text-anchor="middle"
                                                                        font-size="9.5"
                                                                        font-weight="600"
                                                                        fill="var(--ink)"
                                                                    >
                                                                        {lbl.text}
                                                                    </text>
                                                                </g>
                                                            }
                                                        }).collect_view()}

                                                        // Interactive hover crosshair + focus halo
                                                        {hovered_node.as_ref().map(|h| {
                                                            let clr = brand_hex(h.entry.brand);
                                                            view! {
                                                                <g>
                                                                    <line x1=PAD_L y1=h.sy x2=PLOT_W - PAD_R y2=h.sy stroke=clr stroke-width="1" stroke-opacity="0.55" stroke-dasharray="3 3" />
                                                                    <line x1=h.sx y1=PAD_T x2=h.sx y2=PLOT_H - PAD_B stroke=clr stroke-width="1" stroke-opacity="0.55" stroke-dasharray="3 3" />
                                                                    <circle cx=h.sx cy=h.sy r="10.5" fill="none" stroke=clr stroke-width="1.6" stroke-opacity="0.85" />
                                                                </g>
                                                            }
                                                        })}
                                                    </g>

                                                    // Axis-intersection value chips on crosshair hover
                                                    {hovered_node.as_ref().map(|h| {
                                                        let clr = brand_hex(h.entry.brand);
                                                        view! {
                                                            <g>
                                                                <rect x=h.sx - 18.0 y=PLOT_H - PAD_B + 3.0 width="36" height="15" rx="3" fill=clr />
                                                                <text x=h.sx y=PLOT_H - PAD_B + 13.5 text-anchor="middle" font-size="9" font-weight="700" fill="#0A0A0A">
                                                                    {format!("{:.1}", h.entry.speed_score)}
                                                                </text>
                                                                <rect x="6" y=h.sy - 7.5 width="38" height="15" rx="3" fill=clr />
                                                                <text x="25" y=h.sy + 3.0 text-anchor="middle" font-size="9" font-weight="700" fill="#0A0A0A">
                                                                    {format!("{:.1}", h.entry.quality_score)}
                                                                </text>
                                                            </g>
                                                        }
                                                    })}
                                                </svg>

                                                // Non-clipping smart quadrant tooltip overlay
                                                {hovered_node.as_ref().map(|h| {
                                                    let fit = assess_hardware_fit(dev.as_ref(), h.entry.min_ram_gb, h.entry.size_mb, h.entry.requires_gpu);
                                                    let fit_txt = match fit {
                                                        HardwareFit::Compatible => format!("Fits {} GB RAM", device_ram),
                                                        HardwareFit::TooHeavy(_) => format!("Needs {} GB RAM", h.entry.min_ram_gb),
                                                    };
                                                    let place_left = h.sx > PLOT_W * 0.56;
                                                    let place_above = h.sy > PLOT_H * 0.44;
                                                    let left_pct = (h.sx / PLOT_W) * 100.0;
                                                    let top_pct = (h.sy / PLOT_H) * 100.0;
                                                    let style = format!(
                                                        "left:{:.1}%; top:{:.1}%; transform:translate({}, {});",
                                                        left_pct,
                                                        top_pct,
                                                        if place_left { "calc(-100% - 14px)" } else { "14px" },
                                                        if place_above { "calc(-100% - 12px)" } else { "12px" },
                                                    );
                                                    view! {
                                                        <div
                                                            style=style
                                                            class="pointer-events-none absolute z-20 w-[248px] rounded-control border border-line bg-surface/95 p-3 shadow-card backdrop-blur-md"
                                                        >
                                                            <div class="flex items-center gap-2">
                                                                <BrandLogo brand=h.entry.brand size=15 />
                                                                <span class="truncate type-small font-semibold text-ink">{h.entry.name.clone()}</span>
                                                            </div>
                                                            <div class="mt-2 grid grid-cols-[1.35fr_0.65fr] gap-1.5 whitespace-nowrap font-mono text-[11px] tabular-nums text-ink-secondary">
                                                                <span>{format!("Score {} ± {}", h.entry.score, h.entry.ci_half)}</span>
                                                                <span class="text-right">{h.entry.metric_label.clone()}</span>
                                                                <span>{format!("Speed {:.1}/10", h.entry.speed_score)}</span>
                                                                <span class="text-right">{format!("Qual {:.1}/10", h.entry.quality_score)}</span>
                                                            </div>
                                                            <div class="mt-2 flex items-center justify-between border-t border-line-subtle pt-1.5 text-[10.5px] text-ink-muted">
                                                                <span>{fit_txt}</span>
                                                                <span>"Click to jump"</span>
                                                            </div>
                                                        </div>
                                                    }
                                                })}
                                            </div>

                                            <div class="mt-2 flex flex-wrap items-center justify-between gap-2 type-caption text-ink-muted">
                                                <span>
                                                    {if is_line {
                                                        "Upper-envelope scaling trajectories across engines. Hover points for live metrics."
                                                    } else {
                                                        "Stepped line marks Pareto-optimal models. Colliding language packs separate cleanly on zoom."
                                                    }}
                                                </span>
                                                <span class="font-mono text-[11px]">
                                                    "Pinch / scroll to zoom · Drag to pan · Double-click reset"
                                                </span>
                                            </div>
                                        </div>

                                        {(!is_line).then(|| view! {
                                            <div class="flex flex-col rounded-control border border-line bg-surface-sunken p-4">
                                                <div class="mb-3 flex items-center justify-between">
                                                    <span class="type-label">"Pareto Frontier"</span>
                                                    <span class="type-caption text-ink-muted">"Score · Size"</span>
                                                </div>
                                                <div class="divide-y divide-line-subtle">
                                                    {pareto_ranked.into_iter().enumerate().map(|(idx, f)| {
                                                        let fid = f.id.clone();
                                                        let fid_hov = f.id.clone();
                                                        let fid_leave = f.id.clone();
                                                        view! {
                                                            <button
                                                                type="button"
                                                                on:mouseenter=move |_| hovered_id.set(Some(fid_hov.clone()))
                                                                on:mouseleave=move |_| hovered_id.update(|c| {
                                                                    if c.as_deref() == Some(fid_leave.as_str()) {
                                                                        *c = None;
                                                                    }
                                                                })
                                                                on:click=move |_| on_select.run(fid.clone())
                                                                class="flex w-full items-center justify-between gap-2 py-2.5 text-left transition-colors hover:bg-hover/60"
                                                            >
                                                                <div class="flex min-w-0 items-center gap-2">
                                                                    <span class="w-4 type-caption tabular-nums text-ink-muted">{idx + 1}</span>
                                                                    <BrandLogo brand=f.brand size=14 />
                                                                    <span class="truncate type-small font-medium">{f.short_name}</span>
                                                                </div>
                                                                <span class="shrink-0 font-mono text-[11px] tabular-nums text-ink-secondary">
                                                                    {format!("{} · {}", f.score, f.metric_label)}
                                                                </span>
                                                            </button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        })}
                                    </div>
                                }.into_any()
                            }
                            CompareView::Rankings => {
                                let ranked = entries.clone();
                                view! {
                                    <div>
                                        <div class="max-h-[400px] divide-y divide-line-subtle overflow-y-auto rounded-control border border-line bg-surface-sunken px-3">
                                            {ranked.into_iter().enumerate().map(|(idx, e)| {
                                                let id_click = e.id.clone();
                                                let pct = ((e.score - score_min) as f64 / score_span * 100.0).clamp(10.0, 100.0);
                                                let ci_w = ((e.ci_half as f64 * 2.0 / score_span) * 100.0).clamp(2.0, 14.0);
                                                let clr = brand_hex(e.brand);
                                                let rank_cls = match idx {
                                                    0 => "border-[#FACC15]/40 bg-[#FACC15]/15 text-[#FACC15]",
                                                    1 => "border-line-strong bg-surface text-ink",
                                                    2 => "border-[#F59E0B]/40 bg-[#F59E0B]/15 text-[#F59E0B]",
                                                    _ => "border-transparent text-ink-muted",
                                                };
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| on_select.run(id_click.clone())
                                                        class="grid w-full grid-cols-[34px_minmax(150px,1.4fr)_minmax(120px,1fr)_82px] items-center gap-3 py-2.5 text-left transition-colors hover:bg-hover/70"
                                                    >
                                                        <span class=format!("inline-flex h-6 w-7 items-center justify-center rounded-full border font-mono text-[11px] font-semibold tabular-nums {rank_cls}")>
                                                            {format!("#{}", idx + 1)}
                                                        </span>
                                                        <div class="flex min-w-0 items-center gap-2.5">
                                                            <BrandLogo brand=e.brand size=16 />
                                                            <div class="min-w-0">
                                                                <div class="truncate type-small font-medium text-ink">{e.name}</div>
                                                                <div class="truncate type-caption text-ink-muted">{e.detail}</div>
                                                            </div>
                                                        </div>
                                                        <div class="relative flex h-3 items-center rounded-full bg-hover/90 px-0.5">
                                                            <div
                                                                class="h-2 rounded-full"
                                                                style=format!("width:{pct:.1}%; background:{clr}; opacity:0.88;")
                                                            />
                                                            <div
                                                                class="absolute h-3 border-x border-ink/70"
                                                                style=format!("left:{:.1}%; width:{ci_w:.1}%;", (pct - ci_w * 0.5).clamp(2.0, 92.0))
                                                            />
                                                        </div>
                                                        <span class="text-right font-mono text-[12px] font-semibold tabular-nums text-ink">
                                                            {format!("{} ± {}", e.score, e.ci_half)}
                                                        </span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                        <p class="mt-2 type-caption text-ink-muted">
                                            "Arena-style horizontal composite leaderboard with 95% variance whiskers. Click any model to inspect or download."
                                        </p>
                                    </div>
                                }.into_any()
                            }
                            CompareView::Bars => {
                                let bar_list = entries;
                                view! {
                                    <div class="max-h-[400px] space-y-2 overflow-y-auto pr-1">
                                        {bar_list.into_iter().map(|e| {
                                            let id = e.id.clone();
                                            let ram_pct = ((e.min_ram_gb as f64 / device_ram as f64) * 100.0).clamp(6.0, 100.0);
                                            let over_ram = e.min_ram_gb > device_ram;
                                            let clr = brand_hex(e.brand);
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| on_select.run(id.clone())
                                                    class="grid w-full grid-cols-[minmax(150px,1.25fr)_1fr_1fr_92px] items-center gap-3 rounded-control px-2.5 py-1.5 text-left transition-colors hover:bg-hover"
                                                >
                                                    <div class="flex min-w-0 items-center gap-2">
                                                        <BrandLogo brand=e.brand size=14 />
                                                        <span class="truncate type-small font-medium">{e.name}</span>
                                                    </div>
                                                    <div class="flex items-center gap-2">
                                                        <div class="h-2 flex-1 overflow-hidden rounded-full bg-hover">
                                                            <div class="h-full rounded-full" style=format!("width:{}%; background:{clr};", e.speed_score * 10.0) />
                                                        </div>
                                                        <span class="w-7 text-right font-mono text-[11px] tabular-nums text-ink-muted">{format!("{:.1}", e.speed_score)}</span>
                                                    </div>
                                                    <div class="flex items-center gap-2">
                                                        <div class="h-2 flex-1 overflow-hidden rounded-full bg-hover">
                                                            <div
                                                                class=format!("h-full rounded-full {}", if over_ram { "bg-danger" } else { "bg-ink" })
                                                                style=format!("width:{ram_pct:.1}%")
                                                            />
                                                        </div>
                                                        <span class="w-12 text-right font-mono text-[11px] tabular-nums text-ink-muted">{format!("{} GB", e.min_ram_gb)}</span>
                                                    </div>
                                                    <span class="text-right font-mono text-[11px] tabular-nums text-ink-secondary">{e.metric_label}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                }.into_any()
            }}
        </Card>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Accelerator;

    fn stub(id: &str, name: &str, engine: EngineKind, spd: f64, acc: f64, mb: u32) -> ModelStatus {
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
            downloaded: false,
            downloading: false,
        }
    }

    #[test]
    fn phyllotaxis_separates_colliding_tinyasr_points_and_solves_labels() {
        let mut models = vec![
            stub("p3", "Parakeet v3", EngineKind::Parakeet, 9.7, 9.2, 640),
            stub("wb", "Whisper Base", EngineKind::Whisper, 9.0, 7.3, 142),
        ];
        for i in 0..16 {
            models.push(stub(
                &format!("tinyasr-lang-{i}"),
                &format!("TinyASR Lang {i}"),
                EngineKind::TinyAsr,
                9.9,
                7.5,
                38,
            ));
        }
        let entries = build_stt_benchmark_entries(&models, CompareGrouping::Models);
        assert_eq!(entries.len(), 18);
        assert_eq!(entries.iter().filter(|e| e.show_label).count(), 2);

        // Verify phyllotaxis spread separates TinyASR world coordinates cleanly.
        let tiny_coords: Vec<(f64, f64)> = entries
            .iter()
            .filter(|e| e.brand == BrandKind::TinyAsr)
            .map(|e| (e.x, e.y))
            .collect();
        for i in 0..tiny_coords.len() {
            for j in (i + 1)..tiny_coords.len() {
                let d = (tiny_coords[i].0 - tiny_coords[j].0)
                    .hypot(tiny_coords[i].1 - tiny_coords[j].1);
                assert!(d >= 7.5, "TinyASR nodes overlapped: {d}");
            }
        }

        // Verify screen-space label AABB solver guarantees zero label overlaps.
        let cam = Camera {
            k: 2.5,
            tx: -300.0,
            ty: -80.0,
        };
        let projected: Vec<ProjectedNode> = entries
            .iter()
            .cloned()
            .map(|e| ProjectedNode {
                sx: project_x(e.x, cam),
                sy: project_y(e.y, cam),
                entry: e,
            })
            .collect();
        let placed = resolve_screen_labels(&projected, "p3", cam.k);
        for i in 0..placed.len() {
            for j in (i + 1)..placed.len() {
                let a = &placed[i];
                let b = &placed[j];
                let overlap = a.box_x < b.box_x + b.box_w
                    && a.box_x + a.box_w > b.box_x
                    && a.box_y < b.box_y + b.box_h
                    && a.box_y + a.box_h > b.box_y;
                assert!(
                    !overlap,
                    "placed labels overlapped: {} vs {}",
                    a.text, b.text
                );
            }
        }
    }
}
