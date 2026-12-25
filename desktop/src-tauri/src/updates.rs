//! AppImage updates (startup + daily interval), delegated to [`bespex_desktop::updates`].

use bespex_desktop::updates::{DEFAULT_INTERVAL, UpdateHooks};
use tauri::{AppHandle, Manager};

pub fn check_in_background(app: &AppHandle, german: bool) {
    let hooks = UpdateHooks::default().with_before_restart(|handle| async move {
        // Else the new version would find this one running and leave.
        handle.state::<crate::InstanceGuard>().release();
    });
    bespex_desktop::updates::start_periodic(app, german, DEFAULT_INTERVAL, hooks);
}
