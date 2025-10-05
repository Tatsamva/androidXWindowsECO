
pub mod auth;
mod token;
mod routes;
pub mod db;
pub mod feature;
mod ShareOpen;
mod media_control;
mod media;
mod media_state;
mod button_actions;


pub use ShareOpen::handle_ws_content;
pub use auth::*;
pub use token::*;
pub use routes::*;
pub use db::*;
pub use feature::*;
pub use media_control::*;
pub use media::*;
pub use media_state::*;
pub use button_actions::*;

use std::sync::Mutex;
use std::sync::LazyLock;

pub static AUTH_STATE: LazyLock<Mutex<AuthState>> = LazyLock::new(|| {
    Mutex::new(AuthState::new())
});


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::thread::spawn(|| {
        let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
        rt.block_on(async {
            crate::routes::build_router().await;
        });
    });

    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}
