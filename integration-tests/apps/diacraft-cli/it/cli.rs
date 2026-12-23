//! The integration tests of `cli`.

pub(crate) mod allocator;
#[cfg(target_os = "linux")]
pub(crate) mod file_names;
pub(crate) mod mcp;
pub(crate) mod mcp_roots;
pub(crate) mod odg_note;
