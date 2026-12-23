//! Settings, prices and the game log.
use crate::character;
use market::{item, log, prices, trade};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Settings {
    /// Empty: the current challenge league.
    pub league: String,
    /// Empty: find it in the usual places.
    pub log_path: String,
    /// Empty: any character of the saved class.
    pub character_name: String,
    /// Sent to poe.ninja with price requests, as they ask. Optional.
    pub contact: String,
    /// Empty: find Claude Code in the usual places.
    pub claude_path: String,
    /// Empty means Sonnet; "default" leaves it to Claude Code.
    pub model: String,
    /// Empty means Claude; "gemini" uses the key below.
    pub provider: String,
    pub gemini_key: String,
    pub gemini_model: String,
}

pub struct Extras {
    pub market: Arc<Mutex<prices::Market>>,
    log: Mutex<Reader>,
}

#[derive(Default)]
struct Reader {
    key: String,
    state: log::State,
    tail: Option<log::Tail>,
}

fn file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(name))
}

pub fn settings(app: &AppHandle) -> Settings {
    file(app, "settings.json")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn start(app: &AppHandle) {
    let market = prices::Market::new(file(app, "prices.json").unwrap_or_default());
    app.manage(Extras { market: Arc::new(Mutex::new(market)), log: Mutex::default() });
}

/// Reads what is new in the game log. Only called after the player did something:
/// GGG allows one read per key press, so nothing follows the log on its own.
#[tauri::command]
pub fn read_log(app: AppHandle) -> log::State {
    let extras = app.state::<Extras>();
    let Ok(mut reader) = extras.log.lock() else { return log::State::default() };
    let s = settings(&app);
    let (class, level) = character::identity(&app).unwrap_or_default();
    let path = match s.log_path.trim().trim_matches('"') {
        "" => log::find(),
        p => Some(PathBuf::from(p)),
    };
    // Start over when the character or the log file changes.
    let now = format!("{class}|{}|{path:?}", s.character_name);
    if now != reader.key {
        *reader = Reader { key: now, state: log::State::default(), tail: path.map(log::Tail::new) };
    }
    let who = log::Who { name: s.character_name.trim().to_string(), class, level };
    let Reader { tail, state, .. } = &mut *reader;
    if let Some(tail) = tail.as_mut() {
        state.found = tail.path.is_file();
        for event in tail.read().iter().filter_map(|l| log::parse(l)) {
            state.apply(event, &who);
        }
    }
    state.clone()
}

/// Shows the official trade site with the search filled in, in its own window
/// or the player's browser. The app never reads or controls that page.
#[tauri::command]
pub async fn open_trade(app: AppHandle, item: Option<String>, base: Option<String>, level: Option<u32>, ask: Option<String>, browser: bool) -> Result<(), String> {
    let chosen = settings(&app).league;
    let market = app.state::<Extras>().market.clone();
    let league = tauri::async_runtime::spawn_blocking(move || match chosen.is_empty() {
        true => market.lock().ok().and_then(|mut m| m.leagues().ok()).and_then(|l| l.first().cloned()),
        false => Some(chosen),
    })
    .await
    .map_err(|e| e.to_string())?;
    let query = item.as_deref().and_then(|text| {
        let mut info = item::read(text)?;
        if let Some(found) = base.filter(|b| !b.is_empty()) {
            info.base = found;
        }
        Some(trade::query(&info, text))
    });
    let address = trade::link(&league.unwrap_or_default(), query.as_ref());
    if browser {
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &address])
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    let url: tauri::Url = address.parse().map_err(|_| "Bad address.".to_string())?;
    // A fresh window each time, so the comparison is with this item.
    for (label, window) in app.webview_windows() {
        if label.starts_with("trade") {
            let _ = window.destroy();
        }
    }
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let label = format!("trade-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let mine = serde_json::json!({ "text": item.unwrap_or_default(), "level": level, "ask": ask });
    let script = format!("const POG = {mine};\n{}", include_str!("trade_view.js"));
    // Not listed in capabilities, so this page has no access to the app.
    tauri::WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::External(url))
        .initialization_script(&format!("{{\n{script}\n}}"))
        .title("Path of Guide - Trade site")
        .inner_size(820.0, 820.0)
        .always_on_top(true)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn inspect_item(item: String) -> Option<item::Info> {
    item::read(&item)
}

#[tauri::command]
pub async fn price_item(app: AppHandle, item: String) -> Result<Option<prices::Price>, String> {
    let info = item::read(&item).ok_or("This is not an item.")?;
    let s = settings(&app);
    let market = app.state::<Extras>().market.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut m = market.lock().map_err(|_| "The price list is busy.".to_string())?;
        m.league = s.league;
        if !s.contact.trim().is_empty() {
            m.agent = format!("PathOfGuide/0.4 (personal overlay app; {})", s.contact.trim());
        }
        m.price(&info)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct SettingsView {
    settings: Settings,
    leagues: Vec<String>,
    found_log: Option<String>,
}

#[tauri::command]
pub fn get_settings_only(app: AppHandle) -> Settings {
    settings(&app)
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<SettingsView, String> {
    let market = app.state::<Extras>().market.clone();
    let leagues = tauri::async_runtime::spawn_blocking(move || market.lock().ok().and_then(|mut m| m.leagues().ok()))
        .await
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let found_log = log::find().map(|p| p.display().to_string());
    Ok(SettingsView { settings: settings(&app), leagues, found_log })
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let path = file(&app, "settings.json").ok_or("No app data folder.")?;
    let text = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}
