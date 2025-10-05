#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth;
mod token;
mod routes;
mod db;
mod feature; // ✅ Add this
mod ShareOpen;
mod media_control; // ✅ Add this
mod media; // ✅ Add 
mod media_state; // ✅ Add this
mod button_actions; // ✅ Add this

use crate::ShareOpen::handle_ws_content;
use crate::feature::clipboard_watcher; 
use crate::auth::AUTH_STATE;
use crate::token::generate_ephemeral_token;
use crate::routes::build_router;
use app_lib::auth::AuthState;
use std::net::UdpSocket;
use hostname::get;
use db::get_device_name;
use tauri::{AppHandle, Manager, WindowEvent};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton};


use tauri_plugin_autostart::{init as autostart_init, MacosLauncher, ManagerExt};


// #[tokio::main]
// async fn main() {
//     println!("🔁 Tauri main.rs started");

//     tokio::spawn(async {
//         build_router().await;
//     });

//     tauri::Builder::default()
//         .setup(|app| {
//     let app_handle = app.handle().clone();

//     // build the tray menu
//     let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
//     let tray_menu = Menu::with_items(app, &[&quit])?;

//     // build the tray icon
//     TrayIconBuilder::new()
//       .icon(app.default_window_icon().unwrap().clone())
//       .menu(&tray_menu)
//       .tooltip("📡 PC Pairing is running")
//       .on_tray_icon_event(move |_app, event| {
//         if let TrayIconEvent::Click { button, .. } = event {
//           match button {
//             MouseButton::Right => { /* show context menu; do nothing */ }
//             MouseButton::Left  => {
//               if let Some(w) = app_handle.get_webview_window("main") {
//                 let _ = w.show();
//                 let _ = w.set_focus();
//               }
//             }
//             _ => {}
//           }
//         }
//       })
//       .on_menu_event(|app, event| {
//         if event.id.as_ref() == "quit" {
//           app.exit(0);
//         }
//       })
//       .build(app)?;

//     Ok(())
//   })
//   .on_window_event(|app, event| {
//     if let WindowEvent::CloseRequested { api, .. } = event {
//         if let Some(window) = app.get_webview_window("main") {
//             let _ = window.hide(); // Hides the window instead of quitting
//         }
//         api.prevent_close(); // Prevent the app from exiting
//     }
// })
//   .invoke_handler(tauri::generate_handler![
//             get_qr_payload,
//             is_paired,
//             logout,
//             device_name,
//             quit_app,
//             delete_table,
//             device_ip,
            
//         ])
//   // … rest of your builder …
//   .run(tauri::generate_context!())
//   .expect("❌ Tauri failed");
// }


#[tokio::main]
async fn main() {
    println!("🔁 main.rs started");

    tokio::spawn(async {
        build_router().await;
    });

    tauri::Builder::default()
        .plugin(autostart_init(MacosLauncher::LaunchAgent, None)) // ✅ No "--hidden"
        .setup(|app| {
            println!("🔧 setup started");

            // Enable autostart with log
            let manager = app.handle().autolaunch();
            match manager.enable() {
                Ok(_) => println!("✅ autostart enabled"),
                Err(e) => eprintln!("❌ autostart failed: {e}"),
            }

            let app_handle = app.handle().clone();

            // Tray setup
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("❌ No default window icon").clone())

                .menu(&tray_menu)
                .tooltip("📡 PC Pairing is running")
                .on_tray_icon_event(move |_app, event| {
                    if let TrayIconEvent::Click { button, .. } = event {
                        if matches!(button, MouseButton::Left) {
                        if let Some(w) = app_handle.get_webview_window("main") {
                            let is_visible = w.is_visible().unwrap_or(false);
                            if is_visible {
                            let _ = w.hide();
                            } else {
                            let _ = w.show();
                            let _ = w.set_focus();
                            }
                        }
                        }
                    }
                })
                .on_menu_event(|app, event| {
                    if event.id.as_ref() == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;

            Ok(())
        })
       .on_window_event(|event_window, event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            let _ = event_window.hide();
            api.prevent_close();
        }
        })


        .invoke_handler(tauri::generate_handler![
            get_qr_payload,
            is_paired,
            logout,
            device_name,
            quit_app,
            delete_table,
            device_ip,
        ])
        .run(tauri::generate_context!())
        .expect("❌ Tauri failed");
}


#[tauri::command]
fn get_qr_payload() -> Option<String> {
    let auth = AUTH_STATE.lock().unwrap();
    if auth.is_valid("dummy") {
        return None;
    }

    let token = generate_ephemeral_token("secret_seed");

    // Get PC name
    let pc_name = get().ok()
        .and_then(|name| name.into_string().ok())
        .unwrap_or("Unknown-PC".to_string());

    // Get local IP
    let local_ip = UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("8.8.8.8:80")?;
            socket.local_addr()
        })
        .map(|addr| addr.ip().to_string())
        .unwrap_or("0.0.0.0".to_string());

    Some(serde_json::json!({
        "Pc_Info": {
            "ephemeral_token": token,
            "Pc_Name": pc_name,
            "Pc_IP": local_ip,
            "Pc_Port": "7878"
        }
    }).to_string())
}

#[tauri::command]
fn is_paired() -> bool {
    db::is_device_paired()
}

#[tauri::command]
fn logout() -> bool {
    db::clear_device().is_ok()
    
}
#[tauri::command]
fn device_name() -> Option<String> {
    db::get_device_name()
}

#[tauri::command]
fn device_ip() -> Option<String> {
    db::get_device_ip()
}


#[tauri::command]
fn delete_table() -> String {
    match db::drop_table() {
        Ok(_) => "✅ Table dropped successfully.".to_string(),
        Err(e) => format!("❌ Failed to drop table: {}", e),
    }
}

#[tauri::command]
fn quit_app(app_handle: tauri::AppHandle) {
    app_handle.exit(0);
}