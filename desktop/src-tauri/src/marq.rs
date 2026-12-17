//! "Show in Marq" (D65, docs/INHALT.md 3.3): the description of the open entry, rendered by Marq beside the
//! workspace and redrawn while typing. No file: Marq runs as `marq --stdin --title …` and gets every version of
//! the description over its stdin, each closed with a NUL byte. Closing stdin ends Marq; a window the user
//! closed ends the child, which is no error, only "preview closed" (event `marq-closed`, only then).
//!
//! At most one preview at a time: opening another entry closes the one before. A second click on the button
//! of the open entry closes its preview (the button is a toggle).

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

const PROGRAM: &str = "marq";
/// How long `marq --help` may take before Marq counts as missing.
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Whether a `marq --help` output offers the stdin protocol (Marq 0.18 and later).
pub fn offers_stdin(help: &str) -> bool {
    help.split_whitespace()
        .any(|w| w == "--stdin" || w.starts_with("--stdin,"))
}

/// One document on the wire: the text and a closing NUL. A NUL inside the text would end the document early,
/// so it is left out (Markdown has none).
pub fn frame(text: &str) -> Vec<u8> {
    let mut out: Vec<u8> = text.bytes().filter(|&b| b != 0).collect();
    out.push(0);
    out
}

struct Preview {
    item: String,
    /// Each new text goes here; dropping the sender closes Marq's stdin.
    tx: Sender<String>,
    session: u64,
}

#[derive(Default)]
pub struct Marq {
    available: OnceLock<bool>,
    preview: Mutex<Option<Preview>>,
    sessions: Mutex<u64>,
}

impl Marq {
    /// Close the open preview, if any (the entry closed, another one opened, the app ends).
    pub fn close(&self) {
        self.preview.lock().unwrap().take();
    }
}

/// Run `marq --help` with a time limit. `--help` ends without a window in every Marq; `--stdin` must not be
/// tried, an older Marq would ignore it and open an empty window.
fn probe(program: &str, timeout: Duration) -> bool {
    let Ok(mut child) = Command::new(program)
        .arg("--help")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let mut out = child.stdout.take();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(out) = out.as_mut() {
            let _ = out.read_to_string(&mut text);
        }
        let _ = tx.send(text);
    });
    let help = rx.recv_timeout(timeout).ok();
    if help.is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
    help.is_some_and(|h| offers_stdin(&h))
}

/// Can Marq show a preview? Asked once per start of the app.
#[tauri::command]
pub async fn marq_available(marq: State<'_, Marq>) -> Result<bool, ()> {
    Ok(*marq.available.get_or_init(|| probe(PROGRAM, PROBE_TIMEOUT)))
}

/// Open the preview of `id`, or close it if it is already open (toggle). Resolves to whether it is open now.
#[tauri::command]
pub fn marq_toggle(
    app: AppHandle,
    marq: State<'_, Marq>,
    id: String,
    title: String,
    note: String,
) -> Result<bool, String> {
    let mut slot = marq.preview.lock().unwrap();
    if slot.as_ref().is_some_and(|p| p.item == id) {
        slot.take();
        return Ok(false);
    }
    slot.take(); // another entry's preview goes first
    let child = Command::new(PROGRAM)
        // A title starting with "-" would pass for an option.
        .args(["--stdin", "--title", title.trim_start_matches('-').trim()])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{PROGRAM}: {e}"))?;
    let session = {
        let mut n = marq.sessions.lock().unwrap();
        *n += 1;
        *n
    };
    let tx = run(app, child, id.clone(), session);
    let _ = tx.send(note);
    *slot = Some(Preview {
        item: id,
        tx,
        session,
    });
    Ok(true)
}

/// The description of `id` changed (typing, undo, the assistant): send it, if its preview is open.
#[tauri::command]
pub fn marq_update(marq: State<'_, Marq>, id: String, note: String) {
    if let Some(p) = marq
        .preview
        .lock()
        .unwrap()
        .as_ref()
        .filter(|p| p.item == id)
    {
        let _ = p.tx.send(note);
    }
}

/// Close the preview (the entry or the workspace closed).
#[tauri::command]
pub fn marq_close(marq: State<'_, Marq>) {
    marq.close();
}

/// A writer thread feeds stdin until the sender is dropped or Marq is gone; a waiter thread reaps the child
/// and tells the webview, so the button is offered again. Nothing blocks the UI.
fn run(app: AppHandle, mut child: Child, item: String, session: u64) -> Sender<String> {
    let (tx, rx) = mpsc::channel::<String>();
    let stdin = child.stdin.take();
    std::thread::spawn(move || {
        if let Some(stdin) = stdin {
            feed(stdin, rx);
        }
    });
    std::thread::spawn(move || {
        let _ = child.wait();
        // Still the open preview: Marq ended by itself (the user closed its window). Closed by Tasqlet, the
        // webview knows already, and a late message must not reset a preview opened again meanwhile.
        let marq = app.state::<Marq>();
        let by_user = {
            let mut slot = marq.preview.lock().unwrap();
            let open = slot.as_ref().is_some_and(|p| p.session == session);
            if open {
                slot.take();
            }
            open
        };
        if by_user {
            let _ = app.emit("marq-closed", item);
        }
    });
    tx
}

/// Write every text as one document until the sender is dropped or the reader is gone (EPIPE: the user
/// closed Marq). Dropping `stdin` at the end is the EOF that closes Marq's window.
fn feed(mut stdin: impl Write, rx: Receiver<String>) {
    for text in rx {
        if stdin
            .write_all(&frame(&text))
            .and_then(|()| stdin.flush())
            .is_err()
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_ends_with_one_nul() {
        assert_eq!(frame("# Eins"), b"# Eins\0");
        assert_eq!(frame(""), b"\0");
        assert_eq!(frame("a\0b"), b"ab\0");
        assert_eq!(frame("Größe"), "Größe\0".as_bytes());
    }

    #[test]
    fn stdin_is_known_from_the_help() {
        let new = "Usage: marq [OPTIONS] [FILE]\n  --annotate   allow comments\n  --stdin      read Markdown from stdin, NUL-terminated\n  --title <T>  window title";
        let old =
            "Usage: marq [OPTIONS] [FILE]\n  --annotate   allow comments\n  --register-default";
        assert!(offers_stdin(new));
        assert!(!offers_stdin(old));
        assert!(!offers_stdin("--stdin-like-option"));
        assert!(!offers_stdin(""));
    }

    #[test]
    fn every_text_is_one_document_until_the_sender_goes() {
        let (tx, rx) = mpsc::channel();
        tx.send("# Eins".to_string()).unwrap();
        tx.send(String::new()).unwrap();
        tx.send("# Zwei".to_string()).unwrap();
        drop(tx);
        let mut out = Vec::new();
        feed(&mut out, rx);
        assert_eq!(out, b"# Eins\0\0# Zwei\0");
    }

    /// A stand-in for `marq`: a shell script in a temporary folder.
    fn script(dir: &std::path::Path, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("marq");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn the_probe_asks_the_help_and_gives_up_in_time() {
        let dir = tempfile::tempdir().unwrap();
        let short = Duration::from_millis(500);
        let new = script(dir.path(), "echo '  --stdin   read Markdown from stdin'");
        assert!(probe(&new, short));
        let old = script(dir.path(), "echo '  --annotate   allow comments'");
        assert!(!probe(&old, short));
        let hangs = script(dir.path(), "sleep 5");
        let started = std::time::Instant::now();
        assert!(!probe(&hangs, short));
        assert!(started.elapsed() < Duration::from_secs(3));
        assert!(!probe(&dir.path().join("missing").to_string_lossy(), short));
    }
}
