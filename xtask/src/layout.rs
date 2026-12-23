//! `cargo xtask layout`: where each source, test and proof file sits and what it holds, the order of its items, and the fixer that
//! gives a file that order.

pub mod fix;
pub mod items;
pub mod order;
pub mod report;

pub(crate) mod checks;
pub(crate) mod declarations;
pub(crate) mod gate;
pub(crate) mod integration;
pub(crate) mod marks;
pub(crate) mod mirror;
pub(crate) mod nextest;
pub(crate) mod objects;
pub(crate) mod ratchet;
pub(crate) mod reach;
pub(crate) mod repo;
pub(crate) mod seeds;
pub(crate) mod testcode;

use std::path::Path;

const USAGE: &str = "usage: cargo xtask layout [--root DIR] [--deny | --shrink] | --order | --fix-order FILE...";

/// `cargo xtask layout <args>` in the repository at `root`.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    match args {
        ["--order"] => report::run(root),
        ["--fix-order", files @ ..] if !files.is_empty() => fix::run(root, files),
        _ => checks::run(root, args, USAGE),
    }
}
