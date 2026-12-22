//! Files on disk and in memory: bounded reads, the folders automation may use, the browser's in-memory files, the memory a read must leave room for, and crash recovery.

pub mod file;
pub mod file_access;
pub mod memfs;
pub mod memory;
#[cfg(not(target_arch = "wasm32"))]
pub mod recovery;
