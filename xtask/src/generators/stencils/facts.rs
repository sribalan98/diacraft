//! What only the engine knows of the page, as the generator writes it: the folders of More Shapes and the number of templates.

use std::collections::BTreeMap;
use std::path::Path;

use super::index_text;

/// The file of a generator's run that holds them (`apps/diacraft-stencil-gen/src/facts.rs`).
pub(super) const NAME: &str = "page.tsv";

/// A folder of More Shapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Folder {
    pub name: String,
    /// The id of the folder it stands in; `None` for a category.
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Facts {
    /// The folders by id.
    pub folders: BTreeMap<String, Folder>,
    /// The templates File, New lists.
    pub templates: usize,
}

/// The facts of the run in `dir`. A line of another kind, a folder named two ways and a run that gives no folder or no number of templates are refused in words.
pub(super) fn read(dir: &Path) -> Result<Facts, String> {
    parse(&index_text(&dir.join(NAME))?).map_err(|why| format!("{}: {why}", dir.join(NAME).display()))
}

fn parse(text: &str) -> Result<Facts, String> {
    let mut facts = Facts::default();
    let mut templates = None;
    for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.starts_with('#')) {
        let bad = || format!("line {}: not `templates`, a count, or `folder`, an id, a name and a parent, divided by tabs", number.saturating_add(1));
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            ["templates", count] => templates = Some(count.parse().map_err(|_| bad())?),
            ["folder", id, name, parent] if !id.is_empty() && !name.is_empty() => {
                let folder = Folder { name: (*name).to_owned(), parent: Some((*parent).to_owned()).filter(|p| !p.is_empty()) };
                if facts.folders.insert((*id).to_owned(), folder.clone()).is_some_and(|held| held != folder) {
                    return Err(format!("the folder `{id}` is named two ways"));
                }
            }
            _ => return Err(bad()),
        }
    }
    facts.templates = templates.ok_or("no number of templates")?;
    if facts.folders.is_empty() {
        return Err("no folder".into());
    }
    Ok(facts)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/facts/tests.rs"]
mod tests;
