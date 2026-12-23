//! A partial edit; absent settings and other raw attributes and children stay as the file holds them.

use super::PrintHeaderFooter;
use diacraft_color::Rgba;

/// A partial edit; absent settings and other raw attributes and children stay as the file holds them.
#[derive(Clone, Debug, Default)]
pub struct HeaderFooterEdit {
    pub text: [[Option<String>; 3]; 2],
    pub margins: [Option<f64>; 2],
    pub font_family: Option<String>,
    pub font_points: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub color: Option<Rgba>,
    /// The unit code (`MM`, `IN`) the drawing measures in, which a margin DiaCraft writes names when the file gave it no `Unit`; none is inches.
    pub unit: Option<String>,
}

impl HeaderFooterEdit {
    pub(super) fn changes(&self, before: &PrintHeaderFooter) -> bool {
        self.text.iter().flatten().zip(before.text.iter().flatten()).any(|(a, b)| a.as_ref().is_some_and(|a| a != b))
            || self.margins.iter().zip(before.margins).any(|(a, b)| a.is_some_and(|a| a != b))
            || self.font_family.as_ref().is_some_and(|name| name != &before.font_family)
            || self.font_points.is_some_and(|points| points != before.font_points)
            || self.bold.is_some_and(|bold| bold != before.bold)
            || self.italic.is_some_and(|italic| italic != before.italic)
            || self.color.is_some_and(|color| color != before.color)
    }
}
