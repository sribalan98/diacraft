//! What a file is to a data set, as `data.import` names it.

use std::path::Path;

/// What a file is to a data set, as `data.import` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum FileKind {
    /// A workbook (`.xlsx` or `.xlsm`).
    #[default]
    Workbook,
    /// A text file with a delimiter (`.csv`, `.tsv` or `.txt`).
    Text,
}

impl FileKind {
    /// The word of `data.import`'s `kind`.
    pub(crate) fn word(self) -> &'static str {
        match self {
            FileKind::Workbook => "xlsx",
            FileKind::Text => "csv",
        }
    }

    /// The kind a file's name says it is. The old workbook forms are workbooks too, so that the engine refuses them in words that name the forms it reads.
    pub(crate) fn of_path(path: &str) -> FileKind {
        let extension = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or_default();
        if ["xlsx", "xlsm", "xlsb", "xls", "xlw"].iter().any(|known| extension.eq_ignore_ascii_case(known)) {
            FileKind::Workbook
        } else {
            FileKind::Text
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/file/file_kind/tests.rs"]
mod tests;
