use std::sync::{Arc, Mutex};
use arboard::{Clipboard, Error as ClipboardError};
use tokio::sync::broadcast::Sender;
use tokio::time::{sleep, Duration};
use once_cell::sync::Lazy;

// Tracks last clipboard content
static LAST_CLIPBOARD: Lazy<Arc<Mutex<String>>> =
    Lazy::new(|| Arc::new(Mutex::new(String::new())));

pub async fn clipboard_watcher(tx: Sender<String>) {
    let mut clipboard = match Clipboard::new() {
        Ok(cb) => cb,
        Err(e) => {
            eprintln!("❌ Failed to initialize clipboard: {:?}", e);
            return;
        }
    };

    loop {
        match clipboard.get_text() {
            Ok(new_clip) => {
                // Normalize clipboard text (remove CRLF vs LF issues)
                let normalized_clip = new_clip.replace("\r\n", "\n");

                let mut last = LAST_CLIPBOARD.lock().unwrap();
                if *last != normalized_clip {
                    *last = normalized_clip.clone(); // Update cached value
                    println!("📋 New clipboard content ws: {}", normalized_clip);

                    match tx.send(normalized_clip.clone()) {
                        Ok(count) if count > 0 => {
                            println!("📡 Sent clipboard to {} receiver(s)", count);
                        }
                        Ok(_) => {
                            println!("📡 Clipboard updated, but no active receivers");
                        }
                        Err(e) => {
                            println!("⚠️ Broadcast failed: {:?}", e);
                        }
                    }
                }
            }
            Err(ClipboardError::ContentNotAvailable) => {
                // skip non-text content
            }
            Err(ClipboardError::Unknown { .. }) => {
                // likely binary or image — ignore silently
            }
            Err(err) => {
                eprintln!("❌ Unexpected clipboard error: {:?}", err);
                sleep(Duration::from_millis(800)).await;
                continue;
            }
        }

        // 💤 Gentle polling avoids conflicts with other apps
        sleep(Duration::from_millis(1500)).await;
    }
}
