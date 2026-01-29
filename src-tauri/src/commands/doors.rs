use crate::blue_client::{AccessId, Pairing};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_pairings(state: State<'_, AppState>) -> Result<Vec<Pairing>, String> {
    let mut client_guard = state.client.lock().await;
    let client = client_guard
        .as_mut()
        .ok_or("Not authenticated. Please login first.")?;

    if client.needs_refresh() {
        client.refresh_token().await.map_err(|e| e.to_string())?;
    }

    client.pairings().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_door(
    device_id: String,
    access_id: AccessId,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut client_guard = state.client.lock().await;
    let client = client_guard
        .as_mut()
        .ok_or("Not authenticated. Please login first.")?;

    if client.needs_refresh() {
        client.refresh_token().await.map_err(|e| e.to_string())?;
    }

    client
        .directed_opendoor(&device_id, &access_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn call_f1(device_id: String, state: State<'_, AppState>) -> Result<String, String> {
    let mut client_guard = state.client.lock().await;
    let client = client_guard
        .as_mut()
        .ok_or("Not authenticated. Please login first.")?;

    if client.needs_refresh() {
        client.refresh_token().await.map_err(|e| e.to_string())?;
    }

    client.f1(&device_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_first_door(state: State<'_, AppState>) -> Result<String, String> {
    let mut client_guard = state.client.lock().await;
    let client = client_guard
        .as_mut()
        .ok_or("Not authenticated. Please login first.")?;

    if client.needs_refresh() {
        client.refresh_token().await.map_err(|e| e.to_string())?;
    }

    let pairings = client.pairings().await.map_err(|e| e.to_string())?;
    
    if pairings.is_empty() {
        return Err("No pairings available".to_string());
    }

    for pairing in &pairings {
        if let Some(access_door_map) = &pairing.access_door_map {
            for door in access_door_map.values() {
                if door.visible {
                    return client
                        .directed_opendoor(&pairing.device_id, &door.access_id)
                        .await
                        .map_err(|e| e.to_string());
                }
            }
        }
    }

    Err("No doors available to open".to_string())
}
