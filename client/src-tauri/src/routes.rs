// ----------------- Axum Web Framework Imports -----------------
use crate::db;
use axum::{
    routing::{get, post},
    extract::{Multipart,DefaultBodyLimit,Json, ws::{WebSocketUpgrade, WebSocket, Message}},
    response::IntoResponse,
    http::StatusCode,
    Router,
    
};
use tower::ServiceBuilder;
use std::{fs::File, io::Write};
use dirs;
use std::fs;
use std::path::PathBuf;
use tokio::io::{AsyncWriteExt, BufWriter};
use futures::StreamExt;
use futures_util::TryStreamExt;
// ----------------- Other Helper Libraries -----------------
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast, broadcast::Receiver, broadcast::Sender};
use serde_json::{Value, json};
use chrono::Utc;
use sha2::{Sha256, Digest};
use hex;
use std::sync::atomic::{AtomicBool, Ordering};
use serde::Deserialize;

// ----------------- Local Imports -----------------
use crate::media_state::MediaState;
use crate::button_actions::handle_button_action;
use crate::feature::clipboard_watcher;
use crate::AUTH_STATE;
use crate::ShareOpen;
use crate::media::send_status_update;
use crate::media_state::get_current_media_state;
use crate::media_control::{play_pause,next_track,prev_track};
use futures_util::{ SinkExt};
use axum::extract::State;
use tokio::time::{interval, Duration};
use once_cell::sync::Lazy;
use tokio::time::sleep;

#[derive(Deserialize)]
#[serde(tag = "type")]
enum WsMessage {
    Auth { secure_token: String,last_ip: String },
    ClipboardSync { content: String },
    Share { content: String },
    Ping,
    MediaControl { action: String },
    AppControl{ action: String}
}




pub static MEDIA_TX: Lazy<broadcast::Sender<MediaState>> = Lazy::new(|| {
    let (tx, _rx) = broadcast::channel(10); // correct: use only the sender
    tx
});
// ===================================================================
// 📺 FUNCTION: media_state_watcher — Monitors media state changes and broadcasts updates

pub async fn media_state_watcher() {
    let last_state = Arc::new(Mutex::new(None::<MediaState>));
    let tx = MEDIA_TX.clone();

    loop {
        if let Some(state) = get_current_media_state() {
            let mut last = last_state.lock().await;
            println!("🔄 Checking media state: {:?}", state);
            let changed = match &*last {
                Some(prev) => {
                    prev.title != state.title
                        || prev.is_playing != state.is_playing
                        || prev.current_time != state.current_time
                        || prev.duration != state.duration
                }
                None => true,
            };

            if changed {
                *last = Some(state.clone());

                if let Err(e) = tx.send(state) {
                    eprintln!("⚠️ Media broadcast failed: {:?}", e);
                } else {
                    println!("📡 Media update broadcasted");
                }
            }
        }

        sleep(Duration::from_millis(500)).await;
    }
}


// ===================================================================
// 🛠️ FUNCTION: build_router — Starts the Axum web server and defines routes
// ===================================================================
pub async fn build_router() {
    println!("🛰️ Axum server initialized");

    let (tx, _) = tokio::sync::broadcast::channel::<String>(10);
    tokio::spawn(clipboard_watcher(tx.clone()));
    tokio::spawn(media_state_watcher());
    let app = Router::new()
        .route("/api/qrscan", post(handle_qrscan))
        .route("/ws", get(ws_handler)) // ✅ This line stays as-is
        .with_state(tx)
        .route("/api/upload", post(handle_file_upload)).layer(
            ServiceBuilder::new()
                .layer(DefaultBodyLimit::max(1_000_000_000)), // 1GB limit
        );

    let addr: std::net::SocketAddr = "0.0.0.0:7878".parse().unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("✅ Axum WebSocket server running at ws://{addr}");
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

// ===================================================================
// 🧠 FUNCTION: handle_qrscan — Handles POST requests with secure and ephemeral tokens
// ===================================================================
pub async fn handle_qrscan(Json(payload): Json<Value>) -> impl IntoResponse {
    let ephemeral = payload["ephemeral_token"].as_str().unwrap_or("");
    let secure = payload["secure_token"].as_str().unwrap_or("");
    let device_name = payload["device_name"].as_str().unwrap_or("Unknown");

    println!("🔐 QR scan received: secure={}, ephemeral={}, device_name={}", secure, ephemeral, device_name);

    if is_valid_ephemeral_token(ephemeral) {
        let mut auth = AUTH_STATE.lock().unwrap();
        auth.add_token(secure.to_string());

        match db::insert_device(&secure, &device_name) {
            Ok(_) => (
                StatusCode::OK,
                Json(json!({"status": "ok", "message": "Token accepted"})),
            ),
            Err(e) => {
                eprintln!("❌ DB error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"status": "error", "message": "Database error"})),
                )
            }
        }
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"status": "error", "message": "Invalid ephemeral token"})),
        )
    }
}
// ===================================================================
// 🗂️ FUNCTION: handle_file_upload — Handles multipart file uploads with secure token validation
// ===================================================================
pub async fn handle_file_upload(mut multipart: Multipart) -> impl IntoResponse {
    // Use Downloads folder as the upload dir
    let upload_dir = dirs::download_dir().unwrap_or_else(|| std::env::current_dir().unwrap().join("uploads"));

    // Create the uploads folder if it doesn't exist
    if let Err(err) = fs::create_dir_all(&upload_dir) {
        eprintln!("❌ Failed to create upload dir: {}", err);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "message": "Failed to create upload directory" })),
        );
    }
    println!("📂 Upload directory: {:?}", upload_dir);

    // Variable to hold the extracted secure_token string
    let mut token_to_validate = None;

    // Process all parts of the incoming multipart form
    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap_or("unknown").to_string();

        if name == "secure_token" {
            // Extract the secure_token text from the field
            token_to_validate = Some(field.text().await.unwrap_or_default());
            continue;
        }

        // If the field is a file: extract filename and stream contents
        if let Some(file_name) = field.file_name() {
            let mut file_path = upload_dir.join(file_name);

            match tokio::fs::File::create(&file_path).await {
                Ok(file) => {
                    let mut writer = BufWriter::new(file);
                    let mut stream = field.into_stream();

                    while let Some(chunk) = stream.next().await {
                        match chunk {
                            Ok(data) => {
                                if let Err(err) = writer.write_all(&data).await {
                                    eprintln!("❌ File write error: {}", err);
                                    return (
                                        StatusCode::INTERNAL_SERVER_ERROR,
                                        Json(json!({ "status": "error", "message": "Failed to write file" })),
                                    );
                                }
                            }
                            Err(err) => {
                                eprintln!("❌ Chunk read error: {}", err);
                                return (
                                    StatusCode::INTERNAL_SERVER_ERROR,
                                    Json(json!({ "status": "error", "message": "Failed to read file chunk" })),
                                );
                            }
                        }
                    }

                    if let Err(err) = writer.flush().await {
                        eprintln!("❌ File flush error: {}", err);
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({ "status": "error", "message": "Failed to flush file" })),
                        );
                    }
                }
                Err(err) => {
                    eprintln!("❌ File create error: {}", err);
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "status": "error", "message": "Failed to create file" })),
                    );
                }
            }
        }
    }

    // Ensure secure_token was sent, and validate it
    match token_to_validate {
        Some(token) => {
            if !db::is_token_valid(&token) {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({ "status": "error", "message": "Invalid secure_token" })),
                );
            }
        }
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "status": "error", "message": "Missing secure_token" })),
            );
        }
    }

    // ✅ If all succeeded, return success
    (
        StatusCode::OK,
        Json(json!({ "status": "ok", "message": "Files uploaded successfully" })),
    )
}


// ===================================================================
// 🔑 FUNCTION: is_valid_ephemeral_token — Validates the ephemeral token
// ===================================================================
fn is_valid_ephemeral_token(received: &str) -> bool {
    let now = Utc::now().timestamp() / 1300;
    let seed = "secret_seed";

    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    hasher.update(now.to_string().as_bytes());
    let expected = hex::encode(hasher.finalize());

    received == expected
}

// ===================================================================
// 🔌 FUNCTION: ws_handler — Upgrades a GET request to a WebSocket connection
// ===================================================================
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(tx): State<Sender<String>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, tx.clone()))
}
pub async fn handle_socket(socket: WebSocket, tx: Sender<String>) {
    println!("🔗 WebSocket connection established");

    let (mut ws_sender, mut ws_receiver) = socket.split();
    let allow_clipboard_push = Arc::new(AtomicBool::new(false));

    // Clone for heartbeat task
    let heartbeat_sender = Arc::new(Mutex::new(ws_sender));
    let heartbeat_socket = Arc::clone(&heartbeat_sender);

    // ❤️ Heartbeat
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(42));
        loop {
            interval.tick().await;
            let heartbeat = json!({
                "type": "heartbeat",
                "timestamp": Utc::now().timestamp()
            });

            let mut sender = heartbeat_socket.lock().await;
            if sender.send(Message::Text(heartbeat.to_string())).await.is_err() {
                println!("❌ Failed to send heartbeat");
                break;
            }
            println!("💓 Sent heartbeat");
        }
    });

    let auth_sender = Arc::clone(&heartbeat_sender);
    let clipboard_flag = Arc::clone(&allow_clipboard_push);

    // 📥 Handle incoming messages
    while let Some(Ok(msg)) = ws_receiver.next().await {
        match msg {
            Message::Text(txt) => {
                match serde_json::from_str::<WsMessage>(&txt) {
                    Ok(WsMessage::Auth { secure_token , last_ip}) => {
                        if db::is_token_valid(&secure_token) {
                           
                            db::update_ip(&secure_token, &last_ip);
                            clipboard_flag.store(true, Ordering::SeqCst);

                            let auth_response = json!({
                                "type": "auth_result",
                                "status": "ok",
                                "message": "Authorized"
                            });

                            let mut sender = auth_sender.lock().await;
                            let _ = sender.send(Message::Text(auth_response.to_string())).await;

                            // 🟢 Start clipboard sync
                            let mut rx = tx.subscribe();
                            let sync_sender = Arc::clone(&auth_sender);

                            tokio::spawn(async move {
                                println!("📡 Clipboard sync started for this client");

                                while let Ok(content) = rx.recv().await {
                                    println!("📋 New clipboard content: {}", content);
                                    let payload = json!({
                                        "type": "clipboard_update",
                                        "content": content
                                    });

                                    let mut sender = sync_sender.lock().await;
                                    match sender.send(Message::Text(payload.to_string())).await {
                                        Ok(_) => println!("📤 Sent clipboard update: {}", content),
                                        Err(e) => {
                                            eprintln!("❌ Send failed: {:?}", e);
                                            break;
                                        }
                                    }
                                }

                                println!("🔚 Clipboard sync loop exited for this client");
                            });

                           // 🟢 Start media sync
                            let mut rx = MEDIA_TX.subscribe();
                            let sync_sender = Arc::clone(&auth_sender);

                            tokio::spawn(async move {
                                println!("🎵 Media sync started for client");

                                while let Ok(state) = rx.recv().await {
                                    match send_status_update(
                                        sync_sender.clone(),
                                        &state.title,
                                        state.is_playing,
                                        state.current_time,
                                        state.duration,
                                        &state.thumbnail,
                                    )
                                    .await
                                    {
                                        Ok(_) => println!("✅ Sent media status to client"),
                                        Err(e) => {
                                            eprintln!("❌ Failed to send media status: {:?}", e);
                                            break;
                                        }
                                    }
                                }

                                println!("🔚 Media sync stopped for this client");
                            });



                            println!("✅ Client authorized with secure token: {}", secure_token);

                        } else {
                            println!("❌ Unauthorized token: {}", secure_token);
                            let err_msg = json!({
                                "type": "auth_result",
                                "status": "error",
                                "message": "Unauthorized"
                            });

                            let mut sender = auth_sender.lock().await;
                            let _ = sender.send(Message::Text(err_msg.to_string())).await;
                        }
                    }

                    Ok(WsMessage::Ping) => {
                        println!("📶 Ping received");
                    }

                    Ok(WsMessage::ClipboardSync { content }) => {
                        println!("📲 Received clipboard from mobile: {}", content);
                        // Optionally, you could now store it, forward it, or write to the PC clipboard
                    }
                    Ok(WsMessage::Share { content }) => {
                        println!("📲 Received Share from mobile: {}", content);
                        ShareOpen::handle_ws_content(&content);
                        // Optionally, you could now store it, forward it, or write to the PC clipboard
                    }
                    Ok(WsMessage::MediaControl { action }) => {
                        println!("🎵 Media control action: {}", action);
                        // Handle media control actions here
                        // For example, you could pause, play, or skip media
                        if(action =="pause/play")
                        {
                            play_pause();
                        }
                        else if(action == "next")
                        {
                            next_track();
                        }
                        else if(action == "previous")
                        {
                            prev_track();
                        }
                    }
                    Ok(WsMessage::AppControl { action }) => {
                        println!("📱 App control action: {}", action);
                        // Handle app control actions here
                        // For example, you could open a specific app or perform an action
                        if action == "volume_up" {
                            handle_button_action(&action);
                        } else if action == "volume_down" {
                            handle_button_action(&action);
                        } else {
                            println!("⚠️ Unknown app control action: {}", action);
                        }
                    }
                    Err(_) => {
                        println!("❌ Invalid message format");
                        let err = json!({
                            "type": "error",
                            "message": "Invalid message format"
                        });

                        let mut sender = auth_sender.lock().await;
                        let _ = sender.send(Message::Text(err.to_string())).await;
                    }
                }
            }

            Message::Close(_) => {
                println!("🔌 Client closed WebSocket");
                break;
            }

            _ => {}
        }
    }

    println!("🔌 Client disconnected (recv loop)");
}