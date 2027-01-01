//! Reclamation of hidden WebKit processes in on-demand memory mode.
//!
//! Hiding a Tauri window does not destroy its WebContent process. Navigating a
//! hidden window to `about:blank` releases the page and its native resources;
//! the original URL is remembered so the next time the window is shown it can
//! be restored without rebuilding the window or its tray integration.

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::{AppState, LockExt};

static ORIGINAL_URLS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn original_urls() -> &'static Mutex<HashMap<String, String>> {
    ORIGINAL_URLS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn is_blank(url: &str) -> bool {
    url == "about:blank" || url == "about:blank/"
}

fn reclaim_window(window: &WebviewWindow, label: &str) {
    let current = window.url().ok().map(|url| url.to_string());
    if current.as_deref().is_some_and(is_blank) {
        return;
    }
    if let Some(current) = current {
        original_urls
            .lock_unpoisoned()
            .insert(label.to_string(), current);
    }
    // The type is inferred as `url::Url` by `WebviewWindow::navigate`.
    let blank = "about:blank".parse().expect("about:blank is a valid URL");
    if window.navigate(blank).is_ok() {
        let _ = window.app_handle().emit("engine-changed", ());
    }
}

/// Reclaims one hidden window. Call this after hiding the window so a visible
/// settings or recorder surface is never navigated away underneath the user.
pub fn reclaim(app: &AppHandle, label: &str) {
    if !app.state::<AppState>().settings().on_demand_memory {
        return;
    }
    if let Some(window) = app.get_webview_window(label) {
        reclaim_window(&window, label);
    }
}

/// Restores a window which was previously put to `about:blank`.
pub fn ensure(app: &AppHandle, label: &str) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let current = window.url().ok().map(|url| url.to_string());
    if !current.as_deref().is_some_and(is_blank) {
        return;
    }
    let original = original_urls.lock_unpoisoned().remove(label);
    if let Some(original) = original {
        let url = original.parse().expect("a remembered Tauri URL is valid");
        if window.navigate(url).is_ok() {
            let _ = app.emit("engine-changed", ());
        } else {
            original_urls
                .lock_unpoisoned()
                .insert(label.to_string(), original);
        }
    }
}

/// Reclaims every hidden window, leaving a visible main window or an always-on
/// recorder pill untouched. This is also the immediate action when the setting
/// is switched on.
pub fn reclaim_idle(app: &AppHandle) {
    if !app.state::<AppState>().settings().on_demand_memory {
        return;
    }
    let mut changed = false;
    for label in ["main", "tray", "pill"] {
        let Some(window) = app.get_webview_window(label) else {
            continue;
        };
        if window.is_visible().unwrap_or(false) {
            continue;
        }
        let before = original_urls.lock_unpoisoned().len();
        reclaim_window(&window, label);
        changed |= original_urls.lock_unpoisoned().len() != before
            || window.url().ok().is_some_and(|url| is_blank(url.as_str()));
    }
    if changed {
        let _ = app.emit("engine-changed", ());
    }
}

pub fn reclaimed_count() -> usize {
    original_urls.lock_unpoisoned().len()
}

#[cfg(test)]
mod tests {
    use super::is_blank;

    #[test]
    fn blank_url_detection_handles_the_standard_form() {
        assert!(is_blank("about:blank"));
        assert!(!is_blank("tauri://localhost/index.html"));
    }
}
