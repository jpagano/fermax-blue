use tauri_plugin_keyring::KeyringExt;

const SERVICE_NAME: &str = "fermax-blue";

#[derive(serde::Serialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[tauri::command]
pub async fn save_credentials(
    username: String,
    password: String,
    app: tauri::AppHandle,
) -> Result<(), String> {
    app.keyring()
        .set_password(SERVICE_NAME, "username", &username)
        .map_err(|e| format!("Failed to save username: {}", e))?;
    app.keyring()
        .set_password(SERVICE_NAME, "password", &password)
        .map_err(|e| format!("Failed to save password: {}", e))?;
    Ok(())
}

#[tauri::command]
pub async fn load_credentials(app: tauri::AppHandle) -> Result<Option<Credentials>, String> {
    let username = match app.keyring().get_password(SERVICE_NAME, "username") {
        Ok(Some(u)) => u,
        Ok(None) => return Ok(None),
        Err(_) => return Ok(None),
    };
    let password = match app.keyring().get_password(SERVICE_NAME, "password") {
        Ok(Some(p)) => p,
        Ok(None) => return Ok(None),
        Err(_) => return Ok(None),
    };
    Ok(Some(Credentials { username, password }))
}

#[tauri::command]
pub async fn delete_credentials(app: tauri::AppHandle) -> Result<(), String> {
    let _ = app.keyring().delete_password(SERVICE_NAME, "username");
    let _ = app.keyring().delete_password(SERVICE_NAME, "password");
    Ok(())
}
