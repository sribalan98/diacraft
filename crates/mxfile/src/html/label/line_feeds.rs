//! The line feeds of an HTML label (S-R26): unless its cell has `nl2Br=0`, draw.io writes each one of its text as a `br` before it reads the HTML.

use super::builder::Builder;
use crate::error::DrawioError;

impl Builder<'_, '_, '_> {
    /// A piece of the text between two tags, its line feeds as the cell takes them. A line feed inside a tag is no part of it.
    pub(super) fn token_text(&mut self, raw: &str) -> Result<(), DrawioError> {
        if !self.opts.line_feeds_break {
            return self.text(raw);
        }
        for (n, line) in raw.split('\n').enumerate() {
            if n > 0 {
                self.line_break();
            }
            self.text(line)?;
        }
        Ok(())
    }
}
