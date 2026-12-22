//! How a bitmap meets what is under it.

/// How a bitmap meets what is under it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Blend {
    /// A raster operation.
    Rop(u32),
    /// `EMR_ALPHABLEND`: a constant alpha, times the per-pixel alpha when `per_pixel` (the colours are premultiplied by it).
    Alpha { constant: u8, per_pixel: bool },
}

impl Blend {
    pub fn keeps_alpha(self) -> bool {
        matches!(self, Blend::Alpha { per_pixel: true, .. })
    }
}
