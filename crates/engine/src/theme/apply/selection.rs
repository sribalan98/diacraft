//! What a page's sheet selects: the seven cells of [`SELECTORS`](crate::theme::SELECTORS), 0 where the page holds none or one that is not a whole number.

/// What a page's sheet selects: the seven cells of [`SELECTORS`](crate::theme::SELECTORS), 0 where the page holds none or one that is not a whole number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub theme: u32,
    pub colours: u32,
    pub effects: u32,
    pub connectors: u32,
    pub fonts: u32,
    pub variation_colours: u32,
    pub variation_styles: u32,
}

impl Selection {
    /// The seven numbers, in the order of [`SELECTORS`](crate::theme::SELECTORS).
    pub fn numbers(&self) -> [u32; 7] {
        [self.theme, self.colours, self.effects, self.connectors, self.fonts, self.variation_colours, self.variation_styles]
    }

    pub(super) fn from_numbers(n: [u32; 7]) -> Selection {
        Selection { theme: n[0], colours: n[1], effects: n[2], connectors: n[3], fonts: n[4], variation_colours: n[5], variation_styles: n[6] }
    }

    /// Whether the page selects a theme: its theme number and its colour scheme are above 0.
    pub fn is_themed(&self) -> bool {
        self.theme > 0 && self.colours > 0
    }
}
