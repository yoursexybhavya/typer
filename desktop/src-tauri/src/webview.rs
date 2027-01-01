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

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Url, WebviewWindow};

use crate::{AppState, LockExt};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParkState {
    Blanked,
    Restoring,
}

struct PendingEvent {
    name: &'static str,
    payload: serde_json::Value,
}

struct WindowEntry {
    original_url: String,
    state: ParkState,
    pending: Vec<PendingEvent>,
}

static WINDOWS: OnceLock<Mutex<HashMap<String, WindowEntry>>> = OnceLock::new();

fn windows() -> &'static Mutex<HashMap<String, WindowEntry>> {
    WINDOWS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn is_blank(url: &str) -> bool {
    url == "about:blank" || url == "about:blank/"
}

fn same_url(a: &str, b: &str) -> bool {
    a == b || a.trim_end_matches('/') == b.trim_end_matches('/')
}

fn blank_url() -> Url {
    "about:blank".parse().expect("about:blank is a valid URL")
}

/// Parks one window and returns whether a navigation was started.
fn reclaim_window(window: &WebviewWindow, label: &str) -> bool {
    // `navigate` is asynchronous on some platforms. The map, rather than a
    // immediate `url()` read, is the source of truth while a navigation is in
    // flight.
    let restoring = windows()
        .lock_unpoisoned()
        .get(label)
        .is_some_and(|entry| entry.state == ParkState::Restoring);
    if restoring {
        if window.navigate(blank_url()).is_err() {
            return false;
        }
        let mut entries = windows().lock_unpoisoned();
        if let Some(entry) = entries.get_mut(label) {
            entry.state = ParkState::Blanked;
            entry.pending.clear();
        }
        return true;
    }
    if windows().lock_unpoisoned().contains_key(label) {
        return false;
    }

    let Some(current) = window.url().ok().map(|url| url.to_string()) else {
        return false;
    };
    if is_blank(&current) {
        return false;
    }
    if window.navigate(blank_url()).is_err() {
        return false;
    }
    windows().lock_unpoisoned().insert(
        label.to_string(),
        WindowEntry {
            original_url: current,
            state: ParkState::Blanked,
            pending: Vec::new(),
        },
    );
    true
}

/// Reclaims one hidden window. Call this after hiding the window so a visible
/// settings or recorder surface is never navigated away underneath the user.
pub fn reclaim(app: &AppHandle, label: &str) {
    if !app.state::<AppState>().settings().on_demand_memory {
        return;
    }
    if let Some(window) = app.get_webview_window(label)
        && reclaim_window(&window, label)
    {
        let _ = app.emit("engine-changed", ());
    }
}

/// Restores a window which was previously put to `about:blank`.
/// Returns true when a restore navigation was started (or is already running).
pub fn ensure(app: &AppHandle, label: &str) -> bool {
    let Some(window) = app.get_webview_window(label) else {
        return false;
    };
    let original = {
        let mut entries = windows().lock_unpoisoned();
        let Some(entry) = entries.get_mut(label) else {
            return false;
        };
        if entry.state == ParkState::Restoring {
            return true;
        }
        entry.state = ParkState::Restoring;
        entry.original_url.clone()
    };
    let Ok(url) = original.parse() else {
        windows().lock_unpoisoned().remove(label);
        return false;
    };
    if window.navigate(url).is_err() {
        let mut entries = windows().lock_unpoisoned();
        if let Some(entry) = entries.get_mut(label) {
            entry.state = ParkState::Blanked;
        }
        return false;
    }
    let _ = app.emit("engine-changed", ());
    true
}

/// Queues an event for a window whose document is being restored. The return
/// value is false if the page has already finished loading, allowing callers to
/// emit the event immediately instead.
pub fn queue_event<T: Serialize>(label: &str, name: &'static str, payload: &T) -> bool {
    let Ok(payload) = serde_json::to_value(payload) else {
        return false;
    };
    let mut entries = windows().lock_unpoisoned();
    let Some(entry) = entries.get_mut(label) else {
        return false;
    };
    if entry.state != ParkState::Restoring {
        return false;
    }
    entry.pending.push(PendingEvent { name, payload });
    true
}

/// Called by Tauri's page-load hook after a restored document has finished
/// loading. Events sent before navigation can otherwise be lost with the old
/// JavaScript context.
pub fn page_loaded(app: &AppHandle, label: &str, url: &str) {
    let pending = {
        let mut entries = windows().lock_unpoisoned();
        let Some(entry) = entries.get(label) else {
            return;
        };
        if entry.state != ParkState::Restoring || !same_url(&entry.original_url, url) {
            return;
        }
        entries
            .remove(label)
            .map(|entry| entry.pending)
            .unwrap_or_default()
    };
    for event in pending {
        let _ = app.emit_to(label, event.name, event.payload);
    }
    let _ = app.emit("engine-changed", ());
}

/// Restores all parked pages when on-demand mode is turned off.
pub fn restore_all(app: &AppHandle) {
    let labels: Vec<String> = windows().lock_unpoisoned().keys().cloned().collect();
    for label in labels {
        ensure(app, &label);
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
        changed |= reclaim_window(&window, label);
    }
    if changed {
        let _ = app.emit("engine-changed", ());
    }
}

pub fn reclaimed_count() -> usize {
    windows().lock_unpoisoned().len()
}

#[cfg(test)]
mod tests {
    use super::{is_blank, same_url};

    #[test]
    fn blank_url_detection_handles_the_standard_form() {
        assert!(is_blank("about:blank"));
        assert!(is_blank("about:blank/"));
        assert!(!is_blank("tauri://localhost/index.html"));
    }

    #[test]
    fn restored_url_comparison_allows_a_trailing_slash() {
        assert!(same_url(
            "tauri://localhost/index.html",
            "tauri://localhost/index.html/"
        ));
        assert!(!same_url("tauri://localhost/a", "tauri://localhost/b"));
    }
}
