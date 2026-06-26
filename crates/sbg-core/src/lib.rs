//! Core logic for `spotlightd-be-gone`.
//!
//! This crate is deliberately I/O-light and fully unit-testable: it holds the
//! glob rule engine, the directory classifier, the `fs_usage` output parser,
//! and the on-disk ledger model. All filesystem side effects (creating marker
//! files, walking trees, sampling Spotlight) live in the binary crate.

pub mod classify;
pub mod fsusage;
pub mod ledger;
pub mod rules;

pub use classify::{Classification, Verdict, classify};
pub use fsusage::{actionable_ancestor, extract_path, tally_hot_dirs};
pub use ledger::{Ledger, LedgerEntry};
pub use rules::Rules;

/// The marker filename macOS Spotlight honours to skip indexing a directory tree.
pub const MARKER_NAME: &str = ".metadata_never_index";
