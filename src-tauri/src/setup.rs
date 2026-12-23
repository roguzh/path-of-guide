//! Installs and signs in Claude Code, only when the player presses the button.
//! Sign-in happens on Anthropic's own page; the app never sees the password.
use crate::extras;
use serde::Serialize;
use std::path::Path;
use std::process::Command;
use tauri::AppHandle;

#[derive(Serialize)]
pub struct Status {
    installed: bool,
    signed_in: bool,
}

fn hidden(mut c: Command) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    c
}

/// Runs a program in its own visible window and waits for it.
fn window(title: &str, program: &Path, args: &[&str]) -> Result<(), String> {
    let mut c = Command::new("cmd");
    c.args(["/c", "start", title, "/wait"]).arg(program).args(args);
    hidden(c).status().map(|_| ()).map_err(|e| e.to_string())
}

fn check(app: &AppHandle) -> Status {
    let program = companion::find(&extras::settings(app).claude_path);
    let signed_in = program.as_ref().is_some_and(|p| {
        let mut c = Command::new(p);
        c.args(["auth", "status"]);
        hidden(c).output().is_ok_and(|o| o.status.success())
    });
    Status { installed: program.is_some(), signed_in }
}

#[tauri::command]
pub async fn claude_status(app: AppHandle) -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(move || check(&app)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn claude_setup(app: AppHandle) -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = || companion::find(&extras::settings(&app).claude_path);
        if path().is_none() {
            // Anthropic's official installer.
            let script = "irm https://claude.ai/install.ps1 | iex; Read-Host 'Press Enter to continue'";
            window("Installing Claude Code", Path::new("powershell"), &["-NoProfile", "-Command", script])?;
        }
        let program = path().ok_or("Claude Code did not install. See code.claude.com/docs/en/setup.")?;
        if !check(&app).signed_in {
            window("Sign in to Claude", &program, &["auth", "login"])?;
        }
        Ok(check(&app))
    })
    .await
    .map_err(|e| e.to_string())?
}
