//! Core logic for `spotlightd-be-gone`.
//!
//! This crate is deliberately I/O-light and fully unit-testable: it holds the
//! glob rule engine, the directory classifier, the on-disk ledger, and the
//! registry of remembered sweep roots. All process-level side effects (walking
//! trees, creating marker files, touching git) live in the binary crate.

pub mod classify;
pub mod ledger;
pub mod roots;
pub mod rules;

pub use classify::{Classification, Verdict, classify};
pub use ledger::{Ledger, LedgerEntry};
pub use roots::RootRegistry;
pub use rules::Rules;

/// The marker filename macOS Spotlight honours to skip indexing a directory tree.
pub const MARKER_NAME: &str = ".metadata_never_index";
