use crate::blue_client::BlueClient;
use crate::commands::credentials::save_credentials;
use crate::state::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn login(
    username: String,
    password: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let client = BlueClient::new(&app, true).map_err(|e| e.to_string())?;

    if client.needs_auth() {
        client.auth(&username, &password).await.map_err(|e| e.to_string())?;
        save_credentials(username, password, app).await?;
    } else if client.needs_refresh() {
        client.refresh_token().await.map_err(|e| e.to_string())?;
    }

    *state.client.lock().await = Some(client);
    Ok(())
}
