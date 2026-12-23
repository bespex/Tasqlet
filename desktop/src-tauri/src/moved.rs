//! The app was `eu.spex.tasqlet` before. What the webview keeps (its local storage: last choices of the
//! views) lies in a folder of that name; it is copied once, the old folder stays as it is.

use std::path::Path;
use std::{fs, io};

const OLD: &str = "eu.spex.tasqlet";
const NEW: &str = "run.bespex.tasqlet";

/// Before the first window: later the webview has made its own folder already.
pub fn take_over() {
    if let Some(Err(e)) = dirs::data_dir().map(|data| copy_once(&data)) {
        eprintln!("tasqlet: the views start afresh: {e}");
    }
}

fn copy_once(data: &Path) -> io::Result<()> {
    let (old, new) = (data.join(OLD), data.join(NEW));
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    // whole or not at all
    let part = data.join(format!("{NEW}.new"));
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    fs::create_dir(&part)?;
    for kept in ["localstorage", "storage"] {
        if old.join(kept).is_dir() {
            copy(&old.join(kept), &part.join(kept))?;
        }
    }
    fs::rename(part, new)
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (kind, to) = (entry.file_type()?, to.join(entry.file_name()));
        if kind.is_dir() {
            copy(&entry.path(), &to)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_views_move_once_and_the_old_ones_stay() {
        let data = std::env::temp_dir().join(format!("tasqlet-moved-{}", std::process::id()));
        let _ = fs::remove_dir_all(&data);
        let (old, new) = (data.join(OLD), data.join(NEW));
        fs::create_dir_all(old.join("storage/a")).unwrap();
        fs::create_dir_all(old.join("WebKitCache")).unwrap();
        fs::write(old.join("storage/a/x"), "1").unwrap();
        copy_once(&data).unwrap();
        assert_eq!(fs::read_to_string(new.join("storage/a/x")).unwrap(), "1");
        assert!(!new.join("WebKitCache").exists());
        // the second start leaves alone what is there
        fs::write(new.join("storage/a/x"), "2").unwrap();
        copy_once(&data).unwrap();
        assert_eq!(fs::read_to_string(new.join("storage/a/x")).unwrap(), "2");
        assert_eq!(fs::read_to_string(old.join("storage/a/x")).unwrap(), "1");
        fs::remove_dir_all(&data).unwrap();
    }
}
