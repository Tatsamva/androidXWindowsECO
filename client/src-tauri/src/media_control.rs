use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};
use windows::Win32::Foundation::{HWND};
use std::thread;
use std::time::Duration;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

// Send a key down or up event
fn send_key(key: VIRTUAL_KEY, is_down: bool) {
    unsafe {
        let flags = if is_down {
            KEYEVENTF_EXTENDEDKEY
        } else {
            KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
        };
        keybd_event(key.0 as u8, 0, flags, 0);
    }
}

// Tap a key: press and release with delay
fn tap_key(key: VIRTUAL_KEY) {
    send_key(key, true);
    thread::sleep(Duration::from_millis(50));
    send_key(key, false);
}

// Tap a key combo: modifier + key
fn tap_combo(modifier: VIRTUAL_KEY, key: VIRTUAL_KEY) {
    send_key(modifier, true);
    send_key(key, true);
    thread::sleep(Duration::from_millis(50));
    send_key(key, false);
    send_key(modifier, false);
}

// === CONTEXT-AWARE CHECKS ===

fn get_active_window_title() -> Option<String> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0 == std::ptr::null_mut() {
            return None;
        }

        let mut buffer = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut buffer);

        if len == 0 {
            return None;
        }

        let title = OsString::from_wide(&buffer[..len as usize]).to_string_lossy().to_string();
        Some(title)
    }
}

fn is_youtube_focused() -> bool {
    if let Some(title) = get_active_window_title() {
        title.contains("YouTube")
    } else {
        false
    }
}

fn is_spotify_focused() -> bool {
    if let Some(title) = get_active_window_title() {
        title.contains("Spotify")
    } else {
        false
    }
}

// === MEDIA CONTROL ===

pub fn play_pause() {
    tap_key(VK_MEDIA_PLAY_PAUSE);
}

pub fn next_track() {
    if is_youtube_focused() {
        simulate_youtube_next();
    } else if is_spotify_focused() {
        simulate_spotify_next();
    } else {
        tap_key(VK_MEDIA_NEXT_TRACK);
    }
}

pub fn prev_track() {
    if is_youtube_focused() {
        simulate_youtube_prev();
    } else if is_spotify_focused() {
        simulate_spotify_prev();
    } else {
        tap_key(VK_MEDIA_PREV_TRACK);
    }
}

// === BROWSER SHORTCUTS ===

fn simulate_youtube_next() {
    tap_combo(VK_SHIFT, VIRTUAL_KEY(0x4E)); // Shift + 'N'
}

fn simulate_youtube_prev() {
    tap_combo(VK_SHIFT, VIRTUAL_KEY(0x50)); // Shift + 'P'
}

fn simulate_spotify_next() {
    tap_combo(VK_CONTROL, VK_RIGHT);
}

fn simulate_spotify_prev() {
    tap_combo(VK_CONTROL, VK_LEFT);
}
