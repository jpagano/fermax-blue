use crate::state::AppState;
use tauri::{AppHandle, Manager};

#[allow(deprecated)]
use cocoa::appkit::{NSApp, NSApplication, NSApplicationActivationPolicy};

pub fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::WindowEvent;

    #[allow(deprecated)]
    unsafe {
        let app_instance = NSApp();
        app_instance.setActivationPolicy_(NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory);
    }

    for window in app.webview_windows().values() {
        let window_handle = window.clone();
        let _ = window.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window_handle.hide();
            }
        });
    }

    setup_tray(app.app_handle()).map_err(|e| Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())) as Box<dyn std::error::Error>)?;

    Ok(())
}

fn setup_tray(app: &AppHandle) -> Result<(), tauri::Error> {
    use tauri::{
        menu::{Menu, MenuItem},
        tray::TrayIconBuilder,
    };

    let open_door_item = MenuItem::with_id(app, "open_door", "Open Door", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_door_item, &quit_item])?;

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .icon_as_template(true)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            handle_tray_menu_event(app, event);
        })
        .build(app)?;

    Ok(())
}

fn handle_tray_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let app_handle = app.clone();
    match event.id.as_ref() {
        "open_door" => {
            tauri::async_runtime::spawn(async move {
                let state = app_handle.state::<AppState>();
                let mut client_guard = state.client.lock().await;
                
                let client = match client_guard.as_mut() {
                    Some(c) => c,
                    None => {
                        eprintln!("Not authenticated. Please login first.");
                        return;
                    }
                };

                if client.needs_refresh() {
                    if let Err(e) = client.refresh_token().await {
                        eprintln!("Failed to refresh token: {}", e);
                        return;
                    }
                }

                match client.pairings().await {
                    Ok(pairings) => {
                        if pairings.is_empty() {
                            eprintln!("No pairings available");
                            return;
                        }

                        for pairing in &pairings {
                            if let Some(access_door_map) = &pairing.access_door_map {
                                for door in access_door_map.values() {
                                    if door.visible {
                                        match client.directed_opendoor(&pairing.device_id, &door.access_id).await {
                                            Ok(_) => {
                                                println!("Door opened successfully");
                                            }
                                            Err(e) => {
                                                eprintln!("Failed to open door: {}", e);
                                            }
                                        }
                                        return;
                                    }
                                }
                            }
                        }
                        eprintln!("No doors available to open");
                    }
                    Err(e) => {
                        eprintln!("Failed to get pairings: {}", e);
                    }
                }
            });
        }
        "quit" => {
            app.exit(0);
        }
        _ => {
            println!("menu item {:?} not handled", event.id);
        }
    }
}
