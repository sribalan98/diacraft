//! The generated block of `docs/stencils.md`: the count line and the stencils as More Shapes groups them.

use std::collections::BTreeMap;

use super::facts::{Facts, Folder};
use super::listing::Listed;

/// The most folders from a category down to a stencil's own (the engine's `MAX_FOLDER_DEPTH`).
const MAX_DEPTH: usize = 4;
/// What the list says after a stencil's title besides where else it is listed: the stencil's id and the note, where `{shown}` is the number of its masters.
const NOTES: &[(&str, &str)] = &[("gane-sarson", "basic"), ("embellishments", "DiaCraft's own, {shown} original ornaments")];

/// The numbers the page says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counts {
    /// The stencils that show a master.
    pub stencils: usize,
    /// The masters they show.
    pub masters: u64,
    /// The masters that do not show.
    pub hidden: u64,
    pub templates: usize,
}

/// A folder of the list as it is made.
#[derive(Default)]
struct Node<'a> {
    name: &'a str,
    /// The line of each stencil, by its title in lower case and its id.
    stencils: BTreeMap<(String, &'a str), String>,
    /// The folders inside, by name in lower case and id.
    folders: BTreeMap<(String, &'a str), Node<'a>>,
}

pub(super) fn counts(listed: &[Listed], templates: usize) -> Counts {
    let sum = |of: fn(&Listed) -> u32| listed.iter().map(|s| u64::from(of(s))).fold(0, u64::saturating_add);
    Counts { stencils: listed.iter().filter(|s| s.shown > 0).count(), masters: sum(|s| s.shown), hidden: sum(|s| s.hidden), templates }
}

/// The line that says the counts, as the page and the other files show it.
pub(super) fn count_line(counts: &Counts) -> String {
    format!(
        "{} built-in stencils with {} masters, and the {} templates of File, New. Another {} masters do not show in a stencil, such as parts and forms that come with another \
         master and masters kept so older drawings open.",
        grouped(counts.stencils),
        grouped(counts.masters),
        grouped(counts.templates),
        grouped(counts.hidden)
    )
}

/// What stands between the comments of the page: the count line, then the list.
pub(super) fn block(listed: &[Listed], facts: &Facts) -> Result<String, String> {
    let line = count_line(&counts(listed, facts.templates));
    Ok(format!("\nDiaCraft has {line} The stencils are listed here as More Shapes groups them.\n\n{}\n", list(listed, facts)?))
}

/// The stencils that show a master, under the headings of their folders: the folders and the stencils in each in alphabetical order, the stencils before the folders.
fn list(listed: &[Listed], facts: &Facts) -> Result<String, String> {
    let mut root = Node::default();
    for stencil in listed.iter().filter(|s| s.shown > 0) {
        let refused = |why: String| format!("stencil `{}`: {why}", stencil.id);
        let line = line(stencil, facts).map_err(refused)?;
        let mut node = &mut root;
        for (id, folder) in path(facts, &stencil.folder).map_err(refused)? {
            node = node.folders.entry((folder.name.to_lowercase(), id)).or_insert_with(|| Node { name: &folder.name, ..Node::default() });
        }
        node.stencils.insert((stencil.title.to_lowercase(), &stencil.id), line);
    }
    let mut out = String::new();
    for category in root.folders.values() {
        render(category, 0, &mut out);
    }
    Ok(out.trim_end().to_owned())
}

/// The folders from the category down to `id`, each with its id.
fn path<'a>(facts: &'a Facts, id: &str) -> Result<Vec<(&'a str, &'a Folder)>, String> {
    let mut found = Vec::new();
    let mut next = Some(id);
    while let Some(id) = next {
        if found.len() == MAX_DEPTH {
            return Err(format!("the folder `{id}` stands more than {MAX_DEPTH} folders deep"));
        }
        let (id, folder) = facts.folders.get_key_value(id).ok_or_else(|| format!("no folder `{id}`"))?;
        found.push((id.as_str(), folder));
        next = folder.parent.as_deref();
    }
    found.reverse();
    Ok(found)
}

/// The list's line of `stencil`: its title, its note and where else it is listed.
fn line(stencil: &Listed, facts: &Facts) -> Result<String, String> {
    let mut line = stencil.title.clone();
    if let Some((_, note)) = NOTES.iter().find(|(id, _)| *id == stencil.id) {
        line = format!("{line} ({})", note.replace("{shown}", &stencil.shown.to_string()));
    }
    if stencil.also.is_empty() {
        return Ok(line);
    }
    let mut also = Vec::new();
    for id in &stencil.also {
        let names: Vec<&str> = path(facts, id)?.into_iter().map(|(_, folder)| folder.name.as_str()).collect();
        also.push(names.join(" > "));
    }
    Ok(format!("{line} (also under {})", also.join(", ")))
}

/// Writes `node` with the heading of a folder `depth` folders under a category.
fn render(node: &Node<'_>, depth: usize, out: &mut String) {
    out.push_str(&format!("{} {}\n\n", "#".repeat(depth.saturating_add(2)), node.name));
    for line in node.stencils.values() {
        out.push_str(&format!("- {line}\n"));
    }
    if !node.stencils.is_empty() {
        out.push('\n');
    }
    for folder in node.folders.values() {
        render(folder, depth.saturating_add(1), out);
    }
}

/// `n` with a comma before each group of three digits.
fn grouped(n: impl ToString) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && digits.len().saturating_sub(at) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/page/tests.rs"]
mod tests;
