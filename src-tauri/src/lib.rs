use std::{fs, path::PathBuf};
use tauri::Manager;

// WebView2 reads this environment variable when its environment is created.
// Keep the preference outside the WebView so it can be applied before startup.
fn configure_webview2() {
    #[cfg(target_os = "windows")]
    {
        let settings = std::env::var("APPDATA")
            .ok()
            .map(PathBuf::from)
            .map(|p| p.join("com.infinityx.pomodoro").join("hardware.json"));

        let disabled = settings
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|value| value.get("disabled").and_then(|v| v.as_bool()))
            .unwrap_or(false);

        if disabled {
            let existing = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
            let args = if existing.contains("--disable-gpu") {
                existing
            } else if existing.trim().is_empty() {
                "--disable-gpu".to_string()
            } else {
                format!("{existing} --disable-gpu")
            };
            std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args);
        }
    }
}

#[tauri::command]
fn set_hardware_acceleration_disabled(
    app: tauri::AppHandle,
    disabled: bool,
) -> Result<(), String> {
    let directory = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let path: PathBuf = directory.join("hardware.json");
    let contents = serde_json::json!({ "disabled": disabled }).to_string();
    fs::write(path, contents).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    configure_webview2();
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![set_hardware_acceleration_disabled])
        .run(tauri::generate_context!())
        .expect("error while running Focus");
}
