//! Checks every [`Transport`] must pass, for the folder here and for the S3, WebDAV and Kotlin
//! transports later. Call [`check`] with an empty storage; it panics on the first broken rule and
//! leaves the storage empty when all pass.

use crate::{Transport, TransportError};

pub fn check(t: &dyn Transport) {
    let sorted = |prefix: &str| {
        let mut keys = t.list(prefix).expect("list");
        keys.sort();
        keys
    };
    assert!(sorted("").is_empty(), "storage must start empty");

    // Missing objects.
    assert_eq!(t.get("ops/dev1/1.enc").expect("get missing"), None);
    t.delete("ops/dev1/1.enc")
        .expect("delete of a missing key is no error");

    // Write, list by prefix, read back byte for byte (including all byte values and empty).
    let binary: Vec<u8> = (0..=255).collect();
    t.put("ops/dev1/1.enc", &binary).expect("put");
    t.put("ops/dev1/2.enc", b"").expect("put empty");
    t.put("ops/dev10/1.enc", b"other device").expect("put");
    t.put("meta.enc", b"meta").expect("put");
    assert_eq!(
        sorted(""),
        [
            "meta.enc",
            "ops/dev1/1.enc",
            "ops/dev1/2.enc",
            "ops/dev10/1.enc"
        ]
    );
    assert_eq!(
        sorted("ops/"),
        ["ops/dev1/1.enc", "ops/dev1/2.enc", "ops/dev10/1.enc"]
    );
    assert_eq!(sorted("ops/dev1/"), ["ops/dev1/1.enc", "ops/dev1/2.enc"]);
    assert_eq!(
        sorted("ops/dev1"),
        ["ops/dev1/1.enc", "ops/dev1/2.enc", "ops/dev10/1.enc"],
        "a prefix is text, not a folder"
    );
    assert!(sorted("snapshots/").is_empty());
    assert_eq!(t.get("ops/dev1/1.enc").expect("get"), Some(binary));
    assert_eq!(
        t.get("ops/dev1/2.enc").expect("get empty"),
        Some(Vec::new())
    );

    // Replacing keeps one object with the new content.
    t.put("meta.enc", b"meta 2").expect("replace");
    assert_eq!(t.get("meta.enc").expect("get"), Some(b"meta 2".to_vec()));
    assert_eq!(sorted("meta").len(), 1);

    // Invalid keys are refused before anything is written.
    for key in ["", "../x", "/abs", "ops//1", ".hidden"] {
        assert!(
            matches!(t.put(key, b"x"), Err(TransportError::InvalidKey(_))),
            "put {key:?} must be refused"
        );
    }

    // Delete everything; the storage is empty again.
    for key in sorted("") {
        t.delete(&key).expect("delete");
    }
    assert!(sorted("").is_empty(), "storage must end empty");
}
