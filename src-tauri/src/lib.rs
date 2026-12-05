use std::sync::Mutex;
use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_shell::process::{CommandChild, CommandEvent};
use tauri_plugin_shell::ShellExt;

/// Kept alive so the sidecar can be killed on exit, avoiding an orphaned
/// process that blocks the port on the next launch.
struct SidecarHandle(Mutex<Option<CommandChild>>);

fn kill_sidecar(sidecar_handle: &SidecarHandle) {
    if let Some(child) = sidecar_handle.0.lock().unwrap().take() {
        let _ = child.kill();
    }
}

#[tauri::command]
fn stop_backend(sidecar_handle: tauri::State<SidecarHandle>) {
    kill_sidecar(&sidecar_handle);
    std::thread::sleep(std::time::Duration::from_millis(800));
}

const BLOCKED_ADVICE: &str = concat!(
    "If Windows Security removed or blocked it, open Windows Security > Protection history, ",
    "allow Balce Inventory, then install it again.\n\n",
    "Kama Windows Security imeiondoa au kuizuia, fungua Windows Security > Protection history, ",
    "iruhusu Balce Inventory, kisha isakinishe upya."
);

const STOPPED_ADVICE: &str = concat!(
    "Close Balce Inventory and open it again. If this keeps happening, send the files in ",
    r"%LOCALAPPDATA%\com.balceinv.app\logs to support.",
    "\n\n",
    "Funga Balce Inventory kisha uifungue tena. Ikiendelea hivi, tuma mafaili yaliyo kwenye ",
    r"%LOCALAPPDATA%\com.balceinv.app\logs kwa msaada."
);

fn show_backend_problem(app_handle: &tauri::AppHandle, problem: &str, advice: &str) {
    let message = format!(
        "Balce Inventory could not run its local server (backend.exe).\nSeva ya ndani ya Balce Inventory (backend.exe) imeshindwa kufanya kazi.\n\n{problem}\n\n{advice}"
    );
    app_handle
        .dialog()
        .message(message)
        .title("Balce Inventory")
        .kind(MessageDialogKind::Error)
        .show(|_| {});
}

fn start_backend(app: &tauri::App) -> Result<(), String> {
    let mut sidecar_command = app
        .shell()
        .sidecar("backend")
        .map_err(|sidecar_error| format!("backend.exe was not found: {sidecar_error}"))?
        .env("BALCE_EXIT_WITH_PARENT", "1");
    if let Ok(resource_directory) = app.path().resource_dir() {
        let static_directory = resource_directory.join("frontend");
        if static_directory.join("index.html").exists() {
            sidecar_command = sidecar_command.env("BALCE_STATIC_DIR", static_directory);
        }
    }

    let (mut receiver, child) = sidecar_command
        .spawn()
        .map_err(|spawn_error| format!("backend.exe could not start: {spawn_error}"))?;

    app.manage(SidecarHandle(Mutex::new(Some(child))));

    let app_handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let mut last_error_line = String::new();
        while let Some(event) = receiver.recv().await {
            match event {
                CommandEvent::Stdout(line) => {
                    let output_line = String::from_utf8_lossy(&line).trim().to_string();
                    log::info!("[backend] {output_line}");
                    if output_line.contains("level=ERROR") {
                        last_error_line = output_line;
                    }
                }
                CommandEvent::Stderr(line) => {
                    last_error_line = String::from_utf8_lossy(&line).trim().to_string();
                    log::error!("[backend] {last_error_line}");
                }
                CommandEvent::Error(err) => {
                    log::error!("[backend] sidecar error: {err}");
                }
                CommandEvent::Terminated(payload) => {
                    log::error!(
                        "[backend] sidecar exited unexpectedly, code: {:?}",
                        payload.code
                    );
                    let stopped_on_purpose = app_handle
                        .state::<SidecarHandle>()
                        .0
                        .lock()
                        .unwrap()
                        .is_none();
                    if !stopped_on_purpose {
                        let stop_description = match payload.code {
                            Some(exit_code) => format!("It stopped with code {exit_code}."),
                            None => "It stopped.".to_string(),
                        };
                        let problem = format!("{stop_description} {last_error_line}");
                        show_backend_problem(&app_handle, problem.trim(), STOPPED_ADVICE);
                    }
                }
                _ => {}
            }
        }
    });

    Ok(())
}

fn remove_old_session_vault(app: &tauri::App) {
    let Ok(app_data_directory) = app.path().app_data_dir() else {
        return;
    };
    let old_vault_path = app_data_directory.join("vault.hold");
    if !old_vault_path.exists() {
        return;
    }
    if let Err(remove_error) = std::fs::remove_file(&old_vault_path) {
        log::warn!(
            "[app] could not remove the old sign-in vault {}: {remove_error}",
            old_vault_path.display()
        );
    }
}

fn log_panics_before_closing() {
    let default_panic_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        log::error!("[app] crashed: {panic_info}");
        default_panic_hook(panic_info);
    }));
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log_panics_before_closing();
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        // Enabled unconditionally (not just debug) so sidecar failures are visible.
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            remove_old_session_vault(app);
            if let Err(start_error) = start_backend(app) {
                log::error!("[backend] {start_error}");
                app.manage(SidecarHandle(Mutex::new(None)));
                show_backend_problem(app.handle(), &start_error, BLOCKED_ADVICE);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![stop_backend])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app_handle.try_state::<SidecarHandle>() {
                    kill_sidecar(&state);
                }
            }
        });
}
