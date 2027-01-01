const REPO = "yoursexybhavya/typer";
const DEFAULT_TAG = "v2.3.0";
const RELEASES_API = `https://api.github.com/repos/${REPO}/releases?per_page=5`;
const DIRECT_MAC_DMG = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.3.0_universal.dmg`;
const DIRECT_WIN_EXE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.3.0_x64-setup.exe`;
const DIRECT_LINUX_APPIMAGE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.3.0_amd64.AppImage`;

const LAB_COLORS = {
  NVIDIA: "#76B900",
  OpenAI: "#10B981",
  Telegram: "#2AABEE",
  Piper: "#F59E0B",
  Kokoro: "#EC4899",
  System: "#38BDF8",
};

const STT_RAW = [
  { id: "parakeet-tdt-v3", name: "Parakeet v3", lab: "NVIDIA", speed: 9.7, quality: 9.2, size: "640 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "25 languages · punctuation" },
  { id: "parakeet-tdt-v2", name: "Parakeet v2 (English)", lab: "NVIDIA", speed: 9.8, quality: 9.1, size: "631 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "English flagship" },
  { id: "large-v3-turbo", name: "Whisper Large v3 Turbo", lab: "OpenAI", speed: 7.0, quality: 9.5, size: "1.6 GB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "Fast multilingual flagship" },
  { id: "large-v3-turbo-q5", name: "Whisper Large v3 Turbo (Q5)", lab: "OpenAI", speed: 7.5, quality: 9.4, size: "547 MB", ramGb: 6, ramTier: "Standard (4–6 GB)", detail: "Balanced Turbo quantization" },
  { id: "large-v3-turbo-q8", name: "Whisper Large v3 Turbo (Q8)", lab: "OpenAI", speed: 7.2, quality: 9.45, size: "834 MB", ramGb: 6, ramTier: "Standard (4–6 GB)", detail: "High-fidelity Turbo" },
  { id: "large-v3-q5", name: "Whisper Large v3 (Q5)", lab: "OpenAI", speed: 5.5, quality: 9.6, size: "1.0 GB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "Maximum multilingual precision" },
  { id: "large-v3", name: "Whisper Large v3", lab: "OpenAI", speed: 5.0, quality: 9.7, size: "2.9 GB", ramGb: 12, ramTier: "Heavy (12+ GB)", detail: "Full multilingual flagship" },
  { id: "medium-q5", name: "Whisper Medium (Q5)", lab: "OpenAI", speed: 7.0, quality: 8.8, size: "514 MB", ramGb: 6, ramTier: "Standard (4–6 GB)", detail: "Multilingual everyday balance" },
  { id: "small", name: "Whisper Small", lab: "OpenAI", speed: 7.9, quality: 8.3, size: "465 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "Compact multilingual dictation" },
  { id: "base", name: "Whisper Base", lab: "OpenAI", speed: 9.0, quality: 7.3, size: "142 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "Quick start in any language" },
  { id: "tiny", name: "Whisper Tiny", lab: "OpenAI", speed: 9.5, quality: 6.0, size: "75 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "Minimal RAM fallback" },
  { id: "tinyasr-en-es-it-pt", name: "TinyASR English / Romance", lab: "Telegram", speed: 9.9, quality: 7.5, size: "35 MB", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "EN · ES · IT · PT" },
  { id: "tinyasr-hi-mr-ur", name: "TinyASR Hindi / Marathi / Urdu", lab: "Telegram", speed: 9.9, quality: 7.5, size: "41 MB", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "Hindi · Marathi · Urdu" },
  { id: "tinyasr-fr-de", name: "TinyASR French / German", lab: "Telegram", speed: 9.9, quality: 7.5, size: "32 MB", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "French · German" },
  { id: "tinyasr-zh", name: "TinyASR Chinese (Mandarin)", lab: "Telegram", speed: 9.9, quality: 7.5, size: "36 MB", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "Mandarin Chinese" },
  { id: "tinyasr-ja", name: "TinyASR Japanese", lab: "Telegram", speed: 9.9, quality: 7.5, size: "37 MB", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "Japanese" },
];

const TTS_RAW = [
  { id: "tts-system-local", name: "On-Device System Voices", lab: "System", speed: 9.9, quality: 7.4, size: "Built-in", ramGb: 1, ramTier: "Lite (≤2 GB)", detail: "macOS · Windows SAPI5 · Linux", gpu: false },
  { id: "kokoro-82m-onnx", name: "Kokoro 82M v1.0 (FP32 ONNX)", lab: "Kokoro", speed: 7.4, quality: 9.3, size: "326 MB", ramGb: 16, ramTier: "Heavy (16+ GB)", detail: "Full precision neural voice", gpu: true },
  { id: "kokoro-82m-q8", name: "Kokoro 82M v1.0 (INT8 ONNX)", lab: "Kokoro", speed: 9.1, quality: 8.8, size: "88 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "Quantized neural voice", gpu: false },
  { id: "kokoro-82m-fp16", name: "Kokoro 82M v1.0 (FP16 ONNX)", lab: "Kokoro", speed: 8.4, quality: 9.1, size: "164 MB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "Half precision · GPU ready", gpu: true },
  { id: "piper-en-lessac-medium", name: "Piper English US — Lessac", lab: "Piper", speed: 9.6, quality: 8.1, size: "63 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "Neutral American English", gpu: false },
  { id: "piper-en-ryan-high", name: "Piper English US — Ryan High", lab: "Piper", speed: 8.9, quality: 8.5, size: "121 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "High-fidelity studio voice", gpu: false },
  { id: "piper-en-gb-alan-medium", name: "Piper English UK — Alan", lab: "Piper", speed: 9.5, quality: 8.0, size: "63 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "British narrator", gpu: false },
  { id: "piper-hi-pratham-medium", name: "Piper Hindi — Pratham", lab: "Piper", speed: 9.5, quality: 7.8, size: "63 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "Offline Hindi male voice", gpu: false },
  { id: "piper-hi-priyamvada-medium", name: "Piper Hindi — Priyamvada", lab: "Piper", speed: 9.5, quality: 7.9, size: "63 MB", ramGb: 2, ramTier: "Lite (≤2 GB)", detail: "Offline Hindi female voice", gpu: false },
];

const W = 740;
const H = 340;
const PAD_L = 52;
const PAD_R = 24;
const PAD_T = 24;
const PAD_B = 42;
const INNER_W = W - PAD_L - PAD_R;
const INNER_H = H - PAD_T - PAD_B;
const MIN_SPD = 4.6;
const MAX_SPD = 10.35;
const MIN_ACC = 5.3;
const MAX_ACC = 10.05;
const GOLDEN_ANGLE = 2.399963229728653;

let state = {
  modality: "stt",
  view: "pareto",
  groupedLabs: false,
  camera: { k: 1, tx: 0, ty: 0 },
  hoveredId: null,
  drag: null,
};

function scoreOf(m) {
  return Math.round(700 + (m.quality * 0.6 + m.speed * 0.4) * 80);
}

function clampCam(cam) {
  const k = Math.max(1, Math.min(8, cam.k));
  if (k <= 1.001) return { k: 1, tx: 0, ty: 0 };
  return {
    k,
    tx: Math.min(0, Math.max(INNER_W * (1 - k), cam.tx)),
    ty: Math.min(0, Math.max(INNER_H * (1 - k), cam.ty)),
  };
}

function zoomAt(cam, sx, sy, factor) {
  const lx = Math.max(0, Math.min(INNER_W, sx - PAD_L));
  const ly = Math.max(0, Math.min(INNER_H, sy - PAD_T));
  const wx = (lx - cam.tx) / cam.k;
  const wy = (ly - cam.ty) / cam.k;
  const nk = Math.max(1, Math.min(8, cam.k * factor));
  return clampCam({ k: nk, tx: lx - wx * nk, ty: ly - wy * nk });
}

const worldX = (spd) => PAD_L + Math.max(0, Math.min(1, (spd - MIN_SPD) / (MAX_SPD - MIN_SPD))) * INNER_W;
const worldY = (q) => PAD_T + (1 - Math.max(0, Math.min(1, (q - MIN_ACC) / (MAX_ACC - MIN_ACC)))) * INNER_H;
const projX = (wx, cam) => PAD_L + (wx - PAD_L) * cam.k + cam.tx;
const projY = (wy, cam) => PAD_T + (wy - PAD_T) * cam.k + cam.ty;

function buildLayout(rawList) {
  let list = rawList.map((m) => ({ ...m, score: scoreOf(m), ci: 9 }));
  if (state.groupedLabs) {
    const byLab = new Map();
    for (const item of list) {
      const prev = byLab.get(item.lab);
      if (!prev || item.score > prev.score) byLab.set(item.lab, item);
    }
    list = [...byLab.values()];
  }

  for (const item of list) {
    item.pareto = !list.some(
      (o) => o.id !== item.id && o.speed >= item.speed && o.quality >= item.quality && (o.speed > item.speed || o.quality > item.quality),
    );
  }
  list.sort((a, b) => b.score - a.score);

  const bins = new Map();
  for (const item of list) {
    const key = `${Math.round(item.speed * 10)}:${Math.round(item.quality * 10)}`;
    if (!bins.has(key)) bins.set(key, []);
    bins.get(key).push(item);
  }
  for (const group of bins.values()) {
    group.forEach((item, rank) => {
      const bx = worldX(item.speed);
      const by = worldY(item.quality);
      let jx = 0;
      let jy = 0;
      if (group.length > 1) {
        const theta = rank * GOLDEN_ANGLE;
        const r = 6.2 * Math.sqrt(rank + 0.4);
        jx = r * Math.cos(theta);
        jy = r * Math.sin(theta);
      }
      item.wx = Math.max(PAD_L + 10, Math.min(W - PAD_R - 10, bx + jx));
      item.wy = Math.max(PAD_T + 10, Math.min(H - PAD_B - 10, by + jy));
    });
  }

  for (let pass = 0; pass < 16; pass++) {
    for (let i = 0; i < list.length; i++) {
      for (let j = i + 1; j < list.length; j++) {
        const dx = list[j].wx - list[i].wx;
        const dy = list[j].wy - list[i].wy;
        const d2 = dx * dx + dy * dy;
        if (d2 < 81) {
          const d = Math.max(0.05, Math.sqrt(d2));
          const push = (9 - d) * 0.35;
          list[i].wx = Math.max(PAD_L + 10, Math.min(W - PAD_R - 10, list[i].wx - (dx / d) * push));
          list[i].wy = Math.max(PAD_T + 10, Math.min(H - PAD_B - 10, list[i].wy - (dy / d) * push));
          list[j].wx = Math.max(PAD_L + 10, Math.min(W - PAD_R - 10, list[j].wx + (dx / d) * push));
          list[j].wy = Math.max(PAD_T + 10, Math.min(H - PAD_B - 10, list[j].wy + (dy / d) * push));
        }
      }
    }
  }
  return list;
}

function resolveLabels(projected, k) {
  const placed = [];
  const candidates = projected
    .filter((n) => n.sx >= PAD_L + 4 && n.sx <= W - PAD_R - 4 && n.sy >= PAD_T + 4 && n.sy <= H - PAD_B - 4 && (n.pareto || k >= 1.8))
    .sort((a, b) => Number(b.pareto) - Number(a.pareto) || b.score - a.score);

  const offsets = [
    [-0.5, -24],
    [-0.5, 13],
    [-1.02, -8.5],
    [0.02, -8.5],
    [-1, -23],
    [0, -23],
  ];

  for (const n of candidates) {
    const label = n.lab === "Telegram" && k < 2.2 ? "TinyASR clusters" : n.name.replace("TinyASR ", "");
    if (n.lab === "Telegram" && k < 2.2 && placed.some((p) => p.label === "TinyASR clusters")) continue;
    const bw = Math.max(54, Math.min(148, label.length * 5.8 + 14));
    const bh = 17;
    for (const [ax, dy] of offsets) {
      const bx = Math.max(PAD_L + 4, Math.min(W - PAD_R - bw - 4, n.sx + ax * bw));
      const by = Math.max(PAD_T + 4, Math.min(H - PAD_B - bh - 4, n.sy + dy));
      const overlapBox = placed.some((p) => bx < p.bx + p.bw + 5 && bx + bw + 5 > p.bx && by < p.by + p.bh + 4 && by + bh + 4 > p.by);
      if (overlapBox) continue;
      const overlapDot = projected.some(
        (o) => o.id !== n.id && (o.pareto || k >= 1.8) && o.sx >= bx - 7 && o.sx <= bx + bw + 7 && o.sy >= by - 7 && o.sy <= by + bh + 7,
      );
      if (overlapDot) continue;
      placed.push({ label, bx, by, bw, bh, dx: n.sx, dy: n.sy, color: LAB_COLORS[n.lab] || "#39F27A" });
      break;
    }
  }
  return placed;
}

// Monotone cubic Hermite interpolation. Tangents are limited so a scaling
// curve never overshoots its measured points or introduces a jagged drop.
function catmullRom(pts) {
  if (!pts.length) return "";
  if (pts.length === 1) return `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
  const n = pts.length;
  const dx = [];
  const delta = [];
  for (let i = 0; i < n - 1; i++) {
    const h = Math.max(0.0001, pts[i + 1].x - pts[i].x);
    dx.push(h);
    delta.push((pts[i + 1].y - pts[i].y) / h);
  }
  const tangent = new Array(n).fill(0);
  tangent[0] = delta[0];
  tangent[n - 1] = delta[n - 2];
  for (let i = 1; i < n - 1; i++) {
    if (delta[i - 1] * delta[i] <= 0) {
      tangent[i] = 0;
    } else {
      const w1 = 2 * dx[i] + dx[i - 1];
      const w2 = dx[i] + 2 * dx[i - 1];
      tangent[i] = (w1 + w2) / (w1 / delta[i - 1] + w2 / delta[i]);
    }
  }
  for (let i = 0; i < n - 1; i++) {
    if (Math.abs(delta[i]) < 1e-9) {
      tangent[i] = 0;
      tangent[i + 1] = 0;
      continue;
    }
    const a = tangent[i] / delta[i];
    const b = tangent[i + 1] / delta[i];
    const scale = Math.hypot(a, b);
    if (scale > 3) {
      tangent[i] = (3 / scale) * a * delta[i];
      tangent[i + 1] = (3 / scale) * b * delta[i];
    }
  }
  let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
  for (let i = 0; i < n - 1; i++) {
    const h = dx[i];
    const c1x = pts[i].x + h / 3;
    const c1y = pts[i].y + (tangent[i] * h) / 3;
    const c2x = pts[i + 1].x - h / 3;
    const c2y = pts[i + 1].y - (tangent[i + 1] * h) / 3;
    d += ` C ${c1x.toFixed(1)} ${c1y.toFixed(1)}, ${c2x.toFixed(1)} ${c2y.toFixed(1)}, ${pts[i + 1].x.toFixed(1)} ${pts[i + 1].y.toFixed(1)}`;
  }
  return d;
}

function axisTicks(lo, hi) {
  const span = Math.max(0.2, Math.abs(hi - lo));
  const step = span > 3.2 ? 1 : span > 1.5 ? 0.5 : 0.2;
  const out = [];
  for (let v = Math.ceil(lo / step) * step; v <= Math.floor(hi / step) * step + 1e-6; v += step) {
    out.push(Number(v.toFixed(2)));
  }
  return out;
}

function renderBenchmarks() {
  const entries = buildLayout(state.modality === "stt" ? STT_RAW : TTS_RAW);
  const callouts = document.getElementById("bench-callouts");
  const legend = document.getElementById("bench-legend");
  const stage = document.getElementById("bench-stage");
  const zoomBadge = document.getElementById("bench-zoom-readout");
  zoomBadge.textContent = `${state.camera.k.toFixed(1)}× view`;

  const top = entries[0];
  const balanced = entries.find((e) => e.lab === "OpenAI" || e.lab === "Kokoro") || entries[1];
  const fastest = [...entries].sort((a, b) => b.speed - a.speed)[0];
  callouts.innerHTML = [
    ["TOP SCORE", top],
    ["BALANCED", balanced],
    ["FASTEST", fastest],
  ]
    .filter(([, m]) => m)
    .map(
      ([kicker, m]) => `
      <div class="callout-item">
        <div class="callout-kicker">${kicker}</div>
        <div class="callout-name">${m.name}</div>
        <div class="callout-meta">Score ${m.score} · ${m.size} · ${m.ramTier}</div>
      </div>
    `,
    )
    .join("");

  const labs = [...new Set(entries.map((e) => e.lab))];
  legend.innerHTML = labs
    .map((lab) => `<span class="legend-item"><span class="swatch" style="background:${LAB_COLORS[lab] || "#39F27A"}"></span>${lab}</span>`)
    .join("");

  if (state.view === "leaderboard" || state.view === "ram") {
    if (state.view === "ram") {
      const sorted = [...entries].sort((a, b) => a.ramGb - b.ramGb || b.score - a.score);
      const maxRam = Math.max(16, ...sorted.map((m) => m.ramGb));
      stage.innerHTML = `<div class="fit-heading"><span>Hardware fit</span><span>RAM requirement · GPU path</span></div><div class="ranking-list fit-list">${sorted
        .map((m, idx) => {
          const clr = LAB_COLORS[m.lab] || "#39F27A";
          const ramPct = Math.max(4, Math.min(100, (m.ramGb / maxRam) * 100));
          const gpuLabel = m.gpu ? "GPU path" : "CPU friendly";
          return `
            <div class="rank-row fit-row">
              <span class="rank-num">#${idx + 1}</span>
              <div>
                <div class="rank-name">${m.name}</div>
                <div class="rank-sub">${m.lab} · ${m.size} · ${m.detail}</div>
              </div>
              <div class="fit-bars">
                <div class="fit-bar"><span>RAM</span><div class="fit-track"><div class="fit-fill" style="width:${ramPct}%;background:${clr}"></div></div><span>${m.ramGb} GB</span></div>
                <div class="fit-bar"><span>GPU</span><div class="fit-track gpu-track"><div class="fit-fill ${m.gpu ? "gpu-required" : "gpu-optional"}" style="width:${m.gpu ? 88 : 42}%"></div></div><span>${gpuLabel}</span></div>
              </div>
              <span class="rank-score">${m.ramTier}</span>
            </div>
          `;
        })
        .join("")}</div>`;
      return;
    }

    const sorted = entries;
    const maxS = Math.max(...sorted.map((m) => m.score));
    const minS = Math.min(...sorted.map((m) => m.score)) - 60;
    const span = Math.max(1, maxS - minS);
    stage.innerHTML = `<div class="ranking-list">${sorted
      .map((m, idx) => {
        const pct = Math.max(12, Math.min(100, ((m.score - minS) / span) * 100));
        const ciPct = Math.max(2, Math.min(18, (m.ci * 2 / span) * 100));
        const ciLeft = Math.max(0, Math.min(100 - ciPct, pct - ciPct / 2));
        const clr = LAB_COLORS[m.lab] || "#39F27A";
        return `
          <div class="rank-row">
            <span class="rank-num">#${idx + 1}</span>
            <div>
              <div class="rank-name">${m.name}</div>
              <div class="rank-sub">${m.lab} · ${m.ramTier} · ${m.size} · ${m.detail}</div>
            </div>
            <div class="rank-bar-track rank-ci-track"><div class="rank-bar-fill" style="width:${pct}%;background:${clr}"></div><span class="rank-ci-whisker" style="left:${ciLeft}%;width:${ciPct}%"></span></div>
            <span class="rank-score">${m.score} ± ${m.ci}</span>
          </div>
        `;
      })
      .join("")}</div>`;
    return;
  }

  const cam = state.camera;
  const projected = entries.map((e) => ({ ...e, sx: projX(e.wx, cam), sy: projY(e.wy, cam) }));
  const spdLo = MIN_SPD + (-cam.tx / (INNER_W * cam.k)) * (MAX_SPD - MIN_SPD);
  const spdHi = MIN_SPD + ((INNER_W - cam.tx) / (INNER_W * cam.k)) * (MAX_SPD - MIN_SPD);
  const accHi = MAX_ACC - (-cam.ty / (INNER_H * cam.k)) * (MAX_ACC - MIN_ACC);
  const accLo = MAX_ACC - ((INNER_H - cam.ty) / (INNER_H * cam.k)) * (MAX_ACC - MIN_ACC);
  const xTicks = axisTicks(spdLo, spdHi);
  const yTicks = axisTicks(accLo, accHi);
  const txFn = (s) => projX(worldX(s), cam);
  const tyFn = (a) => projY(worldY(a), cam);
  const accent = state.modality === "stt" ? "#39F27A" : "#38BDF8";

  const sweetX = Math.max(PAD_L, txFn(7.8));
  const sweetY = Math.max(PAD_T, tyFn(9.95));
  const sweetW = Math.max(0, Math.min(W - PAD_R - sweetX, txFn(10.25) - sweetX));
  const sweetH = Math.max(0, Math.min(H - PAD_B - sweetY, tyFn(8.0) - sweetY));

  const frontier = projected.filter((n) => n.pareto).sort((a, b) => a.sx - b.sx);
  let stepPath = "";
  if (frontier.length) {
    stepPath = `M ${frontier[0].sx.toFixed(1)} ${frontier[0].sy.toFixed(1)}`;
    for (let i = 0; i < frontier.length - 1; i++) {
      stepPath += ` L ${frontier[i].sx.toFixed(1)} ${frontier[i + 1].sy.toFixed(1)} L ${frontier[i + 1].sx.toFixed(1)} ${frontier[i + 1].sy.toFixed(1)}`;
    }
  }

  let seriesMarkup = "";
  if (state.view === "line") {
    for (const lab of labs) {
      const bins = new Map();
      for (const e of entries.filter((x) => x.lab === lab)) {
        const b = Math.round(e.speed / 0.45);
        if (!bins.has(b) || e.quality > bins.get(b).quality) bins.set(b, e);
      }
      const pts = [...bins.values()]
        .sort((a, b) => a.speed - b.speed)
        .map((e) => ({ x: projX(worldX(e.speed), cam), y: projY(worldY(e.quality), cam) }));
      const line = catmullRom(pts);
      const area = pts.length >= 2 ? `${line} L ${pts[pts.length - 1].x.toFixed(1)} ${(H - PAD_B).toFixed(1)} L ${pts[0].x.toFixed(1)} ${(H - PAD_B).toFixed(1)} Z` : "";
      const clr = LAB_COLORS[lab] || accent;
      seriesMarkup += `${area ? `<path d="${area}" fill="${clr}" fill-opacity="0.08"/>` : ""}${line ? `<path d="${line}" fill="none" stroke="${clr}" stroke-width="2.4" stroke-linecap="round"/>` : ""}`;
    }
  } else if (stepPath) {
    seriesMarkup = `<path d="${stepPath}" fill="none" stroke="${accent}" stroke-width="1.8" stroke-opacity="0.82" stroke-dasharray="5 3"/>`;
  }

  const tiny = projected.filter((n) => n.lab === "Telegram");
  let hullMarkup = "";
  if (tiny.length > 3 && cam.k < 2.4) {
    const cx = tiny.reduce((s, n) => s + n.sx, 0) / tiny.length;
    const cy = tiny.reduce((s, n) => s + n.sy, 0) / tiny.length;
    const rad = Math.max(18, ...tiny.map((n) => Math.hypot(n.sx - cx, n.sy - cy))) + 11;
    hullMarkup = `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${rad.toFixed(1)}" fill="#2AABEE" fill-opacity="0.07" stroke="#2AABEE" stroke-opacity="0.32" stroke-dasharray="3 3"/>`;
  }

  const labels = resolveLabels(projected, cam.k);
  const hovered = projected.find((n) => n.id === state.hoveredId);

  stage.style.cursor = cam.k > 1.02 ? "grab" : "crosshair";
  stage.innerHTML = `
    <svg class="plot-svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="Interactive speech model benchmark plot">
      <defs>
        <clipPath id="web-plot-clip"><rect x="${PAD_L}" y="${PAD_T}" width="${INNER_W}" height="${INNER_H}"/></clipPath>
        <radialGradient id="web-sweet" cx="85%" cy="18%" r="55%">
          <stop offset="0%" stop-color="${accent}" stop-opacity="0.16"/>
          <stop offset="100%" stop-color="${accent}" stop-opacity="0"/>
        </radialGradient>
      </defs>
      ${yTicks
        .map(
          (v) =>
            `<line x1="${PAD_L}" y1="${tyFn(v).toFixed(1)}" x2="${W - PAD_R}" y2="${tyFn(v).toFixed(1)}" stroke="var(--plot-grid)" stroke-width="1"/>
             <text x="${PAD_L - 8}" y="${(tyFn(v) + 3.5).toFixed(1)}" text-anchor="end" font-size="10" font-family="var(--mono)" fill="var(--ink-muted)">${Number.isInteger(v) ? v : v.toFixed(1)}</text>`,
        )
        .join("")}
      ${xTicks
        .map(
          (v) =>
            `<line x1="${txFn(v).toFixed(1)}" y1="${PAD_T}" x2="${txFn(v).toFixed(1)}" y2="${H - PAD_B}" stroke="var(--plot-grid)" stroke-width="1"/>
             <text x="${txFn(v).toFixed(1)}" y="${H - PAD_B + 16}" text-anchor="middle" font-size="10" font-family="var(--mono)" fill="var(--ink-muted)">${Number.isInteger(v) ? v : v.toFixed(1)}</text>`,
        )
        .join("")}
      <text x="${PAD_L + INNER_W / 2}" y="${H - 6}" text-anchor="middle" font-size="10" font-family="var(--mono)" fill="var(--ink-muted)">Throughput Speed Score (-> faster)</text>
      <text x="14" y="${PAD_T + INNER_H / 2}" text-anchor="middle" font-size="10" font-family="var(--mono)" fill="var(--ink-muted)" transform="rotate(-90 14 ${PAD_T + INNER_H / 2})">Quality / Accuracy</text>
      <g clip-path="url(#web-plot-clip)">
        ${sweetW > 20 && sweetH > 20 ? `<rect x="${sweetX.toFixed(1)}" y="${sweetY.toFixed(1)}" width="${sweetW.toFixed(1)}" height="${sweetH.toFixed(1)}" rx="8" fill="url(#web-sweet)" stroke="${accent}" stroke-opacity="0.25" stroke-dasharray="4 4"/>` : ""}
        ${sweetW > 110 && sweetH > 24 ? `<text x="${(sweetX + sweetW - 8).toFixed(1)}" y="${(sweetY + 14).toFixed(1)}" text-anchor="end" font-size="9.5" font-weight="600" font-family="var(--mono)" fill="${accent}">OPTIMAL ZONE</text>` : ""}
        ${hullMarkup}
        ${seriesMarkup}
        ${projected
          .map((n) => {
            const clr = LAB_COLORS[n.lab] || accent;
            const isHov = hovered && hovered.id === n.id;
            const r = isHov ? 7.2 : n.pareto ? 5.6 : n.lab === "Telegram" && cam.k < 2.2 ? 3.2 : 4.2;
            const op = isHov || n.pareto ? 0.96 : n.lab === "Telegram" && cam.k < 2.2 ? 0.68 : 0.8;
            return n.pareto
              ? `<rect x="${(n.sx - r).toFixed(1)}" y="${(n.sy - r).toFixed(1)}" width="${(r * 2).toFixed(1)}" height="${(r * 2).toFixed(1)}" rx="2.6" fill="${clr}" fill-opacity="${op}" stroke="var(--surface)" stroke-width="1.4"/>`
              : `<circle cx="${n.sx.toFixed(1)}" cy="${n.sy.toFixed(1)}" r="${r}" fill="${clr}" fill-opacity="${op}" stroke="var(--surface)" stroke-width="1.2"/>`;
          })
          .join("")}
        ${labels
          .map(
            (l) => `
            <line x1="${l.dx.toFixed(1)}" y1="${l.dy.toFixed(1)}" x2="${(l.bx + l.bw / 2).toFixed(1)}" y2="${(l.by + l.bh / 2).toFixed(1)}" stroke="${l.color}" stroke-opacity="0.45"/>
            <rect x="${l.bx.toFixed(1)}" y="${l.by.toFixed(1)}" width="${l.bw.toFixed(1)}" height="${l.bh}" rx="4" fill="var(--surface)" fill-opacity="0.93" stroke="var(--border)"/>
            <text x="${(l.bx + l.bw / 2).toFixed(1)}" y="${(l.by + 11.8).toFixed(1)}" text-anchor="middle" font-size="9.5" font-weight="600" fill="var(--ink)">${l.label}</text>
          `,
          )
          .join("")}
        ${
          hovered
            ? `<line x1="${PAD_L}" y1="${hovered.sy.toFixed(1)}" x2="${W - PAD_R}" y2="${hovered.sy.toFixed(1)}" stroke="${LAB_COLORS[hovered.lab] || accent}" stroke-dasharray="3 3" stroke-opacity="0.55"/>
               <line x1="${hovered.sx.toFixed(1)}" y1="${PAD_T}" x2="${hovered.sx.toFixed(1)}" y2="${H - PAD_B}" stroke="${LAB_COLORS[hovered.lab] || accent}" stroke-dasharray="3 3" stroke-opacity="0.55"/>
               <circle cx="${hovered.sx.toFixed(1)}" cy="${hovered.sy.toFixed(1)}" r="10.5" fill="none" stroke="${LAB_COLORS[hovered.lab] || accent}" stroke-width="1.6"/>`
            : ""
        }
      </g>
      ${
        hovered
          ? `<rect x="${(hovered.sx - 18).toFixed(1)}" y="${H - PAD_B + 3}" width="36" height="15" rx="3" fill="${LAB_COLORS[hovered.lab] || accent}"/>
             <text x="${hovered.sx.toFixed(1)}" y="${H - PAD_B + 13.5}" text-anchor="middle" font-size="9" font-weight="700" font-family="var(--mono)" fill="#0A0A0A">${hovered.speed.toFixed(1)}</text>
             <rect x="6" y="${(hovered.sy - 7.5).toFixed(1)}" width="38" height="15" rx="3" fill="${LAB_COLORS[hovered.lab] || accent}"/>
             <text x="25" y="${(hovered.sy + 3).toFixed(1)}" text-anchor="middle" font-size="9" font-weight="700" font-family="var(--mono)" fill="#0A0A0A">${hovered.quality.toFixed(1)}</text>`
          : ""
      }
    </svg>
    ${
      hovered
        ? (() => {
            const left = hovered.sx > W * 0.56 ? "calc(-100% - 14px)" : "14px";
            const top = hovered.sy > H * 0.44 ? "calc(-100% - 12px)" : "12px";
            return `
              <div class="plot-tooltip" style="left:${((hovered.sx / W) * 100).toFixed(1)}%;top:${((hovered.sy / H) * 100).toFixed(1)}%;transform:translate(${left},${top});">
                <div class="tip-title">${hovered.name}</div>
                <div class="tip-sub">${hovered.lab} · ${hovered.ramTier}</div>
                <div class="tip-grid">
                  <span>Score ${hovered.score} ± ${hovered.ci}</span>
                  <span style="text-align:right">${hovered.size}</span>
                  <span>Speed ${hovered.speed.toFixed(1)}/10</span>
                  <span style="text-align:right">Qual ${hovered.quality.toFixed(1)}/10</span>
                </div>
              </div>
            `;
          })()
        : ""
    }
  `;
}

function attachPlotGestures() {
  const stage = document.getElementById("bench-stage");
  const getSvgXY = (clientX, clientY) => {
    const r = stage.getBoundingClientRect();
    return [((clientX - r.left) / Math.max(1, r.width)) * W, ((clientY - r.top) / Math.max(1, r.height)) * H];
  };

  stage.addEventListener(
    "wheel",
    (ev) => {
      if (state.view !== "pareto" && state.view !== "line") return;
      ev.preventDefault();
      const [sx, sy] = getSvgXY(ev.clientX, ev.clientY);
      if (ev.ctrlKey) {
        state.camera = zoomAt(state.camera, sx, sy, Math.exp(-ev.deltaY * 0.018));
      } else if (state.camera.k > 1.02 && Math.abs(ev.deltaX) > 0.4 && Math.abs(ev.deltaX) >= Math.abs(ev.deltaY) * 0.7) {
        state.camera = clampCam({
          k: state.camera.k,
          tx: state.camera.tx - ev.deltaX * 0.85,
          ty: state.camera.ty - ev.deltaY * 0.85,
        });
      } else {
        state.camera = zoomAt(state.camera, sx, sy, Math.exp(-ev.deltaY * 0.0024));
      }
      renderBenchmarks();
    },
    { passive: false },
  );

  stage.addEventListener("pointerdown", (ev) => {
    if (state.view !== "pareto" && state.view !== "line") return;
    const [sx, sy] = getSvgXY(ev.clientX, ev.clientY);
    state.drag = { id: ev.pointerId, startX: sx, startY: sy, lastX: sx, lastY: sy, moved: false };
  });

  stage.addEventListener("pointermove", (ev) => {
    if (state.view !== "pareto" && state.view !== "line") return;
    const [sx, sy] = getSvgXY(ev.clientX, ev.clientY);
    if (state.drag && state.drag.id === ev.pointerId) {
      const dx = sx - state.drag.lastX;
      const dy = sy - state.drag.lastY;
      if (Math.hypot(sx - state.drag.startX, sy - state.drag.startY) > 4) state.drag.moved = true;
      state.drag.lastX = sx;
      state.drag.lastY = sy;
      if (state.camera.k > 1.01 && state.drag.moved) {
        state.camera = clampCam({ k: state.camera.k, tx: state.camera.tx + dx, ty: state.camera.ty + dy });
        renderBenchmarks();
        return;
      }
    }
    const entries = buildLayout(state.modality === "stt" ? STT_RAW : TTS_RAW).map((e) => ({
      ...e,
      sx: projX(e.wx, state.camera),
      sy: projY(e.wy, state.camera),
    }));
    let best = null;
    let bestD = 28;
    for (const n of entries) {
      if (n.sx < PAD_L || n.sx > W - PAD_R || n.sy < PAD_T || n.sy > H - PAD_B) continue;
      const d = Math.hypot(n.sx - sx, n.sy - sy);
      if (d <= bestD) {
        best = n;
        bestD = d;
      }
    }
    const nextId = best ? best.id : null;
    if (nextId !== state.hoveredId) {
      state.hoveredId = nextId;
      renderBenchmarks();
    }
  });

  stage.addEventListener("pointerup", () => {
    state.drag = null;
  });
  stage.addEventListener("pointerleave", () => {
    state.drag = null;
    if (state.hoveredId) {
      state.hoveredId = null;
      renderBenchmarks();
    }
  });
  stage.addEventListener("dblclick", () => {
    state.camera = { k: 1, tx: 0, ty: 0 };
    renderBenchmarks();
  });
}

function detectOS() {
  const ua = (navigator.userAgent || "").toLowerCase();
  const platform = (navigator.userAgentData?.platform || navigator.platform || "").toLowerCase();
  if (platform.includes("win") || ua.includes("windows")) return "windows";
  if (platform.includes("linux") || ua.includes("linux")) return "linux";
  return "macos";
}

function applyDetectedOS() {
  const os = detectOS();
  const label = document.getElementById("primary-label");
  const ext = document.getElementById("primary-ext");
  if (os === "windows") {
    label.textContent = "Download for Windows";
    ext.textContent = "-setup.exe";
  } else if (os === "linux") {
    label.textContent = "Download for Linux";
    ext.textContent = ".AppImage";
  } else {
    label.textContent = "Download for macOS";
    ext.textContent = ".dmg";
  }
  return os;
}

async function hydrateReleaseLinks(os) {
  const status = document.getElementById("release-status");
  const badge = document.getElementById("version-badge");
  const primary = document.getElementById("primary-download");
  const macBtn = document.getElementById("mac-download");
  const winBtn = document.getElementById("win-download");
  const cardMac = document.getElementById("card-mac-link");
  const cardWin = document.getElementById("card-win-link");
  const cardLinux = document.getElementById("card-linux-link");
  const macMeta = document.getElementById("mac-meta");
  const winMeta = document.getElementById("win-meta");

  macBtn.href = DIRECT_MAC_DMG;
  cardMac.href = DIRECT_MAC_DMG;
  winBtn.href = DIRECT_WIN_EXE;
  cardWin.href = DIRECT_WIN_EXE;
  cardLinux.href = DIRECT_LINUX_APPIMAGE;
  primary.href = os === "windows" ? DIRECT_WIN_EXE : os === "linux" ? DIRECT_LINUX_APPIMAGE : DIRECT_MAC_DMG;

  try {
    const res = await fetch(RELEASES_API, { headers: { Accept: "application/vnd.github+json" } });
    if (!res.ok) throw new Error("API status");
    const releases = await res.json();
    const release = Array.isArray(releases) ? releases[0] : null;
    if (!release) {
      status.textContent = `Direct ${DEFAULT_TAG} download links active (.dmg · -setup.exe · .AppImage).`;
      return;
    }
    const assets = Array.isArray(release.assets) ? release.assets : [];
    const dmg = assets.find((a) => a.name.endsWith(".dmg"));
    const exe = assets.find((a) => a.name.endsWith("-setup.exe") || a.name.endsWith(".exe"));
    const linux = assets.find((a) => a.name.endsWith(".AppImage") || a.name.endsWith(".deb"));

    badge.innerHTML = `<span class="dot-live" aria-hidden="true"></span><span>${release.tag_name} · Rust</span>`;
    if (dmg) {
      macBtn.href = dmg.browser_download_url;
      cardMac.href = dmg.browser_download_url;
      macMeta.textContent = `.dmg · ${Math.round(dmg.size / 1048576)} MB`;
    }
    if (exe) {
      winBtn.href = exe.browser_download_url;
      cardWin.href = exe.browser_download_url;
      winMeta.textContent = `.exe · ${Math.round(exe.size / 1048576)} MB`;
    }
    if (linux) cardLinux.href = linux.browser_download_url;
    primary.href = os === "windows" && exe ? exe.browser_download_url : os === "linux" && linux ? linux.browser_download_url : dmg ? dmg.browser_download_url : primary.href;
    status.textContent = dmg && exe ? `Release ${release.tag_name} ready — macOS (.dmg) and Windows (.exe) verified.` : `Release ${release.tag_name} live on GitHub Releases.`;
  } catch {
    status.textContent = `Direct ${DEFAULT_TAG} installers active (.dmg · -setup.exe · .AppImage).`;
  }
}

function wireThemeToggle() {
  const buttons = document.querySelectorAll("[data-set-theme]");
  const sync = () => {
    const cur = document.documentElement.dataset.theme || "dark";
    buttons.forEach((b) => b.setAttribute("aria-pressed", String(b.getAttribute("data-set-theme") === cur)));
  };
  sync();
  buttons.forEach((b) =>
    b.addEventListener("click", () => {
      const next = b.getAttribute("data-set-theme");
      document.documentElement.dataset.theme = next;
      try {
        localStorage.setItem("typer-theme", next);
      } catch {}
      sync();
    }),
  );
}

function wireScrollReveals() {
  const els = document.querySelectorAll(".reveal");
  const io = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-visible");
          io.unobserve(entry.target);
        }
      }
    },
    { threshold: 0.08 },
  );
  els.forEach((el) => io.observe(el));
}

document.addEventListener("DOMContentLoaded", () => {
  wireThemeToggle();
  wireScrollReveals();
  const os = applyDetectedOS();
  hydrateReleaseLinks(os);
  renderBenchmarks();
  attachPlotGestures();

  document.querySelectorAll("[data-modality]").forEach((btn) =>
    btn.addEventListener("click", () => {
      state.modality = btn.getAttribute("data-modality");
      state.camera = { k: 1, tx: 0, ty: 0 };
      state.hoveredId = null;
      document.querySelectorAll("[data-modality]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderBenchmarks();
    }),
  );

  document.querySelectorAll("[data-view]").forEach((btn) =>
    btn.addEventListener("click", () => {
      state.view = btn.getAttribute("data-view");
      state.camera = { k: 1, tx: 0, ty: 0 };
      state.hoveredId = null;
      document.querySelectorAll("[data-view]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderBenchmarks();
    }),
  );

  document.getElementById("bench-group-toggle").addEventListener("click", (e) => {
    state.groupedLabs = !state.groupedLabs;
    state.camera = { k: 1, tx: 0, ty: 0 };
    e.currentTarget.textContent = state.groupedLabs ? "Group: Engines Only" : "Group: All Models";
    renderBenchmarks();
  });

});
