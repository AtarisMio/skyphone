mod devices;
mod preview;
mod session;
mod state;
mod tray;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use session::AppController;
use state::{AppSnapshot, Preferences};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent, Wry};

static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn get_state(ctrl: tauri::State<'_, Arc<AppController>>) -> AppSnapshot {
    ctrl.snapshot()
}

#[tauri::command]
fn subscribe_frames(channel: tauri::ipc::Channel, ctrl: tauri::State<'_, Arc<AppController>>) {
    ctrl.subscribe_frames(channel);
    ctrl.start_polling();
}

#[tauri::command]
async fn start_oauth(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<String, String> {
    Arc::clone(&ctrl).start_oauth().await
}

#[tauri::command]
async fn cancel_oauth(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<(), String> {
    ctrl.cancel_oauth().await;
    Ok(())
}

#[tauri::command]
async fn import_codex(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<(), String> {
    Arc::clone(&ctrl).import_codex_credentials().await
}

#[tauri::command]
async fn logout(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<(), String> {
    Arc::clone(&ctrl).logout().await
}

#[tauri::command]
async fn connect_device(
    device_id: Option<String>,
    ctrl: tauri::State<'_, Arc<AppController>>,
) -> Result<(), String> {
    Arc::clone(&ctrl).connect_device(device_id).await
}

#[tauri::command]
async fn disconnect_device(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<(), String> {
    ctrl.disconnect().await;
    Ok(())
}

#[tauri::command]
async fn send_instruction(
    text: String,
    ctrl: tauri::State<'_, Arc<AppController>>,
) -> Result<(), String> {
    ctrl.send_instruction(text).await
}

#[tauri::command]
async fn set_voice(
    enabled: bool,
    ctrl: tauri::State<'_, Arc<AppController>>,
) -> Result<(), String> {
    ctrl.set_voice(enabled).await
}

#[tauri::command]
fn select_device(device_id: Option<String>, ctrl: tauri::State<'_, Arc<AppController>>) {
    ctrl.select_device(device_id);
}

#[tauri::command]
async fn update_preferences(
    prefs: Preferences,
    ctrl: tauri::State<'_, Arc<AppController>>,
) -> Result<(), String> {
    Arc::clone(&ctrl).update_preferences(prefs).await
}

#[tauri::command]
async fn refresh_devices(ctrl: tauri::State<'_, Arc<AppController>>) -> Result<(), String> {
    Arc::clone(&ctrl).refresh_devices_manual().await;
    Ok(())
}

#[tauri::command]
fn hide_to_tray(window: tauri::WebviewWindow) {
    let _ = window.hide();
}

pub(crate) fn quit_app(app: &AppHandle<Wry>, ctrl: &Arc<AppController>) {
    if SHUTTING_DOWN.swap(true, Ordering::SeqCst) {
        return;
    }
    let app_handle = app.clone();
    let controller = Arc::clone(ctrl);
    tauri::async_runtime::spawn(async move {
        controller.shutdown().await;
        app_handle.exit(0);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_state,
            subscribe_frames,
            start_oauth,
            cancel_oauth,
            import_codex,
            logout,
            connect_device,
            disconnect_device,
            send_instruction,
            set_voice,
            select_device,
            update_preferences,
            refresh_devices,
            hide_to_tray,
        ])
        .setup(|app| {
            let controller = AppController::new(app.handle().clone())?;
            tray::setup_tray(app.handle(), &controller)?;

            app.manage(controller);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if SHUTTING_DOWN.load(Ordering::SeqCst) {
                    return;
                }
                api.prevent_close();
                #[cfg(windows)]
                quit_app(window.app_handle(), &window.state::<Arc<AppController>>());
                #[cfg(not(windows))]
                let _ = window.hide();
            }
        });

    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building skyphone desktop app");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            if !SHUTTING_DOWN.load(Ordering::SeqCst) {
                api.prevent_exit();
                if let Some(ctrl) = app_handle
                    .try_state::<Arc<AppController>>()
                    .map(|s| Arc::clone(&s))
                {
                    quit_app(app_handle, &ctrl);
                }
            }
        }
    });
}
