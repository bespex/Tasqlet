//! Atomic replacement of a file: temporary file, `fsync`, `rename`, then `fsync` of the folder.
//! A crash at any point leaves either the old or the new content under the real name; at worst a
//! stale `.tmp` file stays behind and is overwritten by the next write.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// `<file>.tmp` next to the file.
pub(crate) fn tmp_path(path: &Path) -> PathBuf {
    with_suffix(path, ".tmp")
}

/// `<file>.bak` next to the file: the previous version.
pub fn backup_path(path: &Path) -> PathBuf {
    with_suffix(path, ".bak")
}

/// `<file>.broken`: where a damaged file is moved when its backup is restored.
pub(crate) fn broken_path(path: &Path) -> PathBuf {
    with_suffix(path, ".broken")
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.file_name().unwrap_or_default().to_owned();
    name.push(suffix);
    path.with_file_name(name)
}

/// Replace `path` with `bytes` atomically. With `backup`, the current file is kept as `.bak`
/// first (as a hard link, or a copy where links are not possible).
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], backup: bool) -> io::Result<()> {
    let tmp = tmp_path(path);
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    if backup && path.exists() {
        let bak = backup_path(path);
        match fs::remove_file(&bak) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        if fs::hard_link(path, &bak).is_err() {
            fs::copy(path, &bak)?;
        }
    }
    fs::rename(&tmp, path)?;
    sync_dir(path)
}

/// Folder with one copy of the main data file per day, beside it.
pub const DAILY_DIR: &str = "backups";
/// How many daily copies are kept.
pub const DAILY_KEPT: usize = 14;

/// Keep `path` as it is now as the copy of `day` (`backups/<stem>-<day>.<ext>`), unless that day
/// has one already: the state before the first change of the day. Older copies beyond
/// [`DAILY_KEPT`] go. `.bak` only covers the last write; this covers a mistake noticed later.
pub(crate) fn daily_copy(path: &Path, day: chrono::NaiveDate) -> io::Result<()> {
    let (Some(dir), Some(stem)) = (path.parent(), path.file_stem().and_then(|s| s.to_str())) else {
        return Ok(());
    };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("json");
    let dir = dir.join(DAILY_DIR);
    let prefix = format!("{stem}-");
    let copy = dir.join(format!("{prefix}{}.{ext}", day.format("%Y-%m-%d")));
    if copy.exists() || !path.exists() {
        return Ok(());
    }
    fs::create_dir_all(&dir)?;
    // Under a temporary name first, so a crash never leaves half a copy under the day's name.
    let tmp = tmp_path(&copy);
    fs::copy(path, &tmp)?;
    fs::rename(&tmp, &copy)?;
    let mut copies: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            name.starts_with(&prefix) && name.ends_with(&format!(".{ext}"))
        })
        .collect();
    copies.sort(); // the date in the name sorts by age
    let surplus = copies.len().saturating_sub(DAILY_KEPT);
    for old in &copies[..surplus] {
        fs::remove_file(old)?;
    }
    Ok(())
}

/// Make the rename itself durable.
fn sync_dir(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => File::open(dir)?.sync_all(),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_content_and_keeps_the_previous_as_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("items.json");
        write_atomic(&path, b"one", true).unwrap();
        assert!(!backup_path(&path).exists());
        write_atomic(&path, b"two", true).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(fs::read(backup_path(&path)).unwrap(), b"one");
        write_atomic(&path, b"three", false).unwrap();
        assert_eq!(fs::read(backup_path(&path)).unwrap(), b"one");
        assert!(!tmp_path(&path).exists());
    }

    #[test]
    fn one_copy_per_day_of_the_state_before_the_first_change_and_only_the_newest_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("items.json");
        let day = |n: u32| chrono::NaiveDate::from_ymd_opt(2026, 11, n).unwrap();
        daily_copy(&path, day(1)).unwrap(); // nothing to copy yet
        assert!(!dir.path().join(DAILY_DIR).exists());
        for n in 1..=16 {
            fs::write(&path, format!("day {n}")).unwrap();
            daily_copy(&path, day(n)).unwrap();
            fs::write(&path, "later that day").unwrap();
            daily_copy(&path, day(n)).unwrap();
        }
        let copy = |n: u32| {
            dir.path()
                .join(DAILY_DIR)
                .join(format!("items-2026-11-{n:02}.json"))
        };
        assert_eq!(fs::read(copy(16)).unwrap(), b"day 16");
        assert!(copy(3).exists() && !copy(2).exists());
        assert_eq!(
            fs::read_dir(dir.path().join(DAILY_DIR)).unwrap().count(),
            DAILY_KEPT
        );
    }

    #[test]
    fn a_stale_temporary_file_is_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("items.json");
        fs::write(tmp_path(&path), b"half a fi").unwrap();
        write_atomic(&path, b"whole", true).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"whole");
        assert!(!tmp_path(&path).exists());
    }
}
