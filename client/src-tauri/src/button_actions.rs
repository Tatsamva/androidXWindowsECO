// src/button_actions.rs

use winapi::um::winuser::{
    keybd_event,
    VK_VOLUME_UP,
    VK_VOLUME_DOWN,
    KEYEVENTF_KEYUP,
};

/// Emulate a physical press+release of VK_VOLUME_UP / VK_VOLUME_DOWN.
/// Windows will natively bump system volume by its standard step (~2%).
pub fn handle_button_action(action: &str) {
    match action {
        "volume_up" => {
            println!("🔊 Emulating VK_VOLUME_UP");
            unsafe {
                // press
                keybd_event(VK_VOLUME_UP as u8, 0, 0, 0);
                // release
                keybd_event(VK_VOLUME_UP as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
        "volume_down" => {
            println!("🔉 Emulating VK_VOLUME_DOWN");
            unsafe {
                keybd_event(VK_VOLUME_DOWN as u8, 0, 0, 0);
                keybd_event(VK_VOLUME_DOWN as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
        other => {
            eprintln!("⚠️ Unknown action: {}", other);
        }
    }
}
