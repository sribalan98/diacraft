//! What the stencil index says of each stencil: its title, its folders and how many masters it lists and hides.

use std::path::Path;

use super::{MAX_INDEX_FILES, index_names, index_text};

/// The file of the index that orders the stencils; it describes none.
const ORDER_FILE: &str = "_catalogue.tsv";

/// One stencil of the index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Listed {
    pub id: String,
    pub title: String,
    /// The id of the More Shapes folder it stands in.
    pub folder: String,
    /// The ids of the other folders it is listed in.
    pub also: Vec<String>,
    /// How many masters a person sees in it.
    pub shown: u32,
    /// How many of its masters do not show.
    pub hidden: u32,
}

/// The stencils of the index in `dir`, in the order of their files' names. A file with no `stencil` or `bundled` line, a line that lacks its title, folder or count and a folder
/// that cannot be read are refused in words.
pub(super) fn read(dir: &Path) -> Result<Vec<Listed>, String> {
    if !dir.is_dir() {
        return Err(format!("there is no stencil index: {} is not a folder", dir.display()));
    }
    let names = index_names(dir)?;
    if names.len() > MAX_INDEX_FILES {
        return Err(format!("{}: more than {MAX_INDEX_FILES} files of the index", dir.display()));
    }
    names.iter().filter(|name| name.as_str() != ORDER_FILE).map(|name| stencil(dir, name)).collect()
}

/// The stencil that the file `name` of the folder `dir` describes.
fn stencil(dir: &Path, name: &str) -> Result<Listed, String> {
    let text = index_text(&dir.join(name))?;
    let mut found: Option<Listed> = None;
    let mut hidden = 0_u32;
    for line in text.lines() {
        let mut fields = line.split('\t');
        match fields.next() {
            Some("stencil" | "bundled") if found.is_none() => {
                found = Some(header(fields).ok_or_else(|| format!("{name}: a `stencil` line with no id, title, folder or count of masters"))?);
            }
            Some("stencil" | "bundled") => return Err(format!("{name}: a second `stencil` line")),
            // `hidden` is a flag after the id or the number and the name of the line.
            Some("master" | "entry") => hidden = hidden.saturating_add(u32::from(fields.skip(2).any(|field| field == "hidden"))),
            _ => {}
        }
    }
    let mut stencil = found.ok_or_else(|| format!("{name}: no `stencil` line"))?;
    stencil.hidden = hidden;
    Ok(stencil)
}

/// The stencil a `stencil` or `bundled` line says, from the fields after its first one.
fn header<'a>(mut fields: impl Iterator<Item = &'a str>) -> Option<Listed> {
    let mut stencil = Listed { id: fields.next().filter(|id| !id.is_empty())?.to_owned(), ..Listed::default() };
    let mut shown = None;
    for field in fields {
        match field.split_once('=') {
            Some(("title", title)) => stencil.title = title.to_owned(),
            Some(("folder", folder)) => stencil.folder = folder.to_owned(),
            Some(("also", folder)) => stencil.also.push(folder.to_owned()),
            Some(("shown", count)) => shown = Some(count.parse().ok()?),
            _ => {}
        }
    }
    stencil.shown = shown?;
    (!stencil.title.is_empty() && !stencil.folder.is_empty()).then_some(stencil)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/listing/tests.rs"]
mod tests;
