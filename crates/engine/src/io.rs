//! Where a drawing's bytes come from and go to: the disk, the file formats, the check after a save, exports, imports and the clipboard of other programs.

pub mod across;
pub mod check;
pub mod external;
pub mod import;

pub(super) mod disk;
pub(super) mod export;
pub(super) mod formats;
