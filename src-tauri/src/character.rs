//! The saved character: the build code plus gear put on since.
use crate::worker::{Job, Worker};
use engine::{Character, Comparison, Swap, Upgrades};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone)]
struct Saved {
    code: String,
    swaps: Vec<Swap>,
    character: Character,
}

fn save_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("character.json"))
}

fn read_saved(app: &AppHandle) -> Option<Saved> {
    serde_json::from_str(&std::fs::read_to_string(save_file(app).ok()?).ok()?).ok()
}

fn write_saved(app: &AppHandle, saved: &Saved) -> Result<(), String> {
    let text = serde_json::to_string(saved).map_err(|e| e.to_string())?;
    std::fs::write(save_file(app)?, text).map_err(|e| e.to_string())
}

/// Sends a job to the worker and waits for the answer off the UI thread.
async fn ask<T: Send + 'static>(
    app: &AppHandle,
    job: impl FnOnce(Sender<Result<T, String>>) -> Job,
) -> Result<T, String> {
    let (tx, rx) = channel();
    app.state::<Worker>().0.send(job(tx)).map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|_| "Path of Building stopped unexpectedly. Try again.".to_string())?
}

/// Class and level, to recognise level-ups in the game log.
pub fn identity(app: &AppHandle) -> Option<(String, u32)> {
    read_saved(app).map(|s| (s.character.class, s.character.level.max(0) as u32))
}

#[tauri::command]
pub fn saved_character(app: AppHandle) -> Option<Character> {
    read_saved(&app).map(|s| s.character)
}

#[tauri::command]
pub async fn load_character(app: AppHandle, code: String) -> Result<Character, String> {
    let c = code.clone();
    let character = ask(&app, move |tx| Job::Read(c, Vec::new(), tx)).await?;
    write_saved(&app, &Saved { code, swaps: Vec::new(), character: character.clone() })?;
    Ok(character)
}

/// Reads the saved build again, for characters saved by an older version.
#[tauri::command]
pub async fn refresh_character(app: AppHandle) -> Result<Character, String> {
    let mut saved = read_saved(&app).ok_or("Load your character first.")?;
    let (code, swaps) = (saved.code.clone(), saved.swaps.clone());
    saved.character = ask(&app, move |tx| Job::Read(code, swaps, tx)).await?;
    write_saved(&app, &saved)?;
    Ok(saved.character)
}

#[tauri::command]
pub async fn check_item(app: AppHandle, item: String) -> Result<Comparison, String> {
    let saved = read_saved(&app).ok_or("Load your character first.")?;
    ask(&app, move |tx| Job::Compare(saved.code, saved.swaps, item, tx)).await
}

#[tauri::command]
pub async fn equip_item(app: AppHandle, slot: String, item: String) -> Result<Character, String> {
    let mut saved = read_saved(&app).ok_or("Load your character first.")?;
    saved.swaps.retain(|(s, _)| *s != slot);
    saved.swaps.push((slot, item));
    let (code, swaps) = (saved.code.clone(), saved.swaps.clone());
    saved.character = ask(&app, move |tx| Job::Read(code, swaps, tx)).await?;
    write_saved(&app, &saved)?;
    Ok(saved.character)
}

#[tauri::command]
pub async fn find_upgrades(app: AppHandle, skills: Vec<String>) -> Result<Upgrades, String> {
    let saved = read_saved(&app).ok_or("Load your character first.")?;
    ask(&app, move |tx| Job::Upgrades(saved.code, saved.swaps, skills, tx)).await
}
