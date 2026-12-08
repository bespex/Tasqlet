//! Transport on a local folder that another program keeps in sync (Syncthing, Nextcloud client, a
//! network share). On Android the folder comes through the Storage Access Framework and the app
//! implements [`Transport`] in Kotlin; this one is for the desktop.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{Key, Transport, TransportError};

/// Unfinished writes start with this; [`Key`] forbids leading dots, so they are never listed.
const TEMP_PREFIX: &str = ".tmp-";

pub struct FolderTransport {
    root: PathBuf,
}

impl FolderTransport {
    /// Use `root`, creating it if needed.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, TransportError> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| io_error(&root, e))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn path(&self, key: &str) -> Result<PathBuf, TransportError> {
        Key::check(key)?;
        Ok(key.split('/').fold(self.root.clone(), |p, s| p.join(s)))
    }

    fn walk(&self, dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), TransportError> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io_error(dir, e)),
        };
        for entry in entries {
            let entry = entry.map_err(|e| io_error(dir, e))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue; // not a key we wrote
            };
            let key = format!("{prefix}{name}");
            let kind = entry.file_type().map_err(|e| io_error(&entry.path(), e))?;
            if kind.is_dir() {
                if Key::check(&key).is_ok() {
                    self.walk(&entry.path(), &format!("{key}/"), out)?;
                }
            } else if kind.is_file() && Key::check(&key).is_ok() {
                out.push(key);
            }
        }
        Ok(())
    }
}

impl Transport for FolderTransport {
    fn list(&self, prefix: &str) -> Result<Vec<String>, TransportError> {
        // Start at the deepest folder the prefix names completely, then filter.
        let dir_part = prefix.rsplit_once('/').map_or("", |(dir, _)| dir);
        let (start, base) = if dir_part.is_empty() {
            (self.root.clone(), String::new())
        } else {
            (self.path(dir_part)?, format!("{dir_part}/"))
        };
        let mut keys = Vec::new();
        self.walk(&start, &base, &mut keys)?;
        keys.retain(|k| k.starts_with(prefix));
        Ok(keys)
    }

    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, TransportError> {
        let path = self.path(key)?;
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    fn put(&self, key: &str, data: &[u8]) -> Result<(), TransportError> {
        let path = self.path(key)?;
        let dir = path.parent().unwrap_or(&self.root);
        fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
        // Write beside the target and rename: readers and sync programs see all or nothing.
        let temp = dir.join(temp_name());
        let written = (|| {
            let mut file = fs::File::create(&temp)?;
            file.write_all(data)?;
            file.sync_all()?;
            fs::rename(&temp, &path)
        })();
        if let Err(e) = written {
            let _ = fs::remove_file(&temp);
            return Err(io_error(&path, e));
        }
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), TransportError> {
        let path = self.path(key)?;
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io_error(&path, e)),
        }
        // Remove folders left empty, up to the root; a folder still in use stays.
        let mut dir = path.parent();
        while let Some(d) = dir {
            if d == self.root || fs::remove_dir(d).is_err() {
                break;
            }
            dir = d.parent();
        }
        Ok(())
    }
}

fn temp_name() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{TEMP_PREFIX}{}-{n}", std::process::id())
}

fn io_error(path: &Path, e: io::Error) -> TransportError {
    let msg = format!("{}: {e}", path.display());
    match e.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
            TransportError::Forbidden(msg)
        }
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
            TransportError::Unavailable(msg)
        }
        io::ErrorKind::TimedOut => TransportError::Unreachable(msg),
        _ => TransportError::Other(msg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> (tempfile::TempDir, FolderTransport) {
        let dir = tempfile::tempdir().unwrap();
        let t = FolderTransport::open(dir.path().join("store")).unwrap();
        (dir, t)
    }

    #[test]
    fn passes_the_conformance_checks() {
        let (_dir, t) = folder();
        crate::conformance::check(&t);
    }

    #[test]
    fn ignores_unfinished_writes_and_foreign_files() {
        let (_dir, t) = folder();
        t.put("ops/a/1", b"x").unwrap();
        fs::write(t.root().join("ops/a/.tmp-9-9"), b"half").unwrap();
        fs::write(t.root().join("ops/a/with space"), b"foreign").unwrap();
        fs::write(t.root().join(".DS_Store"), b"foreign").unwrap();
        assert_eq!(t.list("").unwrap(), ["ops/a/1"]);
    }

    #[test]
    fn delete_removes_empty_folders_but_keeps_the_root() {
        let (_dir, t) = folder();
        t.put("ops/a/1", b"x").unwrap();
        t.put("ops/b/1", b"y").unwrap();
        t.delete("ops/a/1").unwrap();
        assert!(!t.root().join("ops/a").exists());
        assert!(t.root().join("ops/b").exists());
        t.delete("ops/b/1").unwrap();
        assert!(!t.root().join("ops").exists());
        assert!(t.root().exists());
    }

    #[test]
    fn leaves_no_temp_file_behind() {
        let (_dir, t) = folder();
        t.put("meta.enc", b"1").unwrap();
        t.put("meta.enc", b"2").unwrap();
        let names: Vec<_> = fs::read_dir(t.root())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["meta.enc"]);
    }
}
