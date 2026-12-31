//! Desktop shell of Tasqlet: tray, popover window, single instance and the bridge to the core.
//! Domain logic belongs in `tasqlet-core`.
//!
//! Start-up: a second start hands its request to the running instance and exits (`tasqlet` shows
//! the popover, `tasqlet --toggle` shows or hides it, `tasqlet add …` and the other commands of the
//! command line run there). `tasqlet mcp` serves the AI tools on stdio and hands each call to
//! the running app the same way. The first start loads the items, puts the icon into the tray and
//! prepares the popover hidden; a command without a running app works on the files and exits.

mod act;
mod ai;
mod autostart;
mod capture;
mod cleanup;
mod cli;
mod data;
mod diagnostics;
mod hotkey;
mod i18n;
mod instance;
mod marq;
mod moved;
mod open;
pub use bespex_desktop::platform;
mod popover;
mod prefs;
mod search;
mod settings_window;
mod spex;
mod sync_run;
mod sync_setup;
mod tray;
mod updates;

use std::sync::Mutex;

use bespex_spexlet::Failure;
use instance::{Claim, Request};
use serde_json::Value;
use tasqlet_core::cli::Parsed;
use tauri::{AppHandle, Manager, RunEvent};

/// The argument a desktop binds to a key: show or hide the popover (D10).
pub const TOGGLE: &str = "--toggle";

/// Data format version, handed to the frontend so both sides agree on it.
#[tauri::command]
fn schema_version() -> u32 {
    tasqlet_core::SCHEMA_VERSION
}

/// The open items and the global state, plus what the interface must point out (load error, no
/// tray); `include`: a done item the interface shows anyway (the elaboration of a search hit).
#[tauri::command]
fn snapshot(app: AppHandle, include: Option<String>) -> Value {
    let include = include.and_then(|id| id.parse().ok());
    let mut snapshot = app.state::<data::Data>().snapshot(include);
    snapshot["tray_missing"] = tray::missing(&app).into();
    snapshot
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let request = match tasqlet_core::cli::parse_args(&args) {
        Ok(Parsed::App { toggle: true }) => Request::Toggle,
        Ok(Parsed::App { toggle: false }) => Request::Show,
        Ok(Parsed::Run(command)) => Request::Run { command },
        Ok(Parsed::Help) => {
            print!("{}", tasqlet_core::cli::USAGE);
            return;
        }
        Ok(Parsed::Version) => {
            println!("tasqlet {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Ok(Parsed::Mcp { spex }) => {
            let data_dir = data::data_dir();
            let places = instance::Places::new(&data_dir, data::own_data_dir());
            if let Err(e) = ai::serve(places, data_dir, spex) {
                eprintln!("tasqlet: {e}");
                std::process::exit(1);
            }
            return;
        }
        Err(e) => {
            eprintln!("tasqlet: {e}\n\n{}", tasqlet_core::cli::USAGE);
            std::process::exit(2);
        }
    };
    let data_dir = data::data_dir();
    let places = instance::Places::new(&data_dir, data::own_data_dir());
    let claimed = places.claim();
    if let Request::Run { command } = &request {
        let text = |out: Value| out.as_str().unwrap_or_default().to_string();
        // The command line: in the running app, else on the files while holding the lock.
        let answer = match &claimed {
            Ok(Claim::Running) => places.ask(&request).map(text),
            Ok(Claim::OldRunning) => places.ask_old(&request).map(text),
            _ => cli::run_direct(&data_dir, command),
        };
        match answer {
            Ok(out) => print!("{out}"),
            Err(e) => {
                eprintln!("tasqlet: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let instance = match claimed {
        Ok(Claim::First(instance)) => Some(instance),
        Ok(running) => {
            let answer = match running {
                Claim::OldRunning => places.ask_old(&request),
                _ => places.ask(&request),
            };
            if let Err(e) = answer {
                eprintln!("tasqlet: {e}");
                std::process::exit(1);
            }
            return;
        }
        Err(e) => {
            // Without the lock two instances could write the same files; still better than none.
            eprintln!("tasqlet: cannot check for a running instance: {e}");
            None
        }
    };
    let data = match data::Data::open(data_dir) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("tasqlet: cannot use the data folder: {e}");
            std::process::exit(1);
        }
    };
    let settings = data.settings();
    match settings.language {
        tasqlet_core::settings::Language::De => i18n::force(i18n::Lang::De),
        tasqlet_core::settings::Language::En => i18n::force(i18n::Lang::En),
        tasqlet_core::settings::Language::Auto => {}
    }
    let show_at_start = request == Request::Toggle;
    let toggle_key = hotkey::configured(settings.toggle_key.as_deref()).to_string();

    moved::take_over();
    let app = tauri::Builder::default()
        .plugin(hotkey::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(data)
        .manage(marq::Marq::default())
        .invoke_handler(tauri::generate_handler![
            schema_version,
            snapshot,
            popover::hide_popover,
            popover::set_wide,
            popover::set_pinned,
            data::restore_backup,
            capture::parse_quick,
            capture::capture,
            capture::undo,
            act::act,
            open::open_resource,
            open::open_all,
            search::search,
            cleanup::old_done,
            cleanup::clear_done,
            cleanup::undo_clear_done,
            prefs::get_settings,
            prefs::set_settings,
            prefs::set_appearance,
            settings_window::open_settings,
            settings_window::window_ready,
            prefs::set_autostart,
            prefs::set_window_form,
            prefs::forget_jira,
            hotkey::set_toggle_key,
            hotkey::suspend_toggle_key,
            sync_setup::sync_providers,
            sync_setup::sync_resolve,
            sync_setup::sync_open_link,
            sync_setup::sync_test,
            sync_setup::sync_suggest_passphrase,
            sync_setup::sync_save,
            sync_setup::sync_status,
            sync_setup::sync_remove,
            sync_setup::sync_pair,
            sync_run::sync_activity,
            sync_run::sync_now,
            marq::marq_available,
            marq::marq_toggle,
            marq::marq_update,
            marq::marq_close,
            spex::spex_ready,
            spex::spex_about,
            diagnostics::diagnostics_info,
            diagnostics::diagnostics_report,
            diagnostics::open_data_dir,
            diagnostics::open_issue_tracker
        ])
        .setup(move |app| {
            let override_dir = data::own_data_dir().then(data::data_dir);
            diagnostics::init(override_dir.as_deref());
            let handle = app.handle().clone();
            popover::setup(&handle);
            popover::set_center(
                &handle,
                settings.popover_position == tasqlet_core::settings::PopoverPosition::Center,
            );
            popover::set_form(&handle, settings.window_form, settings.sidebar_side);
            tray::start(&handle);
            hotkey::start(&handle, &toggle_key);
            data::watch(&handle);
            sync_run::start(&handle);
            if let Some(instance) = &instance {
                let handle = handle.clone();
                instance.listen(move |request, _| {
                    let app = handle.clone();
                    // Showing a window waits for the main thread: not on the socket's thread.
                    match request {
                        Request::Run { command } => cli::run_in_app(&app, &command)
                            .map(Value::from)
                            .map_err(|e| Failure::new("refused", e)),
                        Request::Tools => Ok(bespex_spexlet::tools::list(&ai::TOOLS)),
                        Request::Call { name, arguments } => ai::answer(&app, &name, arguments),
                        Request::Show => {
                            let _ = handle.run_on_main_thread(move || popover::show(&app, None));
                            Ok(Value::Null)
                        }
                        Request::Toggle => {
                            let _ = handle.run_on_main_thread(move || popover::toggle_by_key(&app));
                            Ok(Value::Null)
                        }
                    }
                })?;
            }
            if show_at_start {
                popover::show(&handle, None);
            }
            // Keep the lock and the socket for the life of the app.
            app.manage(InstanceGuard(Mutex::new(instance)));
            updates::check_in_background(&handle, i18n::lang() == i18n::Lang::De);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Tasqlet");

    app.run(|app, event| match event {
        // The popover only hides; the app lives on in the tray until "Quit".
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            app.state::<marq::Marq>().close();
            app.state::<data::Data>().flush();
        }
        _ => {}
    });
}

/// Holds the single-instance lock until the app ends.
struct InstanceGuard(Mutex<Option<instance::Instance>>);

impl InstanceGuard {
    /// Gives the lock and the socket back, for the restart after an update.
    fn release(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}
