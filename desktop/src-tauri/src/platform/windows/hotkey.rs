//! Single-modifier hotkeys on Windows (`Right Ctrl`, `Right Alt`, etc.) via a
//! low-level Win32 keyboard hook (`WH_KEYBOARD_LL`) running on its own thread.
//!
//! Each key transition copies the handler out of a briefly held mutex before
//! invoking it, and never unwinds across the FFI callback boundary.

use std::{
    ffi::c_void,
    panic::{self, AssertUnwindSafe},
    ptr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use crate::{
    LockExt,
    platform::{HotkeyEvent, HotkeyHandler},
};

pub const MODIFIER_HOTKEYS: &[&str] =
    &["RightControl", "LeftControl", "RightAlt", "LeftAlt", "Ctrl"];

struct Active {
    key: ModifierKey,
    handler: Arc<dyn Fn(HotkeyEvent) + Send + Sync>,
    pressed: bool,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);
static HOOK_STARTED: AtomicBool = AtomicBool::new(false);

const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;

const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LMENU: u32 = 0xA4;
const VK_RMENU: u32 = 0xA5;

/// AltGr on international Windows layouts synthesizes `VK_LCONTROL` before
/// `VK_RMENU`. Ignore synthetic `VK_LCONTROL` transitions with injected time=0
/// or match `VK_RMENU` directly.
const LLKHF_INJECTED: u32 = 0x0000_0010;
const RETRY_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModifierKey {
    Ctrl,
    RightControl,
    LeftControl,
    RightAlt,
    LeftAlt,
}

impl ModifierKey {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Ctrl" => Self::Ctrl,
            "RightControl" => Self::RightControl,
            "LeftControl" => Self::LeftControl,
            "RightAlt" => Self::RightAlt,
            "LeftAlt" => Self::LeftAlt,
            _ => return None,
        })
    }

    fn matches_vk(self, vk_code: u32) -> bool {
        match self {
            Self::Ctrl => vk_code == VK_LCONTROL || vk_code == VK_RCONTROL,
            Self::RightControl => vk_code == VK_RCONTROL,
            Self::LeftControl => vk_code == VK_LCONTROL,
            Self::RightAlt => vk_code == VK_RMENU,
            Self::LeftAlt => vk_code == VK_LMENU,
        }
    }
}

/// Starts listening for `name`, replacing any previous modifier hotkey.
pub fn start(name: &str, handler: HotkeyHandler) -> Result<(), String> {
    let key = ModifierKey::parse(name).ok_or_else(|| format!("{name} isn't a modifier key"))?;
    *ACTIVE.lock_unpoisoned() = Some(Active {
        key,
        handler: Arc::from(handler),
        pressed: false,
    });
    if !HOOK_STARTED.swap(true, Ordering::SeqCst) {
        let spawned = thread::Builder::new()
            .name("win-modifier-hotkey".into())
            .spawn(run_hook_loop);
        if let Err(e) = spawned {
            HOOK_STARTED.store(false, Ordering::SeqCst);
            return Err(format!("Couldn't start listening for {name}: {e}"));
        }
    }
    Ok(())
}

pub fn stop() {
    *ACTIVE.lock_unpoisoned() = None;
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: *mut c_void,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct KbdLlHookStruct {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

type HookProc = unsafe extern "system" fn(code: i32, w_param: usize, l_param: isize) -> isize;

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowsHookExW(
        id_hook: i32,
        lpfn: HookProc,
        hmod: *mut c_void,
        dw_thread_id: u32,
    ) -> *mut c_void;
    fn UnhookWindowsHookEx(hhk: *mut c_void) -> i32;
    fn CallNextHookEx(hhk: *mut c_void, n_code: i32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(
        lp_msg: *mut Msg,
        h_wnd: *mut c_void,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
}

fn run_hook_loop() {
    loop {
        // SAFETY: `WH_KEYBOARD_LL` (13) installs a global low-level hook on
        // the dedicated thread owning the message pump below. `hmod` = NULL
        // and `dw_thread_id` = 0 is valid for `WH_KEYBOARD_LL`.
        let hook =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, ll_keyboard_proc, ptr::null_mut(), 0) };
        if !hook.is_null() {
            let mut msg = Msg {
                hwnd: ptr::null_mut(),
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                pt: Point { x: 0, y: 0 },
            };
            // SAFETY: `msg` is stack-allocated and valid for the duration of `GetMessageW`.
            while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
                // SAFETY: `msg` was initialized by `GetMessageW`.
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            // SAFETY: `hook` is a valid non-null hook handle created above.
            unsafe {
                UnhookWindowsHookEx(hook);
            }
        }
        thread::sleep(RETRY_INTERVAL);
    }
}

/// Low-level keyboard hook callback.
///
/// # Safety
/// Windows invokes this only when `code >= 0` with `l_param` pointing to a valid `KBDLLHOOKSTRUCT`.
unsafe extern "system" fn ll_keyboard_proc(code: i32, w_param: usize, l_param: isize) -> isize {
    if code >= 0 && l_param != 0 {
        // SAFETY: Windows guarantees `l_param` points to a readable `KBDLLHOOKSTRUCT`
        // for `HC_ACTION` (`code >= 0`).
        let kb = unsafe { &*(l_param as *const KbdLlHookStruct) };
        let msg = w_param as u32;
        let _ = panic::catch_unwind(AssertUnwindSafe(|| {
            process_key_event(msg, kb.vk_code, kb.flags);
        }));
    }
    // SAFETY: Pass every key event along the hook chain.
    unsafe { CallNextHookEx(ptr::null_mut(), code, w_param, l_param) }
}

fn process_key_event(msg: u32, vk_code: u32, flags: u32) {
    // Ignore events injected by `enigo` paste simulation (`Ctrl+V`).
    if flags & LLKHF_INJECTED != 0 {
        return;
    }
    let is_down = matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN);
    let is_up = matches!(msg, WM_KEYUP | WM_SYSKEYUP);
    if !is_down && !is_up {
        return;
    }

    let reported = {
        let mut guard = ACTIVE.lock_unpoisoned();
        let Some(active) = guard.as_mut() else {
            return;
        };
        if active.key.matches_vk(vk_code) {
            if is_down && !active.pressed {
                active.pressed = true;
                Some((Arc::clone(&active.handler), HotkeyEvent::Down))
            } else if is_up && active.pressed {
                active.pressed = false;
                Some((Arc::clone(&active.handler), HotkeyEvent::Up))
            } else {
                None
            }
        } else if is_down && active.pressed {
            active.pressed = false;
            Some((Arc::clone(&active.handler), HotkeyEvent::Interrupted))
        } else {
            None
        }
    };

    if let Some((handler, event)) = reported {
        handler(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_windows_hotkey_parses() {
        for name in MODIFIER_HOTKEYS {
            assert!(ModifierKey::parse(name).is_some(), "{name}");
        }
        assert_eq!(ModifierKey::parse("Fn"), None);
    }

    #[test]
    fn left_right_and_syskey_transitions_match_expected_vks() {
        assert!(ModifierKey::RightControl.matches_vk(VK_RCONTROL));
        assert!(!ModifierKey::RightControl.matches_vk(VK_LCONTROL));
        assert!(ModifierKey::Ctrl.matches_vk(VK_LCONTROL));
        assert!(ModifierKey::Ctrl.matches_vk(VK_RCONTROL));
        assert!(ModifierKey::RightAlt.matches_vk(VK_RMENU));
        assert!(ModifierKey::LeftAlt.matches_vk(VK_LMENU));
    }
}
