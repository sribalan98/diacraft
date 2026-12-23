//! Which files a box takes.

use crate::host::file_host::Want;

use super::FileKind;

/// Which files a box takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    Workbook,
    Text,
    /// Any file a data set is read from (Quick Import's box).
    Any,
}

impl Wanted {
    pub(super) fn takes(self, path: &str) -> bool {
        match self {
            Wanted::Workbook => FileKind::of_path(path) == FileKind::Workbook,
            Wanted::Text => FileKind::of_path(path) == FileKind::Text,
            Wanted::Any => true,
        }
    }

    pub(crate) fn want(self) -> Want {
        match self {
            Wanted::Workbook => Want::DataWorkbook,
            Wanted::Text => Want::DataText,
            Wanted::Any => Want::DataFile,
        }
    }
}
