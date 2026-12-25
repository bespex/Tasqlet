//! Autostart at login, delegated to [`bespex_desktop::autostart`].

use bespex_desktop::autostart::AutostartConfig;

const CONFIG: AutostartConfig<'static> = AutostartConfig::new(
    "tasqlet.desktop",
    "Tasqlet",
    "Focus and notes in the tray",
    "tasqlet",
)
.with_override_env(tasqlet_core::jira::CONFIG_DIR_ENV);

/// Whether Tasqlet starts at login.
pub fn enabled() -> bool {
    CONFIG.enabled()
}

/// Switch autostart on or off.
pub fn set(on: bool) -> Result<(), String> {
    CONFIG.set(on).map_err(|e| e.to_string())
}
