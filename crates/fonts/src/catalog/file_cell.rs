//! A font file on disk that several faces may share: read whole the first time any of them is wanted, and the bytes then held once.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Budgets, FileRead, MAX_FONT_FILE};

/// A font file on disk that several faces may share: read whole the first time any of them is wanted, and the bytes then held once.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct FileCell {
    pub(super) path: PathBuf,
    size: u64,
    state: Mutex<FileState>,
}

#[cfg(not(target_arch = "wasm32"))]
enum FileState {
    Unread,
    Held(Arc<Vec<u8>>),
    Failed,
}

#[cfg(not(target_arch = "wasm32"))]
impl FileCell {
    pub fn new(path: PathBuf, size: u64) -> FileCell {
        FileCell { path, size, state: Mutex::new(FileState::Unread) }
    }

    pub fn bytes(&self, budgets: &Budgets) -> FileRead {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match &*state {
            FileState::Held(b) => return FileRead::Bytes(b.clone()),
            FileState::Failed => return FileRead::Failed,
            FileState::Unread => {}
        }
        if self.size > MAX_FONT_FILE {
            *state = FileState::Failed;
            return FileRead::Failed;
        }
        if !Budgets::take(&budgets.held, budgets.held_cap, self.size) {
            return FileRead::OverBudget;
        }
        match read_font_file(&self.path) {
            Some(b) => {
                // The file may have changed size since it was catalogued: what was read is what is held.
                let read = b.len() as u64;
                if read > self.size {
                    if !Budgets::take(&budgets.held, budgets.held_cap, read - self.size) {
                        Budgets::give_back(&budgets.held, self.size);
                        return FileRead::OverBudget;
                    }
                } else {
                    Budgets::give_back(&budgets.held, self.size - read);
                }
                let b = Arc::new(b);
                *state = FileState::Held(b.clone());
                FileRead::Bytes(b)
            }
            None => {
                Budgets::give_back(&budgets.held, self.size);
                *state = FileState::Failed;
                FileRead::Failed
            }
        }
    }
}

/// A font file read whole, if it is a regular file of a size a font can have.
#[cfg(not(target_arch = "wasm32"))]
fn read_font_file(path: &std::path::Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() < 12 || meta.len() > MAX_FONT_FILE {
        return None;
    }
    std::fs::read(path).ok()
}
