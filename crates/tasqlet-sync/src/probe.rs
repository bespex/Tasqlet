//! Connection test of the setup (Tasqlet-Android `docs/KONZEPT.md` 4.3): before credentials are
//! saved, write a probe object, read it back, find it in the listing and delete it. Works on every
//! [`Transport`] and touches nothing but its own object, so it is safe on a storage that already
//! holds a vault.
//!
//! The apps turn a [`ProbeError`] into their own message (German and English), from the
//! [`TransportError`] kind and the [`ProbeStep`]: a key without the right to delete fails at
//! [`ProbeStep::Delete`] with [`TransportError::Forbidden`], for example.

use std::fmt;

use crate::{Transport, TransportError};

/// Name prefix of probe objects; a random suffix keeps two devices testing at once apart.
pub const PROBE_PREFIX: &str = "probe-";

/// The steps of the test, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStep {
    Write,
    Read,
    List,
    Delete,
}

/// Why a step failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeCause {
    /// The storage reported an error.
    Transport(TransportError),
    /// The storage answered, but wrongly: other bytes read back, the object missing from the
    /// listing, or still there after deleting. A storage (or a proxy before it) that does not keep
    /// what it promises; syncing over it would lose data.
    Inconsistent(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeError {
    pub step: ProbeStep,
    pub cause: ProbeCause,
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let step = match self.step {
            ProbeStep::Write => "write",
            ProbeStep::Read => "read",
            ProbeStep::List => "list",
            ProbeStep::Delete => "delete",
        };
        match &self.cause {
            ProbeCause::Transport(e) => write!(f, "connection test failed to {step}: {e}"),
            ProbeCause::Inconsistent(msg) => write!(f, "connection test failed to {step}: {msg}"),
        }
    }
}

impl std::error::Error for ProbeError {}

/// Run the connection test. On failure after writing, the probe object is deleted if possible.
pub fn probe(t: &dyn Transport) -> Result<(), ProbeError> {
    let fail = |step, cause| ProbeError { step, cause };
    let transport = |step| move |e| fail(step, ProbeCause::Transport(e));
    let inconsistent = |step, msg: &str| fail(step, ProbeCause::Inconsistent(msg.to_owned()));

    let suffix: [u8; 8] = random().map_err(|e| fail(ProbeStep::Write, ProbeCause::Transport(e)))?;
    let key = format!("{PROBE_PREFIX}{}", hex(&suffix));
    let content: [u8; 32] =
        random().map_err(|e| fail(ProbeStep::Write, ProbeCause::Transport(e)))?;

    t.put(&key, &content).map_err(transport(ProbeStep::Write))?;
    let checked = (|| {
        match t.get(&key).map_err(transport(ProbeStep::Read))? {
            Some(read) if read == content => {}
            Some(_) => return Err(inconsistent(ProbeStep::Read, "read back other bytes")),
            None => return Err(inconsistent(ProbeStep::Read, "written object is missing")),
        }
        let listed = t.list(&key).map_err(transport(ProbeStep::List))?;
        if listed != [key.as_str()] {
            return Err(inconsistent(
                ProbeStep::List,
                "written object is not listed",
            ));
        }
        Ok(())
    })();
    if let Err(e) = checked {
        let _ = t.delete(&key);
        return Err(e);
    }

    t.delete(&key).map_err(transport(ProbeStep::Delete))?;
    match t.get(&key).map_err(transport(ProbeStep::Delete))? {
        None => Ok(()),
        Some(_) => Err(inconsistent(
            ProbeStep::Delete,
            "object still there after deleting",
        )),
    }
}

fn random<const N: usize>() -> Result<[u8; N], TransportError> {
    crate::crypto::random().map_err(|e| TransportError::Other(e.to_string()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use super::*;
    use crate::folder::FolderTransport;

    #[test]
    fn passes_on_a_folder_and_leaves_it_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let t = FolderTransport::open(dir.path()).unwrap();
        t.put("meta.json", b"vault").unwrap();
        assert_eq!(probe(&t), Ok(()));
        assert_eq!(t.list("").unwrap(), ["meta.json"]);
    }

    /// A storage in memory with one planted fault.
    #[derive(Default)]
    struct Faulty {
        objects: Mutex<BTreeMap<String, Vec<u8>>>,
        fail: Option<(ProbeStep, TransportError)>,
        flip_bytes: bool,
        hide_from_list: bool,
        keep_on_delete: bool,
    }

    impl Faulty {
        fn failing(step: ProbeStep, e: TransportError) -> Self {
            Self {
                fail: Some((step, e)),
                ..Self::default()
            }
        }

        fn check(&self, step: ProbeStep) -> Result<(), TransportError> {
            match &self.fail {
                Some((s, e)) if *s == step => Err(e.clone()),
                _ => Ok(()),
            }
        }

        fn is_empty(&self) -> bool {
            self.objects.lock().unwrap().is_empty()
        }
    }

    impl Transport for Faulty {
        fn list(&self, prefix: &str) -> Result<Vec<String>, TransportError> {
            self.check(ProbeStep::List)?;
            if self.hide_from_list {
                return Ok(Vec::new());
            }
            let objects = self.objects.lock().unwrap();
            Ok(objects
                .keys()
                .filter(|k| k.starts_with(prefix))
                .cloned()
                .collect())
        }

        fn get(&self, key: &str) -> Result<Option<Vec<u8>>, TransportError> {
            self.check(ProbeStep::Read)?;
            let mut data = self.objects.lock().unwrap().get(key).cloned();
            if let (true, Some(d)) = (self.flip_bytes, &mut data) {
                d[0] ^= 1;
            }
            Ok(data)
        }

        fn put(&self, key: &str, data: &[u8]) -> Result<(), TransportError> {
            self.check(ProbeStep::Write)?;
            self.objects
                .lock()
                .unwrap()
                .insert(key.to_owned(), data.to_vec());
            Ok(())
        }

        fn delete(&self, key: &str) -> Result<(), TransportError> {
            if !self.keep_on_delete {
                self.objects.lock().unwrap().remove(key);
            }
            self.check(ProbeStep::Delete)
        }
    }

    #[test]
    fn reports_the_step_and_kind_of_a_transport_error() {
        for (step, error) in [
            (
                ProbeStep::Write,
                TransportError::Unauthorized("bad key".into()),
            ),
            (ProbeStep::Read, TransportError::Unreachable("dns".into())),
            (ProbeStep::List, TransportError::Forbidden("no list".into())),
            (
                ProbeStep::Delete,
                TransportError::Forbidden("no delete".into()),
            ),
        ] {
            let t = Faulty::failing(step, error.clone());
            assert_eq!(
                probe(&t),
                Err(ProbeError {
                    step,
                    cause: ProbeCause::Transport(error)
                })
            );
            assert!(t.is_empty(), "probe object left behind after {step:?}");
        }
    }

    #[test]
    fn notices_a_storage_that_does_not_keep_its_promises() {
        let cases = [
            (
                Faulty {
                    flip_bytes: true,
                    ..Faulty::default()
                },
                ProbeStep::Read,
            ),
            (
                Faulty {
                    hide_from_list: true,
                    ..Faulty::default()
                },
                ProbeStep::List,
            ),
            (
                Faulty {
                    keep_on_delete: true,
                    ..Faulty::default()
                },
                ProbeStep::Delete,
            ),
        ];
        for (t, step) in cases {
            let e = probe(&t).unwrap_err();
            assert_eq!(e.step, step);
            assert!(matches!(e.cause, ProbeCause::Inconsistent(_)), "{e}");
        }
    }
}
