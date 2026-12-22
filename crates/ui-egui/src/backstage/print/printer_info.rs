//! A printer the service lists.

/// A printer the service lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrinterInfo {
    /// What a job names the printer by.
    pub name: String,
    /// What the Print view shows; empty shows the name.
    pub label: String,
    /// The system's default printer.
    pub default: bool,
}

impl PrinterInfo {
    /// The words the Print view shows for it.
    pub fn shown(&self) -> &str {
        if self.label.trim().is_empty() { &self.name } else { &self.label }
    }
}
