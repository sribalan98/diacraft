//! Why an outline could not be made.

/// Why an outline could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewError {
    /// The sheet is not in the document.
    NoSheet,
    /// A section asked for is not shown: `hidden` when leaves it out of this sheet and `all` would show it.
    NoSection { name: String, hidden: bool, shown: Vec<String> },
}

impl std::fmt::Display for ViewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewError::NoSheet => f.write_str("the sheet is not in the drawing"),
            ViewError::NoSection { name, hidden: true, .. } => {
                write!(f, "{name} is not shown on this sheet: the rules of the window leave it out; give all: true to read it")
            }
            ViewError::NoSection { name, hidden: false, shown } => {
                let list: Vec<&str> = shown.iter().take(16).map(String::as_str).collect();
                write!(
                    f,
                    "this sheet shows no section {name}: it shows {}{}",
                    list.join(", "),
                    if shown.len() > list.len() { ", and more" } else { "" }
                )
            }
        }
    }
}

impl std::error::Error for ViewError {}
