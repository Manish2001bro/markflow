//! Thin glue between the UI and `core_logic`. Add one `#[tauri::command]` per feature and
//! register it in `lib.rs` (`generate_handler!`). Keep logic in `crates/core`, not here.
use core_logic::{features, ai};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("ai-settings.json"))
}

fn load_settings(app: &AppHandle) -> ai::AiSettings {
    settings_path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn run_demo(input: String) -> String {
    features::demo(&input)
}

#[tauri::command]
pub fn pdf_to_markdown(input: Vec<u8>) -> Result<String, String> {
    features::pdf_to_markdown(&input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn image_to_markdown(input: Vec<u8>) -> Result<String, String> {
    features::image_to_markdown(&input).map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct AiStatus {
    configured: bool,
    preset: String,
    model: String,
    base_url: String,
    presets: Vec<ai::Preset>,
}

/// Never returns the key itself to the UI.
#[tauri::command]
pub fn ai_status(app: AppHandle) -> AiStatus {
    let s = load_settings(&app);
    AiStatus { configured: s.configured(), preset: s.preset.clone(), model: s.model.clone(), base_url: s.base_url.clone(), presets: ai::presets() }
}

/// Never returns the key itself to the UI.
#[tauri::command]
pub fn ai_save(app: AppHandle, preset: String, api_key: String, model: String, base_url: String) -> Result<(), String> {
    let mut s = load_settings(&app);
    s.preset = preset;
    s.model = model;
    s.base_url = base_url;
    if !api_key.trim().is_empty() {
        s.api_key = api_key.trim().to_string(); // empty = keep the stored key
    }
    let path = settings_path(&app)?;
    std::fs::write(&path, serde_json::to_string(&s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

#[tauri::command]
pub fn ai_clear(app: AppHandle) -> Result<(), String> {
    let _ = std::fs::remove_file(settings_path(&app)?);
    Ok(())
}

#[tauri::command]
pub async fn ai_models(app: AppHandle, preset: String, api_key: String, base_url: String) -> Result<Vec<String>, String> {
    let mut s = load_settings(&app);
    s.preset = preset;
    s.base_url = base_url;
    if !api_key.trim().is_empty() {
        s.api_key = api_key.trim().to_string();
    }
    tauri::async_runtime::spawn_blocking(move || ai::list_models(&s)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn ai_test(app: AppHandle) -> Result<String, String> {
    let s = load_settings(&app);
    tauri::async_runtime::spawn_blocking(move || ai::complete(&s, "Reply with the single word: ready", "ping"))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn ai_complete(app: AppHandle, system: String, prompt: String) -> Result<String, String> {
    let s = load_settings(&app);
    tauri::async_runtime::spawn_blocking(move || ai::complete(&s, &system, &prompt)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn batch_convert(filenames: Vec<(String, Vec<u8>)>) -> Result<Vec<core_logic::BatchResult>, String> {
    let slice: &[(&str, &[u8])] = &filenames.iter().map(|(s, b)| (s.as_str(), b.as_slice())).collect::<Vec<_>>();
    features::batch_convert(slice).map_err(|e| e.to_string())
}