use std::process::Command;

pub fn handle_ws_content(content: &str) {
    // Check if the content is a link (basic check)
    if content.starts_with("http://") || content.starts_with("https://") {
        // Attempt to open the link in Google Chrome
        if let Err(e) = Command::new("cmd")
            .args(&["/C", "start", "chrome", content])
            .spawn()
        {
            eprintln!("❌ Failed to open link in Chrome: {:?}", e);
        } else {
            println!("🌐 Opened link in Chrome: {}", content);
        }
    } else {
        println!("ℹ️ Ignored non-link content: {}", content);
    }
}
