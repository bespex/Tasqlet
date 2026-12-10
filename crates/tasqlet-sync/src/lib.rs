//! Serverless sync of Tasqlet, independent of tasks and items.
//!
//! The specification lives in `docs/KONZEPT.md` of the repository `Tasqlet-Android` (sections 2 to 4)
//! and its decisions `A3`, `A6`. Every device only ever writes objects under its own name, so the
//! storage needs no locking: a [`Transport`] only has to list, read, write and delete.
//!
//! So far: the [`Transport`] interface, the desktop [`folder::FolderTransport`] and the
//! [`conformance`] checks every transport must pass; the [`hlc`] clock, the flat [`doc`] model and
//! the [`state`] that turns two versions of the data into [`Change`]s, [`merge`] for the
//! changes of other devices, the encrypted [`vault`] of packets, snapshots and acknowledgements, and
//! the connection test [`probe`], the list of storage [`providers`] and the device [`setup`].

pub mod conformance;
pub mod crypto;
pub mod doc;
pub mod folder;
pub mod hlc;
#[cfg(feature = "http")]
mod http;
pub mod merge;
pub mod pairing;
pub mod probe;
pub mod providers;
#[cfg(feature = "s3")]
pub mod s3;
pub mod setup;
pub mod state;
mod transport;
pub mod vault;

pub use crypto::{KdfParams, VaultKey};
pub use doc::Doc;
pub use hlc::{Clock, Hlc};
pub use merge::{Batch, LastWriterWins, Policy, Resolution, Sibling};
pub use probe::{ProbeCause, ProbeError, ProbeStep, probe};
pub use state::{Change, SyncState};
pub use transport::{Key, Transport, TransportError};
pub use vault::{SyncError, Vault};
