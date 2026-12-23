//! The chat: the player's own Claude Code, or Gemini with their own key.
use crate::extras;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Serialize, Clone)]
struct Part {
    id: u64,
    text: String,
}

#[tauri::command]
pub async fn ask_claude(app: AppHandle, id: u64, session: String, message: String) -> Result<companion::Answer, String> {
    let settings = extras::settings(&app);
    if settings.provider == "gemini" {
        let model = if settings.gemini_model.is_empty() { "gemini-3.8-flash".to_string() } else { settings.gemini_model };
        return tauri::async_runtime::spawn_blocking(move || {
            companion::gemini::ask(companion::gemini::API, &settings.gemini_key, &model, &session, &message)
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    let program = companion::find(&settings.claude_path)
        .ok_or("Claude Code was not found. Open Settings and press Set up Claude, or pick Gemini.")?;
    // An empty folder of our own, so no project files are picked up.
    let folder = app.path().app_data_dir().map_err(|e| e.to_string())?.join("companion");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let running = app.state::<companion::Running>().inner().clone();
    let model = match settings.model.as_str() {
        "" => "sonnet".to_string(),
        "default" => String::new(),
        other => other.to_string(),
    };
    tauri::async_runtime::spawn_blocking(move || {
        companion::ask(&program, &folder, &model, &session, &message, &running, |text| {
            let _ = app.emit("claude-text", Part { id, text: text.to_string() });
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The guide files shipped next to the app.
fn knowledge() -> std::path::PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("knowledge"))).unwrap_or_default()
}

#[tauri::command]
pub fn pick_guides(question: String, item_class: String, sent: Vec<String>) -> companion::guides::Guides {
    companion::guides::pick(&knowledge(), &question, &item_class, &sent)
}

#[tauri::command]
pub fn filter_tiers(name: String) -> Vec<(String, String)> {
    companion::guides::tiers(&knowledge(), &name)
}

#[tauri::command]
pub fn stop_claude(running: State<companion::Running>) {
    running.stop();
}
