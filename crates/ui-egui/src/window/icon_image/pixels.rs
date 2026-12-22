//! An icon's pixels: RGBA, straight (not premultiplied), rows from the top.

/// An icon's pixels: RGBA, straight (not premultiplied), rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Pixels {
    /// The same pixels with each colour multiplied by its alpha, as egui's textures take them.
    pub fn premultiplied(&self) -> Vec<u8> {
        let scale = |c: u8, a: u8| u8::try_from((u16::from(c) * u16::from(a) + 127) / 255).unwrap_or(u8::MAX);
        self.rgba.as_chunks::<4>().0.iter().flat_map(|[r, g, b, a]| [scale(*r, *a), scale(*g, *a), scale(*b, *a), *a]).collect()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/icon_image/pixels/tests.rs"]
mod tests;
