//! The three style links of a sheet (`LineStyle`, `FillStyle`, `TextStyle`): each names a style by `ID`, and reaches only the cells of its family.

use crate::catalogue::Family;

/// The three style links of a sheet (`LineStyle`, `FillStyle`, `TextStyle`): each names a style by `ID`, and reaches only the
/// cells of its family. An empty link is no link, so `None`. A link the model could not read as a number
/// is `None` too, with the attribute kept in the sheet's [`RawAttrs`](crate::sheet::raw::RawAttrs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Links {
    pub line: Option<u32>,
    pub fill: Option<u32>,
    pub text: Option<u32>,
}

impl Links {
    /// The link of one family.
    pub fn get(&self, family: Family) -> Option<u32> {
        match family {
            Family::Line => self.line,
            Family::Fill => self.fill,
            Family::Text => self.text,
        }
    }
}
