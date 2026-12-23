//! The code points a face maps, as sorted, disjoint, inclusive ranges: what a search for a fallback face reads without loading the face.

use skrifa::Font;

/// The most mappings read from one face's `cmap`, and the most ranges kept from them.
const MAX_INDEXED_MAPPINGS: usize = 0x11_0000 + 4096;
const MAX_COVERAGE_RANGES: usize = 16_384;

/// The code points a face maps, as sorted, disjoint, inclusive ranges: what a search for a fallback face reads without loading the
/// face. A font that maps more ranges than [`MAX_COVERAGE_RANGES`] has the rest left out.
#[derive(Debug, Default)]
pub(crate) struct Coverage {
    pub(super) ranges: Vec<(u32, u32)>,
}

impl Coverage {
    pub fn contains(&self, c: char) -> bool {
        let cp = c as u32;
        let i = self.ranges.partition_point(|(lo, _)| *lo <= cp);
        i.checked_sub(1).and_then(|j| self.ranges.get(j)).is_some_and(|(_, hi)| *hi >= cp)
    }

    /// The ranges of the code points the font's `cmap` maps.
    pub(super) fn of_font(font: &Font) -> Coverage {
        let mut cps: Vec<u32> = font.charmap().unicodes().take(MAX_INDEXED_MAPPINGS).map(|(cp, _)| cp).collect();
        cps.sort_unstable();
        cps.dedup();
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        for cp in cps {
            match ranges.last_mut() {
                Some((_, hi)) if hi.checked_add(1) == Some(cp) => *hi = cp,
                _ => {
                    if ranges.len() >= MAX_COVERAGE_RANGES {
                        break;
                    }
                    ranges.push((cp, cp));
                }
            }
        }
        Coverage { ranges }
    }
}
