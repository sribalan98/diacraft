//! What a bitmap's header says: its sides, depth, whether its rows run from the top, and where its palette and rows are.

/// What a bitmap's header says: its sides, depth, whether its rows run from the top, and where its palette and rows are.
pub(super) struct Dib<'a> {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) bits: usize,
    pub(super) top_down: bool,
    pub(super) palette: &'a [u8],
    pub(super) rows: &'a [u8],
    pub(super) stride: usize,
    /// The 1-bit mask under the rows (an icon's), whose set bits are clear pixels.
    pub(super) mask: Option<&'a [u8]>,
    pub(super) mask_stride: usize,
}

impl Dib<'_> {
    /// The pixel `x` of a row as red, green, blue and alpha.
    pub(super) fn pixel(&self, row: &[u8], x: usize) -> Option<[u8; 4]> {
        Some(match self.bits {
            32 => [*row.get(x * 4 + 2)?, *row.get(x * 4 + 1)?, *row.get(x * 4)?, *row.get(x * 4 + 3)?],
            24 => [*row.get(x * 3 + 2)?, *row.get(x * 3 + 1)?, *row.get(x * 3)?, 255],
            bits => {
                let per_byte = 8 / bits;
                let byte = *row.get(x / per_byte)?;
                let entry = usize::from((byte >> (8 - bits * (x % per_byte + 1))) & (0xff >> (8 - bits)));
                let p = self.palette.get(entry * 4..entry * 4 + 3)?;
                [p[2], p[1], p[0], 255]
            }
        })
    }

    /// Whether the mask makes pixel `x` of the picture's row `y` (from the top) clear.
    pub(super) fn masked(&self, x: usize, y: usize) -> bool {
        let from = if self.top_down { y } else { self.height - 1 - y };
        self.mask.and_then(|mask| mask.get(from * self.mask_stride + x / 8)).is_some_and(|byte| (byte >> (7 - x % 8)) & 1 == 1)
    }
}
