mod blue_client;
mod commands;
mod setup;
mod state;

use commands::{
    delete_credentials, get_pairings, load_credentials, login, open_door, open_first_door,
    save_credentials, call_f1,
};
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_keyring::init())
        .setup(setup::setup_app)
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            login,
            get_pairings,
            open_door,
            open_first_door,
            call_f1,
            save_credentials,
            load_credentials,
            delete_credentials
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}
