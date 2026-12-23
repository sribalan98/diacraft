//! Helpers the desktop program's tests use: the default control port and the log folder without a program's folder.

use std::ffi::OsString;
use std::path::PathBuf;

/// The port the documentation and the examples use. Sibling craft apps default to 7979.
pub const DEFAULT_CONTROL_PORT: u16 = 7997;

/// [`crate::logging::log_dir_in`] without a program's folder: the tests of the platform's own places call this.
pub fn log_dir_with(os: &str, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    crate::logging::log_dir_in(os, env, None)
}
