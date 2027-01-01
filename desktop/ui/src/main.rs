mod app;
mod format;
mod icons;
mod screens;
mod store;
mod tauri;
mod types;
mod ui;

use leptos::mount::mount_to_body;

fn main() {
    console_error_panic_hook::set_once();

    let path = web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_default();

    if path.ends_with("/pill.html") || path.ends_with("pill.html") {
        mount_to_body(screens::pill::Pill);
    } else if path.ends_with("/tray.html") || path.ends_with("tray.html") {
        mount_to_body(screens::tray::TrayPanel);
    } else {
        mount_to_body(app::App);
    }
}
