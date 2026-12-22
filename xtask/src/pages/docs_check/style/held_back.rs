//! A row of `held-back.txt`: a page, or a folder of pages, whose findings only warn, with the reason why.

/// The name a folder row leaves out: an index page is written to the rules like every page outside the folder.
const INDEX_PAGE: &str = "README.md";

/// One row of the list: a page's path from the root, or a folder ending in `/`, and why its findings only warn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBack {
    pub path: String,
    pub reason: String,
}

impl HeldBack {
    /// Whether the row covers the page at `page` (from the root, with `/`).
    pub fn covers(&self, page: &str) -> bool {
        if !self.path.ends_with('/') {
            return page == self.path;
        }
        page.strip_prefix(&self.path).is_some_and(|rest| rest.rsplit('/').next() != Some(INDEX_PAGE))
    }
}

/// The rows of `text`: one on each line, a path, a tab and a reason; `#` lines and blank lines apart. Each line that is no row is
/// named by its number.
pub fn rows(text: &str) -> Result<Vec<HeldBack>, Vec<String>> {
    let mut rows = Vec::new();
    let mut bad = Vec::new();
    for (number, line) in (1_usize..).zip(text.lines()) {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('\t').map(|(path, reason)| (path.trim(), reason.trim())) {
            Some((path, reason)) if !path.is_empty() && !reason.is_empty() => {
                rows.push(HeldBack { path: path.to_string(), reason: reason.to_string() });
            }
            _ => bad.push(format!("line {number}: `{}` is no row: a path, a tab and a reason", line.trim())),
        }
    }
    if bad.is_empty() { Ok(rows) } else { Err(bad) }
}
