const REPO = "yoursexybhavya/typer";
const DEFAULT_TAG = "v2.1.0";
const RELEASES_API = `https://api.github.com/repos/${REPO}/releases?per_page=5`;
const DIRECT_MAC_DMG = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.1.0_universal.dmg`;
const DIRECT_WIN_EXE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.1.0_x64-setup.exe`;
const DIRECT_LINUX_APPIMAGE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.1.0_amd64.AppImage`;

const LAB_COLORS = {
  NVIDIA: "#76b900",
  OpenAI: "#e5e7eb",
  Telegram: "#26a5e4",
  Piper: "#22c55e",
  Kokoro: "#a855f7",
  System: "#38bdf8",
};

const STT_MODELS = [
  { id: "parakeet-tdt-v3", name: "Parakeet v3", lab: "NVIDIA", speed: 9.7, quality: 9.2, size: "640 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "NVIDIA · 25 languages · Top Sweet Spot", pareto: true, dx: -11, dy: -11, anchor: "end" },
  { id: "parakeet-tdt-v2", name: "Parakeet v2 EN", lab: "NVIDIA", speed: 9.8, quality: 9.1, size: "631 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "NVIDIA · English flagship", pareto: true, dx: -11, dy: 16, anchor: "end" },
  { id: "large-v3-turbo-q5", name: "Whisper Turbo Q5", lab: "OpenAI", speed: 7.5, quality: 9.4, size: "547 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "OpenAI · 99 languages", pareto: false, dx: 0, dy: 18, anchor: "middle" },
  { id: "large-v3-turbo", name: "Whisper Turbo", lab: "OpenAI", speed: 7.0, quality: 9.5, size: "1.6 GB", ramGb: 6, ramTier: "Standard (4–6 GB)", detail: "OpenAI · 99 languages", pareto: true, dx: 0, dy: -14, anchor: "middle" },
  { id: "large-v3-q5", name: "Whisper Large v3 Q5", lab: "OpenAI", speed: 5.5, quality: 9.6, size: "1.0 GB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "OpenAI · 99 languages", pareto: true, dx: 10, dy: 17, anchor: "start" },
  { id: "large-v3", name: "Whisper Large v3", lab: "OpenAI", speed: 5.0, quality: 9.7, size: "2.9 GB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "OpenAI · Highest Whisper accuracy", pareto: true, dx: 10, dy: -13, anchor: "start" },
  { id: "small", name: "Whisper Small", lab: "OpenAI", speed: 8.0, quality: 8.5, size: "466 MB", ramGb: 2, ramTier: "Lite (<=2 GB)", detail: "OpenAI · 99 languages", pareto: false, dx: 10, dy: 4, anchor: "start" },
  { id: "base", name: "Whisper Base", lab: "OpenAI", speed: 9.0, quality: 7.5, size: "142 MB", ramGb: 1, ramTier: "Lite (<=2 GB)", detail: "OpenAI · 99 languages", pareto: false, dx: -11, dy: 4, anchor: "end" },
  { id: "tinyasr-en-es-it-pt", name: "TinyASR x38 Packs", lab: "Telegram", speed: 9.9, quality: 7.5, size: "31–44 MB", ramGb: 1, ramTier: "Lite (<=2 GB)", detail: "Telegram · INT4 ultra-compact offline", pareto: true, dx: -11, dy: -10, anchor: "end" },
];

const TTS_MODELS = [
  { id: "kokoro-82m-onnx", name: "Kokoro 82M ONNX", lab: "Kokoro", speed: 8.8, quality: 9.5, size: "326 MB", ramGb: 6, ramTier: "Standard (4–6 GB)", detail: "Kokoro 82M v1.0 full FP32 weights", pareto: true, dx: 10, dy: -11, anchor: "start" },
  { id: "kokoro-82m-fp16", name: "Kokoro 82M FP16", lab: "Kokoro", speed: 9.1, quality: 9.4, size: "169 MB", ramGb: 8, ramTier: "Heavy (8+ GB)", detail: "FP16 GPU-accelerated expressive voice", pareto: false, dx: 10, dy: 14, anchor: "start" },
  { id: "kokoro-82m-q8", name: "Kokoro 82M INT8", lab: "Kokoro", speed: 9.4, quality: 9.1, size: "92 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "Quantized neural ONNX synthesis", pareto: true, dx: -10, dy: -10, anchor: "end" },
  { id: "piper-en-ryan-high", name: "Piper Ryan High", lab: "Piper", speed: 8.9, quality: 8.5, size: "121 MB", ramGb: 4, ramTier: "Standard (4–6 GB)", detail: "High-fidelity VITS English US voice", pareto: false, dx: -10, dy: 14, anchor: "end" },
  { id: "piper-en-lessac-medium", name: "Piper Lessac", lab: "Piper", speed: 9.5, quality: 8.1, size: "63 MB", ramGb: 2, ramTier: "Lite (<=2 GB)", detail: "Fast local English US VITS ONNX", pareto: true, dx: -10, dy: -10, anchor: "end" },
  { id: "piper-en-gb-alan-medium", name: "Piper Alan UK", lab: "Piper", speed: 9.5, quality: 8.0, size: "63 MB", ramGb: 2, ramTier: "Lite (<=2 GB)", detail: "British English VITS narrator voice", pareto: false, dx: -10, dy: 12, anchor: "end" },
  { id: "piper-hi-pratham-medium", name: "Piper Hindi Pratham", lab: "Piper", speed: 9.5, quality: 7.8, size: "63 MB", ramGb: 2, ramTier: "Lite (<=2 GB)", detail: "Offline Hindi VITS ONNX voice", pareto: false, dx: 10, dy: 4, anchor: "start" },
  { id: "tts-system-local", name: "System Voice Engine", lab: "System", speed: 9.9, quality: 7.2, size: "Built-in", ramGb: 1, ramTier: "Lite (<=2 GB)", detail: "macOS say · Windows SAPI5 · eSpeak", pareto: true, dx: -10, dy: 14, anchor: "end" },
];

const STT_LINES = [
  {
    lab: "NVIDIA",
    label: "NVIDIA Parakeet",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 8.3 },
      { tier: 1, label: "2–4 GB", quality: 9.1 },
      { tier: 2, label: "4–6 GB", quality: 9.2 },
      { tier: 3, label: "8+ GB", quality: 9.3 },
    ],
  },
  {
    lab: "OpenAI",
    label: "OpenAI Whisper",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 7.5 },
      { tier: 1, label: "2–4 GB", quality: 8.5 },
      { tier: 2, label: "4–6 GB", quality: 9.5 },
      { tier: 3, label: "8+ GB", quality: 9.7 },
    ],
  },
  {
    lab: "Telegram",
    label: "Telegram TinyASR",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 7.5 },
      { tier: 1, label: "2–4 GB", quality: 7.7 },
      { tier: 2, label: "4–6 GB", quality: 7.8 },
      { tier: 3, label: "8+ GB", quality: 7.8 },
    ],
  },
];

const TTS_LINES = [
  {
    lab: "Kokoro",
    label: "Kokoro 82M ONNX",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 8.2 },
      { tier: 1, label: "2–4 GB", quality: 9.1 },
      { tier: 2, label: "4–6 GB", quality: 9.5 },
      { tier: 3, label: "8+ GB", quality: 9.6 },
    ],
  },
  {
    lab: "Piper",
    label: "Piper VITS",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 7.9 },
      { tier: 1, label: "2–4 GB", quality: 8.1 },
      { tier: 2, label: "4–6 GB", quality: 8.5 },
      { tier: 3, label: "8+ GB", quality: 8.6 },
    ],
  },
  {
    lab: "System",
    label: "System Voice Engine",
    points: [
      { tier: 0, label: "Lite (<2 GB)", quality: 7.2 },
      { tier: 1, label: "2–4 GB", quality: 7.2 },
      { tier: 2, label: "4–6 GB", quality: 7.3 },
      { tier: 3, label: "8+ GB", quality: 7.3 },
    ],
  },
];

function scoreModel(speed, quality) {
  return Math.round((quality * 0.6 + speed * 0.4) * 10);
}

function detectOS() {
  const ua = (navigator.userAgent || "").toLowerCase();
  const platform = (navigator.userAgentData?.platform || navigator.platform || "").toLowerCase();
  if (platform.includes("mac") || ua.includes("mac os")) return "macos";
  if (platform.includes("win") || ua.includes("windows")) return "windows";
  if (platform.includes("linux") || ua.includes("linux")) return "linux";
  return "macos";
}

function formatMb(bytes) {
  if (!bytes || typeof bytes !== "number") return "";
  return `${Math.round(bytes / (1024 * 1024))} MB`;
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
    ext.textContent = ".deb / .AppImage";
  } else {
    label.textContent = "Download for macOS";
    ext.textContent = "Apple Silicon & Intel · .dmg";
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
  primary.href =
    os === "windows"
      ? DIRECT_WIN_EXE
      : os === "linux"
        ? DIRECT_LINUX_APPIMAGE
        : DIRECT_MAC_DMG;

  try {
    const res = await fetch(RELEASES_API, { headers: { Accept: "application/vnd.github+json" } });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const releases = await res.json();
    const release = Array.isArray(releases) ? releases[0] : null;
    if (!release) {
      status.textContent = `Direct ${DEFAULT_TAG} installer links ready via GitHub Releases.`;
      return;
    }

    const assets = Array.isArray(release.assets) ? release.assets : [];
    const dmg = assets.find((a) => a.name.endsWith(".dmg"));
    const exe = assets.find((a) => a.name.endsWith("-setup.exe") || a.name.endsWith(".exe"));
    const msi = assets.find((a) => a.name.endsWith(".msi"));
    const linux = assets.find((a) => a.name.endsWith(".AppImage") || a.name.endsWith(".deb"));

    badge.innerHTML = `<span class="dot-live" aria-hidden="true"></span><span>${release.tag_name} · 100% Rust</span>`;

    if (dmg) {
      macBtn.href = dmg.browser_download_url;
      cardMac.href = dmg.browser_download_url;
      macMeta.textContent = `.dmg · ${formatMb(dmg.size)}`;
    }
    const winAsset = exe || msi;
    if (winAsset) {
      winBtn.href = winAsset.browser_download_url;
      cardWin.href = winAsset.browser_download_url;
      winMeta.textContent = `${winAsset.name.endsWith(".msi") ? ".msi" : ".exe"} · ${formatMb(winAsset.size)}`;
    }
    if (linux) {
      cardLinux.href = linux.browser_download_url;
    }

    if (os === "windows" && winAsset) {
      primary.href = winAsset.browser_download_url;
    } else if (os === "linux" && linux) {
      primary.href = linux.browser_download_url;
    } else if (dmg) {
      primary.href = dmg.browser_download_url;
    }

    if (dmg && winAsset) {
      status.textContent = `Release ${release.tag_name} ready — direct macOS (.dmg) and Windows (.exe) installers verified.`;
    } else if (winAsset) {
      status.textContent = `Release ${release.tag_name} Windows & Linux installers live; macOS universal .dmg building in CI.`;
    } else {
      status.textContent = `Release ${release.tag_name} created on GitHub Releases.`;
    }
  } catch {
    status.textContent = `Direct ${DEFAULT_TAG} download links active (.dmg · -setup.exe · .AppImage).`;
  }
}

let state = { modality: "stt", view: "line" };

function renderLegend(items) {
  const legend = document.getElementById("arena-legend");
  const seen = new Set();
  const labs = items.filter((item) => {
    if (seen.has(item.lab)) return false;
    seen.add(item.lab);
    return true;
  });
  legend.innerHTML = labs
    .map(
      (item) => `
      <span class="legend-item">
        <span class="swatch" style="background:${LAB_COLORS[item.lab] || "#22c55e"}"></span>
        <span>${item.lab}</span>
      </span>
    `,
    )
    .join("");
}

function renderLineChart(stage) {
  const lines = state.modality === "stt" ? STT_LINES : TTS_LINES;
  const W = 720;
  const H = 316;
  const padL = 56;
  const padR = 44;
  const padT = 32;
  const padB = 46;
  const minY = 6.8;
  const maxY = 10.0;
  const px = (tier) => padL + (tier / 3) * (W - padL - padR);
  const py = (qual) => H - padB - ((qual - minY) / (maxY - minY)) * (H - padT - padB);
  const tierLabels = ["Lite (<=2 GB)", "2–4 GB RAM", "4–6 GB RAM", "8+ GB RAM"];

  const paths = lines
    .map((series) => {
      const color = LAB_COLORS[series.lab] || "#22c55e";
      const pts = series.points.map((p) => `${px(p.tier).toFixed(1)},${py(p.quality).toFixed(1)}`).join(" ");
      const dots = series.points
        .map(
          (p) => `
          <circle cx="${px(p.tier).toFixed(1)}" cy="${py(p.quality).toFixed(1)}" r="5" fill="${color}" stroke="#050505" stroke-width="1.5">
            <title>${series.label} · ${p.label}: Quality ${p.quality}/10</title>
          </circle>
        `,
        )
        .join("");
      const last = series.points[series.points.length - 1];
      return `
        <g>
          <polyline fill="none" stroke="${color}" stroke-width="2.4" points="${pts}" />
          ${dots}
          <text x="${(px(last.tier) - 8).toFixed(1)}" y="${(py(last.quality) - 10).toFixed(1)}" fill="${color}" font-size="11" font-family="ui-monospace, monospace" text-anchor="end">${series.label}</text>
        </g>
      `;
    })
    .join("");

  stage.innerHTML = `
    <svg class="arena-svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="Model quality trajectory across device RAM tiers">
      ${[7, 8, 9, 10]
        .map(
          (y) => `
          <line x1="${padL}" y1="${py(y).toFixed(1)}" x2="${W - padR}" y2="${py(y).toFixed(1)}" stroke="rgba(255,255,255,0.06)" />
          <text x="${padL - 10}" y="${(py(y) + 4).toFixed(1)}" fill="#6c727f" font-size="11" font-family="ui-monospace, monospace" text-anchor="end">${y}</text>
        `,
        )
        .join("")}
      ${tierLabels
        .map(
          (lbl, idx) => `
          <line x1="${px(idx).toFixed(1)}" y1="${padT}" x2="${px(idx).toFixed(1)}" y2="${H - padB}" stroke="rgba(255,255,255,0.06)" />
          <text x="${px(idx).toFixed(1)}" y="${H - padB + 18}" fill="#8b92a1" font-size="11" font-family="ui-monospace, monospace" text-anchor="middle">${lbl}</text>
        `,
        )
        .join("")}
      <text x="${W / 2}" y="${H - 6}" fill="#a1a7b3" font-size="11" font-family="ui-monospace, monospace" text-anchor="middle">Quality scaling across device RAM tiers (out of 10)</text>
      ${paths}
    </svg>
  `;
}

function renderBenchmarks() {
  const stage = document.getElementById("arena-stage");
  const items = (state.modality === "stt" ? STT_MODELS : TTS_MODELS).map((m) => ({
    ...m,
    score: scoreModel(m.speed, m.quality),
  }));
  renderLegend(items);

  if (state.view === "line") {
    renderLineChart(stage);
    return;
  }

  if (state.view === "ram") {
    const sorted = [...items].sort((a, b) => a.ramGb - b.ramGb || b.score - a.score);
    stage.innerHTML = `<div class="ranking-list">
      ${sorted
        .map((m, idx) => {
          const pct = Math.max(15, m.score);
          const color = LAB_COLORS[m.lab] || "#22c55e";
          return `
            <div class="rank-row">
              <span class="rank-num">#${idx + 1}</span>
              <div>
                <div class="rank-name">${m.name}</div>
                <div class="rank-sub">${m.ramTier} · ${m.size} · ${m.detail}</div>
              </div>
              <div class="rank-bar-track">
                <div class="rank-bar-fill" style="width:${pct}%;background:${color}"></div>
              </div>
              <span class="rank-score">${m.score}/100</span>
            </div>
          `;
        })
        .join("")}
    </div>`;
    return;
  }

  const W = 720;
  const H = 316;
  const padL = 52;
  const padR = 32;
  const padT = 32;
  const padB = 42;
  const minX = 4.6;
  const maxX = 10.2;
  const minY = 6.8;
  const maxY = 10.0;

  const px = (spd) => padL + ((spd - minX) / (maxX - minX)) * (W - padL - padR);
  const py = (qual) => H - padB - ((qual - minY) / (maxY - minY)) * (H - padT - padB);

  const frontier = items
    .filter((m) => m.pareto)
    .sort((a, b) => a.speed - b.speed)
    .map((m) => `${px(m.speed).toFixed(1)},${py(m.quality).toFixed(1)}`)
    .join(" ");

  const sweetX = px(7.8);
  const sweetY = py(9.9);
  const sweetW = px(10.1) - sweetX;
  const sweetH = py(8.0) - sweetY;

  const circles = items
    .map((m) => {
      const x = px(m.speed);
      const y = py(m.quality);
      const color = LAB_COLORS[m.lab] || "#22c55e";
      const r = m.pareto ? 8 : 6;
      return `
        <g>
          <circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${r}" fill="${color}" fill-opacity="0.92" stroke="#050505" stroke-width="1.5">
            <title>${m.name} (${m.lab}) — Speed ${m.speed}/10 · Quality ${m.quality}/10 · ${m.ramTier}</title>
          </circle>
          <text x="${(x + m.dx).toFixed(1)}" y="${(y + m.dy).toFixed(1)}" fill="#d4d7de" font-size="11" font-family="ui-monospace, monospace" text-anchor="${m.anchor}">${m.name}</text>
        </g>
      `;
    })
    .join("");

  stage.innerHTML = `
    <svg class="arena-svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="Speech model speed vs accuracy chart">
      <rect x="${sweetX.toFixed(1)}" y="${sweetY.toFixed(1)}" width="${sweetW.toFixed(1)}" height="${sweetH.toFixed(1)}" rx="8" fill="rgba(34,197,94,0.08)" stroke="rgba(34,197,94,0.3)" stroke-dasharray="4 4" />
      <text x="${(sweetX + sweetW - 10).toFixed(1)}" y="${(sweetY + 17).toFixed(1)}" fill="#22c55e" font-size="10.5" font-family="ui-monospace, monospace" text-anchor="end">Optimal Speed + Accuracy Zone</text>
      ${[7, 8, 9, 10]
        .map(
          (y) => `
          <line x1="${padL}" y1="${py(y).toFixed(1)}" x2="${W - padR}" y2="${py(y).toFixed(1)}" stroke="rgba(255,255,255,0.06)" />
          <text x="${padL - 10}" y="${(py(y) + 4).toFixed(1)}" fill="#6c727f" font-size="11" font-family="ui-monospace, monospace" text-anchor="end">${y}</text>
        `,
        )
        .join("")}
      ${[5, 6, 7, 8, 9, 10]
        .map(
          (x) => `
          <line x1="${px(x).toFixed(1)}" y1="${padT}" x2="${px(x).toFixed(1)}" y2="${H - padB}" stroke="rgba(255,255,255,0.06)" />
          <text x="${px(x).toFixed(1)}" y="${H - padB + 18}" fill="#6c727f" font-size="11" font-family="ui-monospace, monospace" text-anchor="middle">${x}</text>
        `,
        )
        .join("")}
      <text x="${W / 2}" y="${H - 6}" fill="#a1a7b3" font-size="11" font-family="ui-monospace, monospace" text-anchor="middle">Speed Score (out of 10 -> faster)</text>
      <polyline fill="none" stroke="rgba(34,197,94,0.5)" stroke-width="1.6" stroke-dasharray="5 4" points="${frontier}" />
      ${circles}
    </svg>
  `;
}

document.addEventListener("DOMContentLoaded", () => {
  const os = applyDetectedOS();
  hydrateReleaseLinks(os);
  renderBenchmarks();

  document.querySelectorAll("[data-modality]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.modality = btn.getAttribute("data-modality");
      document.querySelectorAll("[data-modality]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderBenchmarks();
    });
  });

  document.querySelectorAll("[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.view = btn.getAttribute("data-view");
      document.querySelectorAll("[data-view]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderBenchmarks();
    });
  });
});
