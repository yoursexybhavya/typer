// Keep a console window from opening alongside the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--transcribe-worker") {
        // Worker mode is intentionally selected before Tauri starts. The child
        // process owns every native speech arena and exits after one request.
        std::process::exit(typer_lib::transcribe_worker_main(&args[1..]));
    }
    typer_lib::run()
}
