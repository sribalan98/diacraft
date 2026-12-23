//! The `mod name;` items of a file as other checks need them: the files each may load, and whether only a build that does not ship compiles it.

use super::find;

/// A `mod name;` item.
pub struct Declaration {
    /// The files it may load, from the root with `/` separators: the one its `#[path]` names, else `name.rs` and `name/mod.rs`, as rustc looks for
    /// them. Empty when the path is not a relative one inside the repository.
    pub files: Vec<String>,
    /// Whether a `#[path]` names the file.
    pub by_path: bool,
    /// Whether only a test build or a `cargo kani` build compiles it (`cfg(test)`, `cfg(kani)`, or an `all(…)` that holds one).
    pub test_only: bool,
}

/// The `mod name;` items of `source`, the text of the file at `file`; a module with its body in braces is none. `loaded_by_path` says that a
/// `#[path]` names `file`, which then keeps its modules beside it, as a crate root and a `mod.rs` do.
pub fn declarations(file: &str, source: &str, loaded_by_path: bool) -> Vec<Declaration> {
    find::parse(source)
        .modules
        .iter()
        .filter(|module| !module.inline)
        .map(|module| {
            let files = if loaded_by_path { find::targets_from(file, module, true) } else { find::targets(file, module) };
            Declaration { files: files.unwrap_or_default(), by_path: module.path.is_some(), test_only: module.gate.is_some() }
        })
        .collect()
}
