//! A generated block of a Markdown page: the text between the comment that opens it and the comment that ends it.

/// The comment that ends a generated block.
pub(super) const END: &str = "<!-- end generated -->";
/// The start of the comment that opens one.
const OPENING: &str = "<!-- generated: ";

/// The comment that opens the block `name`.
pub(super) fn begin(name: &str) -> String {
    format!("{OPENING}{name} -->")
}

/// `text` with `content` in the place of what stands between the comment that opens the block `name` and the [`END`] after it. A block that is missing, opened twice or not
/// ended before the next one opens is refused in words.
pub(super) fn replace(text: &str, name: &str, content: &str) -> Result<String, String> {
    let opening = begin(name);
    let mut found = text.match_indices(&opening);
    let Some((at, _)) = found.next() else {
        return Err(format!("there is no `{opening}`"));
    };
    if found.next().is_some() {
        return Err(format!("`{opening}` is there twice"));
    }
    let start = at.saturating_add(opening.len());
    let rest = text.get(start..).unwrap_or_default();
    let Some(length) = rest.find(END) else {
        return Err(format!("no `{END}` follows `{opening}`"));
    };
    if rest.get(..length).is_some_and(|block| block.contains(OPENING)) {
        return Err(format!("`{opening}` is not ended before the next block opens"));
    }
    let end = start.saturating_add(length);
    Ok(format!("{}{content}{}", text.get(..start).unwrap_or_default(), text.get(end..).unwrap_or_default()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/marker/tests.rs"]
mod tests;
