//! The source files the tables are read from.

use std::path::Path;

use super::source_file::SourceFile;
use crate::pages::help::engine_commands::{self, FOLDER};

/// The window's table of commands.
pub(super) const WINDOW_COMMANDS: &str = "crates/ui-egui/src/commands.rs";

/// Every logic file of the engine's commands under `root`, in the order of their paths.
pub(super) fn engine(root: &Path) -> Result<Vec<SourceFile>, String> {
    let mut files = Vec::new();
    for path in engine_commands::files(root)? {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let module = module_of(&rel).ok_or_else(|| format!("commands: {rel} is not under {FOLDER}"))?;
        let text = engine_commands::read(&path)?.replace("\r\n", "\n");
        files.push(SourceFile { rel, module, text });
    }
    Ok(files)
}

/// The window's table.
pub(super) fn window(root: &Path) -> Result<SourceFile, String> {
    let text = engine_commands::read(&root.join(WINDOW_COMMANDS))?.replace("\r\n", "\n");
    Ok(SourceFile { rel: WINDOW_COMMANDS.to_owned(), module: String::new(), text })
}

/// The module of the engine's commands a file is part of: the first folder or file name under [`FOLDER`].
fn module_of(rel: &str) -> Option<String> {
    let inside = rel.strip_prefix(FOLDER)?.strip_prefix('/')?;
    let first = inside.split('/').next()?;
    Some(first.strip_suffix(".rs").unwrap_or(first).to_owned())
}
