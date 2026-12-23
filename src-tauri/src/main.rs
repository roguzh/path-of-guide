// Path of Guide overlay. It never reads game memory and never sends input to the game.
#![windows_subsystem = "windows"]

mod character;
mod chat;
mod clipboard;
mod extras;
mod setup;
mod worker;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

fn toggle(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
        }
    }
}

fn main() {
    let hotkey = Shortcut::new(Some(Modifiers::ALT), Code::KeyG);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::POSITION)
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, key, event| {
                    if key == &hotkey && event.state() == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            character::saved_character,
            character::load_character,
            character::check_item,
            character::equip_item,
            extras::read_log,
            extras::open_trade,
            extras::inspect_item,
            extras::price_item,
            extras::get_settings,
            extras::get_settings_only,
            extras::save_settings,
            character::refresh_character,
            character::find_upgrades,
            chat::ask_claude,
            chat::pick_guides,
            chat::filter_tiers,
            chat::stop_claude,
            setup::claude_status,
            setup::claude_setup
        ])
        .setup(move |app| {
            app.manage(worker::Worker::start());
            app.manage(companion::Running::default());
            extras::start(app.handle());
            clipboard::watch(app.handle().clone());
            // Another program may already own Alt+G. The tray menu still works then.
            let shortcut_ok = app.global_shortcut().register(hotkey).is_ok();
            let label = if shortcut_ok { "Show or hide (Alt+G)" } else { "Show or hide (Alt+G is taken)" };
            let show = MenuItem::with_id(app, "toggle", label, true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().cloned().expect("icon"))
                .tooltip("Path of Guide")
                .menu(&menu)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "toggle" => toggle(app),
                    "quit" => {
                        let _ = app.save_window_state(StateFlags::POSITION);
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start Path of Guide");
}
