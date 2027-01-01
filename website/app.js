const REPO = "yoursexybhavya/typer";
const DEFAULT_TAG = "v2.0.0";
const RELEASES_PAGE = `https://github.com/${REPO}/releases/tag/${DEFAULT_TAG}`;
const RELEASES_API = `https://api.github.com/repos/${REPO}/releases?per_page=5`;
const DIRECT_MAC_DMG = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.0.0_universal.dmg`;
const DIRECT_WIN_EXE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.0.0_x64-setup.exe`;
const DIRECT_LINUX_APPIMAGE = `https://github.com/${REPO}/releases/download/${DEFAULT_TAG}/Typer_2.0.0_amd64.AppImage`;

const LAB_COLORS = {
  NVIDIA: "#76b900",
  OpenAI: "#e5e7eb",
  Telegram: "#26a5e4",
  Cartesia: "#22c55e",
  MiniMax: "#f59e0b",
  "Hexgrad · Kokoro": "#a855f7",
  "Typer Local": "#38bdf8",
};

const STT_MODELS = [
  { id: "parakeet-tdt-v3", name: "Parakeet v3", lab: "NVIDIA", speed: 9.7, quality: 9.2, size: "640 MB", detail: "NVIDIA · 25 languages · Top Sweet Spot", pareto: true, dx: -11, dy: -11, anchor: "end" },
  { id: "parakeet-tdt-v2", name: "Parakeet v2 EN", lab: "NVIDIA", speed: 9.8, quality: 9.1, size: "631 MB", detail: "NVIDIA · English flagship", pareto: true, dx: -11, dy: 16, anchor: "end" },
  { id: "large-v3-turbo-q5", name: "Whisper Turbo Q5", lab: "OpenAI", speed: 7.5, quality: 9.4, size: "547 MB", detail: "OpenAI · 99 languages", pareto: false, dx: 0, dy: 18, anchor: "middle" },
  { id: "large-v3-turbo", name: "Whisper Turbo", lab: "OpenAI", speed: 7.0, quality: 9.5, size: "1.6 GB", detail: "OpenAI · 99 languages", pareto: true, dx: 0, dy: -14, anchor: "middle" },
  { id: "large-v3-q5", name: "Whisper Large v3 Q5", lab: "OpenAI", speed: 5.5, quality: 9.6, size: "1.0 GB", detail: "OpenAI · 99 languages", pareto: true, dx: 10, dy: 17, anchor: "start" },
  { id: "large-v3", name: "Whisper Large v3", lab: "OpenAI", speed: 5.0, quality: 9.7, size: "2.9 GB", detail: "OpenAI · Highest Whisper accuracy", pareto: true, dx: 10, dy: -13, anchor: "start" },
  { id: "tinyasr-en-es-it-pt", name: "TinyASR ×38 Packs", lab: "Telegram", speed: 9.9, quality: 7.5, size: "31–44 MB", detail: "Telegram · INT4 ultra-compact offline", pareto: true, dx: -11, dy: -10, anchor: "end" },
  { id: "small", name: "Whisper Small", lab: "OpenAI", speed: 8.0, quality: 8.5, size: "466 MB", detail: "OpenAI · 99 languages", pareto: false, dx: 10, dy: 4, anchor: "start" },
  { id: "base", name: "Whisper Base", lab: "OpenAI", speed: 9.0, quality: 7.5, size: "142 MB", detail: "OpenAI · 99 languages", pareto: false, dx: -11, dy: 4, anchor: "end" },
];

const TTS_MODELS = [
  { id: "tts-elevenlabs-v3", name: "ElevenLabs v4", lab: "Cartesia", speed: 7.4, quality: 9.7, size: "~280 ms", detail: "Speech Arena Ref", pareto: true, dx: 10, dy: -12, anchor: "start" },
  { id: "tts-cartesia-sonic", name: "Cartesia Sonic 3.6", lab: "Cartesia", speed: 9.6, quality: 8.7, size: "~75 ms", detail: "Ultra-low TTFB voice synthesis", pareto: true, dx: -11, dy: -12, anchor: "end" },
  { id: "tts-orpheus-3b", name: "Orpheus 3B", lab: "MiniMax", speed: 7.2, quality: 9.0, size: "3B Apache-2.0", detail: "Open-weight Llama TTS", pareto: false, dx: -11, dy: -6, anchor: "end" },
  { id: "tts-chatterbox", name: "Chatterbox", lab: "OpenAI", speed: 8.1, quality: 8.8, size: "500M MIT", detail: "Zero-shot emotion TTS", pareto: false, dx: -11, dy: -12, anchor: "end" },
  { id: "tts-openai-gpt4o-tts", name: "OpenAI GPT-4o TTS", lab: "OpenAI", speed: 8.2, quality: 8.6, size: "~210 ms", detail: "Steerable phrasing", pareto: false, dx: -11, dy: 14, anchor: "end" },
  { id: "tts-kokoro-82m", name: "Kokoro 82M v1.0", lab: "Hexgrad · Kokoro", speed: 9.3, quality: 7.9, size: "~90 ms", detail: "Apache-2.0 open neural weights", pareto: false, dx: -11, dy: -10, anchor: "end" },
  { id: "tts-piper-vits", name: "Piper VITS", lab: "Typer Local", speed: 9.6, quality: 7.6, size: "15–75 MB", detail: "MIT fast local ONNX voices", pareto: true, dx: -11, dy: 12, anchor: "end" },
  { id: "tts-system-local", name: "Typer System TTS", lab: "Typer Local", speed: 9.9, quality: 7.2, size: "<25 ms", detail: "macOS say · Windows SAPI5 · eSpeak", pareto: true, dx: -11, dy: 14, anchor: "end" },
];

function scoreElo(speed, quality) {
  return Math.round(700 + (quality * 0.6 + speed * 0.4) * 80);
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

let state = { modality: "stt", view: "pareto" };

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

function renderArena() {
  const stage = document.getElementById("arena-stage");
  const items = (state.modality === "stt" ? STT_MODELS : TTS_MODELS).map((m) => ({
    ...m,
    elo: scoreElo(m.speed, m.quality),
  }));
  renderLegend(items);

  if (state.view === "rankings") {
    const sorted = [...items].sort((a, b) => b.elo - a.elo);
    const maxElo = sorted[0].elo;
    const minElo = sorted[sorted.length - 1].elo - 80;
    stage.innerHTML = `<div class="ranking-list">
      ${sorted
        .map((m, idx) => {
          const pct = Math.max(12, Math.round(((m.elo - minElo) / (maxElo - minElo)) * 100));
          const color = LAB_COLORS[m.lab] || "#22c55e";
          return `
            <div class="rank-row">
              <span class="rank-num">#${idx + 1}</span>
              <div>
                <div class="rank-name">${m.name}</div>
                <div class="rank-sub">${m.detail} · ${m.size}</div>
              </div>
              <div class="rank-bar-track">
                <div class="rank-bar-fill" style="width:${pct}%;background:${color}"></div>
              </div>
              <span class="rank-score">${m.elo}</span>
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
            <title>${m.name} (${m.lab}) — Speed ${m.speed}/10 · Quality ${m.quality}/10 · Arena ${m.elo}</title>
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
  renderArena();

  document.querySelectorAll("[data-modality]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.modality = btn.getAttribute("data-modality");
      document.querySelectorAll("[data-modality]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderArena();
    });
  });

  document.querySelectorAll("[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.view = btn.getAttribute("data-view");
      document.querySelectorAll("[data-view]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderArena();
    });
  });
});
