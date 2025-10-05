// src/media.rs

use serde::Serialize;
use axum::extract::ws::{Message, WebSocket};
use futures::sink::SinkExt;
use tokio::sync::Mutex;
use std::sync::Arc;
use futures::stream::SplitSink;
use axum::Error;
#[derive(Serialize)]
struct MediaPayload {
    title: String,
    isPlaying: bool,
    currentTime: u64,
    duration: u64,
    thumbnail: String,
}

#[derive(Serialize)]
struct MediaWrapper {
    r#type: &'static str,
    data: MediaPayload,
}

pub async fn send_status_update(
    sender: Arc<Mutex<SplitSink<WebSocket, Message>>>,
    title: &str,
    is_playing: bool,
    current_time: u64,
    duration: u64,
    thumbnail: &str,
) -> Result<(), Error> { // ✅ fix return type here
    let payload = MediaWrapper {
        r#type: "mediaData",
        data: MediaPayload {
            title: title.to_string(),
            isPlaying: is_playing,
            currentTime: current_time,
            duration,
            thumbnail: thumbnail.to_string(),
        },
    };

    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let mut sender = sender.lock().await;
    sender.send(Message::Text(json)).await // ✅ returns Result<(), axum::Error>
}