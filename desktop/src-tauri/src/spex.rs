//! The way to Spex, the AI of the Spexlets: hands it what the user stands at, and Spex opens its
//! window with that as the starting point. Nothing goes to an AI from here. Without an access set
//! up in Spex, [`spex_ready`] is false and the window shows no glasses.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

/// Spex answers at once; it only shows its window.
const PATIENCE: Duration = Duration::from_secs(5);

/// Tests keep the file and the socket of Spex in a folder of their own.
fn test_dir() -> Option<PathBuf> {
    std::env::var_os("SPEX_CONFIG_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

fn ready_file() -> Option<PathBuf> {
    let dir = test_dir().or_else(|| Some(dirs::config_dir()?.join("bespex")))?;
    Some(dir.join("ai.json"))
}

fn socket() -> Option<PathBuf> {
    match test_dir() {
        Some(dir) => Some(dir.join("spex.sock")),
        None => Some(dirs::runtime_dir()?.join("bespex/spex.sock")),
    }
}

/// Whether the file of Spex says that an AI is set up.
fn says_ready(text: &str) -> bool {
    serde_json::from_str::<Value>(text).is_ok_and(|v| v["schema"] == 1 && v["ready"] == true)
}

/// Connect; if Spex does not run, start it and give it a moment.
fn connect(socket: &Path) -> io::Result<UnixStream> {
    if let Ok(stream) = UnixStream::connect(socket) {
        return Ok(stream);
    }
    let mut child = Command::new("spex")
        .arg("--background")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Waits for it on the side, so it leaves no zombie behind.
    std::thread::spawn(move || child.wait());
    let mut last = io::Error::from(io::ErrorKind::NotFound);
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(150));
        match UnixStream::connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// One line there, one line back.
fn exchange(mut stream: UnixStream, request: &Value) -> io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.write_all(format!("{request}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let reply: Value = serde_json::from_str(&line)?;
    match reply["error"]["message"].as_str() {
        Some(message) => Err(io::Error::other(message.to_string())),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn spex_ready() -> bool {
    ready_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .is_some_and(|text| says_ready(&text))
}

/// Open Spex on a `task` or an `idea`.
#[tauri::command]
pub async fn spex_about(kind: String, id: String, title: String) -> Result<(), String> {
    let request =
        json!({ "cmd": "about", "app": "tasqlet", "kind": kind, "id": id, "title": title });
    let work = move || {
        let socket = socket().ok_or(io::ErrorKind::NotFound)?;
        exchange(connect(&socket)?, &request)
    };
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn only_a_working_access_counts() {
        assert!(says_ready(r#"{"schema":1,"ready":true,"name":"x"}"#));
        assert!(!says_ready(r#"{"schema":1,"ready":false}"#));
        assert!(!says_ready(r#"{"schema":2,"ready":true}"#));
        assert!(!says_ready("nonsense"));
    }

    #[test]
    fn hands_over_one_line_and_hears_what_went_wrong() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spex.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let spex = std::thread::spawn(move || {
            let mut heard = vec![];
            for answer in [
                r#"{"result":null}"#,
                r#"{"error":{"code":"bad_request","message":"no"}}"#,
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap();
                heard.push(line);
                writeln!(stream, "{answer}").unwrap();
            }
            heard
        });
        let request = json!({ "cmd": "about", "title": "Line\nbreak" });
        exchange(connect(&path).unwrap(), &request).unwrap();
        let refused = exchange(connect(&path).unwrap(), &request).unwrap_err();
        assert_eq!(refused.to_string(), "no");
        let heard = spex.join().unwrap();
        assert_eq!(serde_json::from_str::<Value>(&heard[0]).unwrap(), request);
    }
}
