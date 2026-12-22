//! What `docs/stencils.md` says that only the engine knows: the folders of More Shapes and the number of templates File, New lists, written beside the stencil files for
//! `cargo xtask stencils`.

use std::path::Path;

use diacraft_engine::stencil::tree;
use diacraft_engine::template;

/// The file of a run that holds them (`xtask/src/generators/stencils/facts.rs` reads it).
pub const NAME: &str = "page.tsv";

/// Writes them into `dir`.
pub fn write(dir: &Path) -> Result<(), String> {
    let path = dir.join(NAME);
    diacraft_engine::prefs::written(craft_atomic::atomic_write(&path, text()?.as_bytes())).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// The number of templates, then a line for each folder of More Shapes.
fn text() -> Result<String, String> {
    let mut text = format!("templates\t{}\n", template::templates().len());
    for folder in tree::all() {
        text.push_str(&line(folder.id, folder.name, folder.parent.map_or("", |parent| parent.id))?);
    }
    Ok(text)
}

/// `folder`, its id, its name and its parent's id, empty for a category, divided by tabs.
fn line(id: &str, name: &str, parent: &str) -> Result<String, String> {
    if [id, name, parent].iter().any(|value| value.contains(['\t', '\n', '\r'])) {
        return Err(format!("the folder {id:?} holds a tab or the end of a line"));
    }
    Ok(format!("folder\t{id}\t{name}\t{parent}\n"))
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-stencil-gen/src/facts/tests.rs"]
mod tests;
