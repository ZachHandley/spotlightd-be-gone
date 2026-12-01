//! Library surface for spotlightd-be-gone (CLI logic + macOS integration).

pub mod config;
pub mod gitignore;
pub mod install;
pub mod marker;
pub mod orchestration;
pub mod sweep;

pub use orchestration::Stats;
