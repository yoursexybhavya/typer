# Typer Release & Multi-Platform Launch Design (`2027-01-01`)

## Overview
Publish **Typer** as an independent open-source repository (`yoursexybhavya/typer`), complete native Windows single-modifier hotkey & silent-TTS polish alongside macOS/Linux builds, build cross-platform release artifacts (`v2.0.0`) via GitHub Actions (`.dmg` for macOS, `-setup.exe` + `.msi` for Windows), and deploy a fast dark Swiss editorial download website (`/website`) to Vercel.

## 1. Repository Structure & GitHub Release Pipeline
- **Clean Repo (`yoursexybhavya/typer`, Public):**
  - Remove legacy Swift SpeakType v1 project directories (`speaktype/`, `speaktype.xcodeproj/`, `speaktypeTests/`, `speaktypeUITests/`, `.github/workflows/ci.yml`, `.swiftlint.yml`).
  - Point updater and release metadata (`commands.rs::RELEASES_URL`, `desktop/scripts/release.mjs`, `.github/ISSUE_TEMPLATE/config.yml`, `README.md`) to `yoursexybhavya/typer`.
  - Update `.github/actions/setup-desktop-build/action.yml` to download `tailwindcss-windows-x64.exe` (`v4.3.5`) directly on Windows runners so CI builds are reproducible.
  - Ensure `.github/workflows/desktop.yml` builds universal macOS `.dmg`, Windows NSIS `-setup.exe` & `.msi` (with portable x86_64 AVX flags), and Linux packages on `main` pushes and `v2.*` tags.

## 2. Windows Version Parity
- **Win32 Single-Modifier Hotkeys (`desktop/src-tauri/src/platform/windows/hotkey.rs`):**
  - Implement a dedicated `WH_KEYBOARD_LL` hook thread using `user32.dll` (`SetWindowsHookExW`, `GetMessageW`, `CallNextHookEx`) without adding extra crate dependencies.
  - Support `RightControl`, `LeftControl`, `RightAlt`, `LeftAlt`, and `Ctrl` with identical `HotkeyEvent::Down` / `Up` / `Interrupted` semantics while keeping `Ctrl+Shift+Space` as `DEFAULT_HOTKEY`.
  - Hide PowerShell console windows (`CREATE_NO_WINDOW`) in `tts.rs` on Windows during `System.Speech` synthesis and voice listing.
  - Display OS-aware modifier labels (`Right Ctrl`, `Right Alt`, etc.) in the Leptos UI.

## 3. Vercel Download Website (`/website`)
- **Static Editorial Landing Page (`/website`):**
  - Pure HTML, CSS, and vanilla JS with inline crisp white `T.` monogram SVG and zero external runtime bundle bloat.
  - Auto-detects visitor OS (`macOS` vs `Windows`), dynamically queries `https://api.github.com/repos/yoursexybhavya/typer/releases/latest` (and recent releases) to serve live `.dmg` and `-setup.exe` / `.msi` installers with clear setup steps.
  - Includes an interactive **Arena AI–style Model Comparison Graph** preview covering all 63 Speech-to-Text models (NVIDIA Parakeet, OpenAI Whisper, Telegram TinyASR) and Text-to-Speech Studio, plus reliability highlights.
  - Deployed to production on Vercel under `krishnajangid6781-7342`.
