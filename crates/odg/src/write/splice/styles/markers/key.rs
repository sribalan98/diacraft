//! A marker of DiaCraft's own: a number from 1 to 45 and its band class, 0 for a mark drawn with no band.

use crate::read::styling::props::BAND_SUFFIX;
use crate::write::splice::styles::markers::PREFIX;

/// A marker of DiaCraft's own: a number from 1 to 45 and its band class, 0 for a mark drawn with no band.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Key {
    pub number: u32,
    pub band: u32,
}

impl Key {
    /// The marker's name: the prefix and the number, then the `_20_t` and the band class when there is one.
    pub(crate) fn name(self) -> String {
        if self.band == 0 { format!("{PREFIX}{}", self.number) } else { format!("{PREFIX}{}{BAND_SUFFIX}{}", self.number, self.band) }
    }

    /// The marker's display name: spaces for the underscores, which LibreOffice builds the name from again.
    pub(crate) fn display_name(self) -> String {
        if self.band == 0 { format!("DiaCraft end {}", self.number) } else { format!("DiaCraft end {} t{}", self.number, self.band) }
    }
}
