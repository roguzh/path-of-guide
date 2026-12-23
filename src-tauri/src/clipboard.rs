//! Watches the clipboard for copied items and build codes. It only reads.
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// Changes on every copy, so copying the same item twice is noticed.
#[cfg(windows)]
fn copy_count() -> Option<u32> {
    #[link(name = "user32")]
    extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }
    Some(unsafe { GetClipboardSequenceNumber() })
}
#[cfg(not(windows))]
fn copy_count() -> Option<u32> {
    None
}

fn is_build_code(t: &str) -> bool {
    t.len() > 500 && t.starts_with("eN") && !t.contains(char::is_whitespace) && engine::decode(t).is_ok()
}

pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        let Ok(mut clipboard) = arboard::Clipboard::new() else { return };
        let mut last_count = copy_count();
        let mut last_text = clipboard.get_text().unwrap_or_default(); // ignore what was there before
        loop {
            std::thread::sleep(Duration::from_millis(400));
            let count = copy_count();
            if count.is_some() && count == last_count {
                continue;
            }
            let Ok(text) = clipboard.get_text() else { continue }; // busy: try again next round
            last_count = count;
            if count.is_none() && text == last_text {
                continue;
            }
            last_text = text.clone();
            let trimmed = text.trim();
            if trimmed.starts_with("Item Class:") {
                let _ = app.emit("copied-item", trimmed);
            } else if is_build_code(trimmed) {
                let _ = app.emit("copied-code", trimmed);
            }
        }
    });
}
