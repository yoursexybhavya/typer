# Typer Desktop (100% Rust)

The cross-platform **Typer** desktop app for macOS, Windows, and Linux — rebuilt completely in Rust across both the Tauri backend (`src-tauri/`) and the Leptos CSR WebAssembly frontend (`ui/`).

## Develop

Requires:
- Rust toolchain (`rustup target add wasm32-unknown-unknown`)
- `trunk` + `wasm-bindgen-cli` (`0.2.130`)
- Standalone `tailwindcss` CLI (`brew install tailwindcss`)
- CMake (and system libs from `.github/actions/setup-desktop-build/action.yml` on Linux)

```sh
# Run live UI dev server + native Tauri app
cd desktop/src-tauri && cargo run

# Or build the standalone UI bundle via Trunk
cd desktop/ui && trunk build --release
```

## Check

```sh
# Frontend (Leptos WASM + Tailwind CSS)
cd desktop/ui && cargo fmt --check && RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets && cargo test --locked && trunk build --release

# Core backend (Whisper + Parakeet + TinyASR + Offline TTS + Tauri IPC)
cd desktop/src-tauri && cargo fmt --check && RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets && cargo test --locked
```

Benchmark a downloaded model on an audio file:

```sh
cd desktop/src-tauri
cargo run --release --example transcribe_wav -- parakeet-tdt-v3 "<models folder>" clip.wav
```

## Layout

- `ui/` — 100% Rust Leptos CSR frontend compiled via `trunk` + standalone `tailwindcss` CLI (`styles/globals.css`).
- `src-tauri/src/` — Rust app core: audio capture & hot-swap recovery, Whisper/Parakeet/TinyASR engines, offline TTS (`tts.rs`), dictation pipeline, paste, history, models (`16` STT models, `9` TTS voices).
- `src-tauri/src/platform/{macos,windows,linux}/` — OS-specific integrations.
