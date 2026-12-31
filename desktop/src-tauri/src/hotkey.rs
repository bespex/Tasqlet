//! The global key that shows or hides the popover, delegated to [`bespex_desktop::hotkey`]. Until
//! the user chooses, it is Ctrl+Alt+Q: Ctrl+Alt and the app's letter in the whole family.

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::data::Data;
use crate::popover;

const DEFAULT: &str = "Ctrl+Alt+KeyQ";

/// Nothing stored yet means the default; a key the user removed stays removed.
pub fn configured(stored: Option<&str>) -> &str {
    stored.unwrap_or(DEFAULT)
}

/// The plugin, with the handler: a press toggles the popover.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    bespex_desktop::hotkey::plugin(popover::toggle_by_key)
}

/// At start: hold the configured key, or note why not.
pub fn start(app: &AppHandle, keys: &str) {
    bespex_desktop::hotkey::start(app, "tasqlet", keys);
}

/// What the settings show: the key and, if it is not held, why.
pub fn status(app: &AppHandle) -> Value {
    let s = bespex_desktop::hotkey::status(app);
    json!({
        "toggle_key": s.keys,
        "toggle_key_problem": s.problem,
    })
}

/// A new key (empty: none). If it cannot be held, the old one stays and nothing is saved.
#[tauri::command]
pub fn set_toggle_key(app: AppHandle, keys: String) -> Result<(), String> {
    bespex_desktop::hotkey::set_key(&app, &keys, |trimmed| {
        let data = app.state::<Data>();
        let mut settings = data.settings();
        settings.toggle_key = Some(trimmed.to_string());
        data.set_settings(settings)
    })
}

/// While the settings record a key, the global one must not fire: the popover would hide.
#[tauri::command]
pub fn suspend_toggle_key(app: AppHandle, suspended: bool) {
    bespex_desktop::hotkey::suspend(&app, suspended);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_holds_until_the_user_chooses() {
        assert_eq!(configured(None), DEFAULT);
        assert_eq!(configured(Some("")), "");
        assert_eq!(configured(Some("Ctrl+Alt+KeyT")), "Ctrl+Alt+KeyT");
        assert!(bespex_desktop::hotkey::parse(DEFAULT).unwrap().is_some());
    }
}
