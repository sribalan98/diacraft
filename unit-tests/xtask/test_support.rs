//! A tree of files of its own for one test, removed when the test ends.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::layout::repo::Repo;

/// The trees made so far in this process, to keep their folders apart.
static MADE: AtomicUsize = AtomicUsize::new(0);

/// The files of one test under a folder of its own.
pub(crate) struct Tree {
    root: PathBuf,
    paths: Vec<String>,
}

impl Tree {
    /// Writes `files` (path, text) under a new folder named for `name`.
    pub(crate) fn new(name: &str, files: &[(&str, &str)]) -> Tree {
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("xtask-layout-{name}-{}-{number}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        Tree { root, paths: files.iter().map(|(path, _)| (*path).to_owned()).collect() }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn repo(&self) -> Repo {
        Repo::read(&self.root, &self.paths).unwrap()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
