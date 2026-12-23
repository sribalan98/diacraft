//! xtask's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "a test may unwrap and panic: a failing assertion is the point of a test")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]
#![expect(clippy::module_inception, reason = "a test module may share its area's name")]

mod ci;
mod code;
mod generators;
mod pages;
mod release;
mod site;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A scratch directory under the system temp dir (`TMPDIR`), removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-xtask-{tag}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Writes `text` to `rel` under the directory, creating folders.
    pub fn write(&self, rel: &str, text: &str) {
        self.write_bytes(rel, text.as_bytes());
    }

    /// Writes `bytes` to `rel` under the directory, creating folders.
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // A scratch directory that cannot be removed is only litter.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The sources of the module at `module` (a path from the root without `.rs`: its file and the folder beside it), joined, test files apart. A file split into parts keeps every part
/// in the reading, and a module that moved away fails.
pub fn module_text(module: &str) -> String {
    let file = format!("{module}.rs");
    let folder = format!("{module}/");
    let root = xtask::root();
    let files: Vec<String> = xtask::repo_files(&root)
        .unwrap()
        .into_iter()
        .filter(|f| *f == file || (f.starts_with(&folder) && f.ends_with(".rs") && !f.ends_with("/tests.rs") && !f.ends_with("_tests.rs")))
        .collect();
    assert!(!files.is_empty(), "no source of the module {module}: did it move?");
    files.iter().map(|f| std::fs::read_to_string(root.join(f)).unwrap()).collect::<Vec<_>>().join("\n")
}

/// Runs `git args` in `dir`, which must succeed.
pub fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git").current_dir(dir).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A fresh git repository in a scratch directory.
pub fn git_repo(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    git(dir.path(), &["init", "-q"]);
    dir
}
