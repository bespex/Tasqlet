//! Rotating file logging, panic recording and anonymised diagnostics via `bespex-desktop`.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use bespex_desktop::diagnostics::{PackageKind, ReportInput, format_report};
use bespex_desktop::logging::{self, LogPaths};
use serde::Serialize;

static LOG_PATHS: OnceLock<LogPaths> = OnceLock::new();

/// Initializes the rotating log file and installs the panic recorder.
pub fn init(data_dir_override: Option<&Path>) {
    if let Some(paths) = logging::init("tasqlet", "info", data_dir_override) {
        let _ = LOG_PATHS.set(paths);
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsInfo {
    pub version: String,
    pub package: &'static str,
    pub data_dir: String,
}

#[tauri::command]
pub fn diagnostics_info() -> DiagnosticsInfo {
    let data_dir = crate::data::data_dir().to_string_lossy().into_owned();
    DiagnosticsInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        package: PackageKind::detect().label(),
        data_dir,
    }
}

#[tauri::command]
pub async fn diagnostics_report() -> String {
    let tray_available = crate::platform::tray_host_available().await;
    let paths = LOG_PATHS.get();
    format_report(
        &ReportInput {
            app_name: "Tasqlet".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            data_dir: Some(crate::data::data_dir()),
            log_file: paths.map(|p| p.log_file.clone()),
            crash_file: paths.map(|p| p.crash_file.clone()),
            tray_host: Some(tray_available),
            extras: Vec::new(),
        },
        None,
    )
}

#[tauri::command]
pub fn open_data_dir() -> Result<(), String> {
    let dir = crate::data::data_dir();
    spawn_xdg_open(&dir.to_string_lossy())
}

#[tauri::command]
pub fn open_issue_tracker() -> Result<(), String> {
    spawn_xdg_open("https://github.com/bespex/Tasqlet/issues/new?template=bug_report.yml")
}

fn spawn_xdg_open(target: &str) -> Result<(), String> {
    let mut child = Command::new("xdg-open")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
