//! Opening resources (docs/KONZEPT.md 5, plan 1.9): `xdg-open` with the link, file or mail, and
//! `used_at` set so the resource ranks first next time. Domain rules stay in the core; this only
//! starts the program.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use tasqlet_core::{Action, Id, ResourceType, resources::ranked};
use tauri::{AppHandle, Manager};

use crate::data::{self, Data};

/// What `xdg-open` gets: `~/` expanded, everything else as written. Refuses text that could pass
/// for an option.
fn target_for_open(target: &str) -> Result<String, String> {
    let target = target.trim();
    if target.is_empty() || target.starts_with('-') {
        return Err("not a resource".into());
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    Ok(match (target.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => home.join(rest).to_string_lossy().into_owned(),
        _ => target.to_string(),
    })
}

/// Which program opens it: a mail by its Message-ID (`mid:`) Maillet, if it is there, because that is
/// where such links come from and another mail program may hold the scheme; else the desktop decides.
fn program_for(target: &str, maillet: bool) -> &'static str {
    let mid = target
        .get(..4)
        .is_some_and(|s| s.eq_ignore_ascii_case("mid:"));
    if mid && maillet {
        "maillet"
    } else {
        "xdg-open"
    }
}

fn has_maillet() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join("maillet").is_file()))
}

/// Start the program detached; a thread reaps it so no zombie stays behind.
fn launch(target: &str) -> Result<(), String> {
    let target = target_for_open(target)?;
    let program = program_for(&target, has_maillet());
    let mut child = Command::new(program)
        .arg(&target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Open a resource's target, unless it is a file that is gone: that is told to the user, not handed
/// to the desktop.
pub fn launch_checked(kind: ResourceType, target: &str) -> Result<(), String> {
    if kind == ResourceType::File {
        let raw =
            tasqlet_core::resources::file_uri_path(target).unwrap_or_else(|| target.to_string());
        let path = target_for_open(&raw)?;
        if !std::path::Path::new(&path).exists() {
            return Err(format!("not found: {raw}"));
        }
    }
    launch(target)
}

pub fn open_one(app: &AppHandle, id: Id, resource: Id) -> Result<(), String> {
    let (kind, target) = {
        let store = app.state::<Data>().store();
        let item = store.get(id).ok_or("unknown item")?;
        let r = item
            .resources
            .iter()
            .find(|r| r.id == resource)
            .ok_or("unknown resource")?;
        (r.kind, r.target.clone())
    };
    launch_checked(kind, &target)?;
    // Opening is no undo step of its own.
    let _ = data::edit(app, Action::MarkUsed { id, resource });
    Ok(())
}

/// Open one resource of an item.
#[tauri::command]
pub fn open_resource(app: AppHandle, id: Id, resource: Id) -> Result<(), String> {
    open_one(&app, id, resource)
}

/// Open all resources of an item, most important first.
#[tauri::command]
pub fn open_all(app: AppHandle, id: Id) -> Result<(), String> {
    let ids: Vec<Id> = {
        let store = app.state::<Data>().store();
        let item = store.get(id).ok_or("unknown item")?;
        ranked(&item.resources)
            .into_iter()
            .map(|r| r.resource.id)
            .collect()
    };
    let mut failed = None;
    for resource in ids {
        if let Err(e) = open_one(&app, id, resource) {
            failed.get_or_insert(e);
        }
    }
    failed.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_opens_in_maillet_if_it_is_there() {
        assert_eq!(program_for("mid:a@example.org", true), "maillet");
        assert_eq!(program_for("mid:a@example.org", false), "xdg-open");
        assert_eq!(program_for("mailto:a@example.org", true), "xdg-open");
        assert_eq!(program_for("/ä", true), "xdg-open");
    }

    #[test]
    fn expands_the_home_folder_and_refuses_options() {
        let home = std::env::var("HOME").unwrap_or_default();
        assert_eq!(
            target_for_open("~/docs/a.md").unwrap(),
            format!("{home}/docs/a.md")
        );
        assert_eq!(
            target_for_open("https://example.com").unwrap(),
            "https://example.com"
        );
        assert!(target_for_open("--help").is_err());
        assert!(target_for_open("  ").is_err());
    }
}
