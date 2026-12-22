//! What the metafiles of one call have used, of what only they use.

use diacraft_svg::read::Limits;

use crate::draw::Problem;

use super::clips::Sweeps;

/// The most pixels of bitmaps one call takes out of its metafiles: four times the most one picture may hold.
const MAX_PIXELS: u64 = 4 * diacraft_metafile::limits::MAX_TOTAL_PIXELS;

/// What the metafiles of one call have used, of what only they use.
#[derive(Default)]
pub(in crate::draw::group::convert_group) struct Budget {
    pub(super) letters: u64,
    pub(super) pixels: u64,
    pub(super) sweeps: Sweeps,
}

impl Budget {
    /// Refuses, in words that give the count, what is past the most letters and pixels of one call.
    pub(super) fn check(&self) -> Result<(), Problem> {
        let most = |what: &str, got: u64, max: u64| {
            Problem::failed(format!("the metafiles hold {got} {what} between them, and Convert to Group takes at most {max} in one step"))
        };
        let letters = Limits::CEILING.max_text_chars as u64;
        if self.letters > letters {
            return Err(most("characters of text", self.letters, letters));
        }
        if self.pixels > MAX_PIXELS {
            return Err(most("pixels of pictures", self.pixels, MAX_PIXELS));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/budget/tests.rs"]
mod tests;
