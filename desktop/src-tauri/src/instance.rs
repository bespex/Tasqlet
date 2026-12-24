//! One running Tasqlet per data folder, reachable over its socket (`bespex-spexlet` of the kit, format
//! in its `docs/interop.md`). A second start hands its request to the first one: `tasqlet --toggle`
//! shows or hides the popover, plain `tasqlet` shows it. This is what a desktop binds to a key where
//! programs cannot hold global shortcuts (Wayland, D10). The command line (plan 2.5) sends its commands
//! the same way and gets the text to print back; Spex asks for the tools ([`crate::ai`]).

use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bespex_spexlet::{Start, instance, place};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tasqlet_core::cli::Command;

const PATIENCE: Duration = Duration::from_secs(5);

/// A request to the running instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "cmd")]
pub enum Request {
    /// Show the popover (plain second start).
    Show,
    /// Show the popover, or hide it if it is open (`--toggle`).
    Toggle,
    /// A command of the command line; the answer is the text to print.
    Run { command: Command },
    /// What Tasqlet offers its siblings.
    Tools,
    /// Call one of these tools.
    Call {
        name: String,
        #[serde(default)]
        arguments: Value,
    },
}

/// Where the Tasqlet of a data folder is reached, and where versions up to 0.9 were.
pub struct Places {
    socket: PathBuf,
    old: PathBuf,
}

/// Locks and socket of the running Tasqlet; dropping it gives them free.
pub struct Instance {
    now: instance::Instance,
    _old: Option<instance::Instance>,
}

/// Outcome of [`Places::claim`].
pub enum Claim {
    /// This is the only instance; keep the value alive as long as the app runs.
    First(Instance),
    /// Another instance runs already: [`Places::ask`] it.
    Running,
    /// One from before an update still runs ([`Places::ask_old`]). Never work next to it: two on the
    /// same data would overwrite each other.
    OldRunning,
}

impl Places {
    /// `own`: the data folder is not the usual one (tests, development).
    pub fn new(data: &Path, own: bool) -> Self {
        let old = match std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
            Some(dir) => PathBuf::from(dir).join("tasqlet"),
            None => {
                let uid = std::fs::metadata("/proc/self").map_or(0, |m| m.uid());
                std::env::temp_dir().join(format!("tasqlet-{uid}"))
            }
        };
        let mut h = DefaultHasher::new();
        data.hash(&mut h);
        Self {
            socket: place::socket("tasqlet", own.then_some(data)),
            old: old.join(format!("{:016x}.sock", h.finish())),
        }
    }

    #[cfg(test)]
    pub fn in_folder(dir: &Path) -> Self {
        Self {
            socket: dir.join("bespex/tasqlet.sock"),
            old: dir.join("tasqlet/0.sock"),
        }
    }

    /// Try to be the running Tasqlet.
    pub fn claim(&self) -> io::Result<Claim> {
        let Start::First(now) = instance::claim(&self.socket)? else {
            return Ok(Claim::Running);
        };
        let old = match instance::claim(&self.old) {
            Ok(Start::First(old)) => Some(old),
            Ok(Start::Running) => return Ok(Claim::OldRunning),
            Err(e) => {
                eprintln!("tasqlet: cannot check for an older running version: {e}");
                None
            }
        };
        Ok(Claim::First(Instance { now, _old: old }))
    }

    /// Whether one answers. A lock without a socket is held by the command line or a starting app.
    pub fn listens(&self) -> bool {
        self.socket.exists()
    }

    /// Ask the running instance; it may still be starting.
    pub fn ask(&self, request: &Request) -> Result<Value, String> {
        instance::ask(&self.socket, request, Duration::from_secs(2), PATIENCE)
            .map_err(|e| format!("the running instance does not answer: {e}"))?
            .map_err(|e| e.to_string())
    }

    /// Ask a version up to 0.9. It knew showing, hiding and the commands in the same words, read until
    /// the end of the request and answered `{"out": …}` or `{"error": …}`.
    pub fn ask_old(&self, request: &impl Serialize) -> Result<Value, String> {
        let talk = || -> io::Result<Value> {
            let mut stream = UnixStream::connect(&self.old)?;
            stream.set_read_timeout(Some(PATIENCE))?;
            stream.write_all(serde_json::to_string(request)?.as_bytes())?;
            stream.shutdown(std::net::Shutdown::Write)?;
            let mut answer = String::new();
            stream.read_to_string(&mut answer)?;
            Ok(serde_json::from_str(&answer)?)
        };
        let mut reply = talk().map_err(|e| format!("the running instance does not answer: {e}"))?;
        match reply["error"].as_str() {
            Some(e) => Err(e.into()),
            None => Ok(reply["out"].take()),
        }
    }
}

impl std::ops::Deref for Instance {
    type Target = instance::Instance;
    fn deref(&self) -> &Self::Target {
        &self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::net::UnixListener;

    #[test]
    fn a_second_start_reaches_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let places = Places::in_folder(dir.path());
        let Claim::First(first) = places.claim().unwrap() else {
            panic!("nobody else runs");
        };
        assert!(!places.listens());
        first
            .listen(|r: Request, _| match r {
                Request::Run { .. } => Err(bespex_spexlet::Failure::new("refused", "no store")),
                other => Ok(serde_json::to_value(other).unwrap()),
            })
            .unwrap();
        assert!(places.listens());
        assert!(matches!(places.claim().unwrap(), Claim::Running));
        assert_eq!(places.ask(&Request::Toggle), Ok(json!({ "cmd": "toggle" })));
        let command = Command::Current { json: false };
        assert_eq!(
            places.ask(&Request::Run { command }),
            Err("no store".into())
        );
        drop(first);
        assert!(matches!(places.claim().unwrap(), Claim::First(_)));
    }

    #[test]
    fn a_running_older_version_keeps_the_data_to_itself() {
        let dir = tempfile::tempdir().unwrap();
        let places = Places::in_folder(dir.path());
        let Start::First(old) = instance::claim(&places.old).unwrap() else {
            panic!("nobody else runs");
        };
        let listener = UnixListener::bind(&places.old).unwrap();
        let heard = std::thread::spawn(move || {
            let mut heard = vec![];
            for answer in [r#"{"out":"Added"}"#, r#"{"error":"no"}"#] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut text = String::new();
                stream.read_to_string(&mut text).unwrap();
                stream.write_all(answer.as_bytes()).unwrap();
                heard.push(text);
            }
            heard
        });
        assert!(matches!(places.claim().unwrap(), Claim::OldRunning));
        let command = Command::Current { json: true };
        assert_eq!(
            places.ask_old(&Request::Run { command }),
            Ok(json!("Added"))
        );
        assert_eq!(places.ask_old(&Request::Toggle), Err("no".into()));
        let heard = heard.join().unwrap();
        assert_eq!(
            heard[0],
            r#"{"cmd":"run","command":{"do":"current","json":true}}"#
        );
        assert_eq!(heard[1], r#"{"cmd":"toggle"}"#);
        drop(old);
        assert!(matches!(places.claim().unwrap(), Claim::First(_)));
    }

    #[test]
    fn requests_are_those_of_the_family() {
        use bespex_spexlet::tools::Request as Family;
        let call = Family::Call {
            name: "read_tasks".into(),
            arguments: json!({ "ids": [] }),
        };
        for request in [Family::Tools, call] {
            let sent = serde_json::to_value(&request).unwrap();
            let ours: Request = serde_json::from_value(sent.clone()).unwrap();
            assert_eq!(serde_json::to_value(ours).unwrap(), sent);
        }
    }
}
