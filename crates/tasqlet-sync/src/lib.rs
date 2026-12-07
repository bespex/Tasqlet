//! Serverless sync of Tasqlet, independent of tasks and items.
//!
//! The specification lives in `docs/KONZEPT.md` of the repository `Tasqlet-Android` (sections 2 to 4)
//! and its decisions `A3`, `A6`. Every device only ever writes objects under its own name, so the
//! storage needs no locking: a [`Transport`] only has to list, read, write and delete.
//!
//! So far: the [`Transport`] interface, the desktop [`folder::FolderTransport`] and the
//! [`conformance`] checks every transport must pass. Clocks, packets, merge and encryption follow.

pub mod conformance;
pub mod folder;
mod transport;

pub use transport::{Key, Transport, TransportError};
