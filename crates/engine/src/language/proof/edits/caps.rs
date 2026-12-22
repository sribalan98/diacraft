//! What one Change All or Delete All may touch.

/// The most occurrences one Change All or Delete All changes.
pub(crate) const MAX_CHANGE_ALL: usize = 65_536;

/// The most shapes one changes.
pub(crate) const MAX_CHANGE_ALL_SHAPES: usize = 4_096;

/// The most bytes of text one scans.
pub(crate) const MAX_CHANGE_ALL_SCAN: u64 = 256 << 20;

/// What one Change All or Delete All may touch.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Caps {
    pub occurrences: usize,
    pub shapes: usize,
    pub bytes: u64,
}

impl Default for Caps {
    fn default() -> Caps {
        Caps { occurrences: MAX_CHANGE_ALL, shapes: MAX_CHANGE_ALL_SHAPES, bytes: MAX_CHANGE_ALL_SCAN }
    }
}
