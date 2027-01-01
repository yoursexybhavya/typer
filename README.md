<div align="center">

<img src="desktop/src-tauri/icons/icon.png" width="112" alt="Typer icon">

# Typer

**Talk instead of type, in any app. 100% Rust, 100% local, free and open source.**

[![Download for macOS](https://img.shields.io/badge/macOS-Download_.dmg-111111?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/yoursexybhavya/typer/releases/latest)
[![Download for Windows](https://img.shields.io/badge/Windows-Download_.exe-111111?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/yoursexybhavya/typer/releases/latest)
[![Download for Linux](https://img.shields.io/badge/Linux-Download-111111?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/yoursexybhavya/typer/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge)](LICENSE)

</div>

## What is Typer?

Typer turns voice into text and text into speech directly on your computer — built end-to-end in **Rust** (`Tauri` + `Leptos WASM`). Hold a single key (`Fn` / `Command` on macOS, `Right Ctrl` / `Right Alt` / `Ctrl+Shift+Space` on Windows), speak, and Typer pastes polished text straight into whatever app you're using.

No subscriptions, no cloud uploads, no telemetry, and full offline operation after downloading a model.

---

## Key Capabilities

- **63 Local Speech-to-Text Models** across three engines with brand, RAM-tier, and compatibility filtering:
  - **NVIDIA Parakeet** (`2` models — ultra-fast Neural Engine / ONNX acceleration in the speed-accuracy sweet spot)
  - **OpenAI Whisper** (`23` models — Tiny through Large v3 Turbo, 99 languages)
  - **Telegram TinyASR** (`38` ultra-lightweight INT4 multilingual models starting around ~30–40 MB for Lite <=2 GB RAM machines)
- **13 Offline Text-to-Speech Models** (Built-in OS Voice Engine + **Piper VITS** + **Kokoro 82M ONNX**) with direct in-app downloads, live progress, cancellation, voice switching, speed control, and `.wav` export.
- **Automatic Hardware Detection & RAM-Tier Filtering:** Detects your chip, RAM, and GPU (`Lite <=2 GB`, `Standard 4–6 GB`, `Heavy 8+ GB`) to highlight recommended models and warn before downloading heavy models that exceed your hardware.
- **Zero-Idle On-Demand Memory Mode:** When enabled in **Settings → Memory & Performance** (on by default), speech model weights load strictly when you press your hotkey or transcribe audio and immediately unload back to `0 MB` once pasting finishes.
- **Speech Model Benchmarks & Gesture Charts:** Arena-crafted **Pareto Scatter** (golden-angle phyllotaxis clustering for 38 TinyASR packs, stepped frontier, 28px snap crosshairs & non-clipping quadrant tooltips), **Line Graph** (smooth cubic splines), **Leaderboard** (`95%` variance whiskers), and **RAM & Fit** comparison views with trackpad/wheel zoom, drag pan, and double-click reset (zero `+`/`-` clutter).
- **Single-Key & Global Hotkeys on Both Mac & Windows**:
  - **macOS:** `Fn`, `Command`, `Right Command`, `Left Command`, `Option`, `Control`, or custom combinations.
  - **Windows:** `Right Ctrl`, `Left Ctrl`, `Right Alt`, `Left Alt`, `Ctrl`, `Ctrl+Shift+Space`, or any custom shortcut via native Win32 hook.
- **Hardened Audio & Model Reliability:**
  - Bounded `120s` standalone model loading with generation cancellation (`LoadCoordinator`) so hung loads never lock the UI.
  - Automatic microphone disconnect & device hot-swap recovery (`StreamHealth`).
  - Dynamic macOS Dock icon visibility sync, customizable onboarding model catalog, offline/local model folder import, and portable x86_64 AVX builds for older Windows/Linux CPUs.

---

## Download & Install

Get the latest installer from **[GitHub Releases](https://github.com/yoursexybhavya/typer/releases/latest)**:

| Platform | File | Notes |
| --- | --- | --- |
| **macOS** (Apple Silicon & Intel, macOS 13+) | `Typer_*.dmg` | Drag into Applications, then grant Microphone + Accessibility permissions. |
| **Windows** (Windows 10 & 11 x64) | `Typer_*-setup.exe` or `.msi` | Run setup; if SmartScreen prompts for an unsigned binary, choose **More info → Run anyway**. |
| **Linux** (Ubuntu, Fedora, AppImage) | `.deb`, `.rpm`, or `.AppImage` | Standard package install or `chmod +x Typer_*.AppImage`. |

---

## Repository Structure

- `desktop/` — 100% Rust Tauri backend (`src-tauri/`) + Leptos CSR WASM frontend (`ui/`). See [desktop/README.md](desktop/README.md).
- `website/` — Dark Swiss editorial download landing page deployed on Vercel.
- `.github/workflows/desktop.yml` — Automated macOS, Windows, and Linux checks & installer builds.

## License

MIT — see [LICENSE](LICENSE).
